//! Descoberta unificada (`tools/` + `catalog.json`), inspeção de pasta e leitura de documentação.
//! Contrato: `docs/arquitetura.md` §4.

use crate::catalog::{load_catalog, path_key, CatalogEntrySource};
use crate::error::Result;
use crate::manifest::parse_card;
use crate::model::{
    BatchInspection, DocSource, FolderInspection, Tool, ToolCard, ToolDoc, ToolIssue,
    ToolSnapshot, ToolSource, ToolType,
};
use crate::paths::to_kebab_case;
use chrono::Utc;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Path, PathBuf};

/// Limite da documentação Markdown lida por ferramenta (README/SKILL).
pub const MAX_DOC_BYTES: usize = 512 * 1024;
/// Limite de pastas candidatas inspecionadas em lote.
pub const MAX_BATCH_CANDIDATES: usize = 200;

fn is_ignored_scan_dir(name: &str) -> bool {
    matches!(
        name,
        ".git" | ".github" | "__pycache__" | "node_modules" | "target"
    )
}

fn is_hidden_or_system_dir(name: &str) -> bool {
    name.starts_with('.')
        || name.starts_with('$')
        || matches!(
            name,
            "__pycache__" | "node_modules" | "target" | "System Volume Information"
        )
}

fn read_sorted_subdirs(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut folders = Vec::new();
    if let Ok(read_dir) = std::fs::read_dir(dir) {
        for entry in read_dir.flatten() {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_dir() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if !is_ignored_scan_dir(&name) {
                        folders.push((name, entry.path()));
                    }
                }
            }
        }
    }
    folders.sort_by(|a, b| a.0.cmp(&b.0));
    folders
}

fn load_manifest_candidate(
    manifest_path: &Path,
    resolved_dir: PathBuf,
    issue_path: String,
    fallback_id: String,
    source: ToolSource,
    candidates: &mut Vec<Tool>,
    issues: &mut Vec<ToolIssue>,
) {
    let bytes = match std::fs::read(manifest_path) {
        Ok(bytes) => bytes,
        Err(err) => {
            issues.push(ToolIssue::error(
                "read_error",
                format!("falha ao ler jys.json: {err}"),
                Some(fallback_id),
                Some(issue_path),
                Some("$".into()),
            ));
            return;
        }
    };
    match parse_card(&bytes, Some(&issue_path)) {
        Ok(parsed) => {
            candidates.push(Tool::from_card(
                parsed.card,
                resolved_dir,
                source,
                true,
                parsed.warnings,
            ));
        }
        Err(parsed_issues) => issues.extend(parsed_issues),
    }
}

/// Varre o catálogo unificado: entradas de `<data_dir>/catalog.json`, subpastas de `tools_dir`
/// (1 ou 2 níveis) com `jys.json`, e subpastas diretas de `watchedFolders` com `jys.json`.
///
/// Subpastas sem `jys.json` são ignoradas sem gerar erro.
/// Pastas cadastradas que não existem mais viram aviso `missing_path` sem derrubar o app.
pub fn scan_catalog(tools_dir: &Path, data_dir: &Path) -> ToolSnapshot {
    let mut snapshot = ToolSnapshot::empty(tools_dir.to_path_buf());
    let mut candidates: Vec<Tool> = Vec::new();
    let mut seen_dirs: BTreeSet<String> = BTreeSet::new();
    let mut watched_folders: Vec<PathBuf> = Vec::new();

    // 1. Entradas registradas em <data_dir>/catalog.json
    match load_catalog(data_dir) {
        Ok(catalog) => {
            watched_folders = catalog.watched_folders;
            for entry in catalog.entries {
                let canon_dir = dunce::canonicalize(&entry.path).ok();
                let path_exists = entry.path.is_dir();
                let resolved_dir = canon_dir.clone().unwrap_or_else(|| entry.path.clone());
                seen_dirs.insert(path_key(&resolved_dir));
                let path_str = entry.path.to_string_lossy().replace('\\', "/");

                match entry.source {
                    CatalogEntrySource::External => {
                        let Some(card) = entry.card else {
                            snapshot.issues.push(ToolIssue::error(
                                "schema_error",
                                "entrada externa sem ficha (card) em catalog.json",
                                Some(entry.id.clone()),
                                Some(path_str),
                                Some("$".into()),
                            ));
                            continue;
                        };
                        let mut warnings = Vec::new();
                        if !path_exists {
                            warnings.push(ToolIssue::warning(
                                "missing_path",
                                format!("pasta não encontrada: {}", entry.path.display()),
                                Some(card.id.clone()),
                                Some(path_str),
                                None,
                            ));
                        }
                        candidates.push(Tool::from_card(
                            card,
                            resolved_dir,
                            ToolSource::External,
                            path_exists,
                            warnings,
                        ));
                    }
                    CatalogEntrySource::Internal => {
                        if !path_exists {
                            if let Some(card) = entry.card {
                                let warnings = vec![ToolIssue::warning(
                                    "missing_path",
                                    format!("pasta não encontrada: {}", entry.path.display()),
                                    Some(card.id.clone()),
                                    Some(path_str),
                                    None,
                                )];
                                candidates.push(Tool::from_card(
                                    card,
                                    resolved_dir,
                                    ToolSource::Internal,
                                    false,
                                    warnings,
                                ));
                            } else {
                                snapshot.issues.push(ToolIssue::warning(
                                    "missing_path",
                                    format!("pasta não encontrada: {}", entry.path.display()),
                                    Some(entry.id.clone()),
                                    Some(path_str),
                                    None,
                                ));
                            }
                            continue;
                        }

                        let manifest_path = resolved_dir.join("jys.json");
                        if !manifest_path.is_file() {
                            if let Some(card) = entry.card {
                                let warnings = vec![ToolIssue::warning(
                                    "missing_manifest",
                                    "jys.json não encontrado na pasta; usando ficha externa salva",
                                    Some(card.id.clone()),
                                    Some(path_str),
                                    None,
                                )];
                                candidates.push(Tool::from_card(
                                    card,
                                    resolved_dir,
                                    ToolSource::Internal,
                                    true,
                                    warnings,
                                ));
                            } else {
                                snapshot.issues.push(ToolIssue::warning(
                                    "missing_manifest",
                                    "jys.json não encontrado na pasta cadastrada",
                                    Some(entry.id.clone()),
                                    Some(path_str),
                                    None,
                                ));
                            }
                            continue;
                        }

                        let manifest_str = manifest_path.to_string_lossy().replace('\\', "/");
                        let bytes = match std::fs::read(&manifest_path) {
                            Ok(bytes) => bytes,
                            Err(err) => {
                                snapshot.issues.push(ToolIssue::error(
                                    "read_error",
                                    format!("falha ao ler jys.json: {err}"),
                                    Some(entry.id.clone()),
                                    Some(manifest_str),
                                    Some("$".into()),
                                ));
                                continue;
                            }
                        };
                        match parse_card(&bytes, Some(&manifest_str)) {
                            Ok(parsed) => {
                                candidates.push(Tool::from_card(
                                    parsed.card,
                                    resolved_dir,
                                    ToolSource::Internal,
                                    true,
                                    parsed.warnings,
                                ));
                            }
                            Err(issues) => snapshot.issues.extend(issues),
                        }
                    }
                }
            }
        }
        Err(err) => {
            snapshot.issues.push(ToolIssue::error(
                "read_error",
                format!("falha ao carregar catalog.json: {err}"),
                None,
                Some(crate::catalog::catalog_path(data_dir).to_string_lossy().replace('\\', "/")),
                Some("$".into()),
            ));
        }
    }

    // 2. Auto-descoberta em <workspace>/tools/ (1 e 2 níveis; apenas pastas com jys.json)
    if tools_dir.is_dir() {
        for (folder_name, folder) in read_sorted_subdirs(tools_dir) {
            let resolved_dir = dunce::canonicalize(&folder).unwrap_or_else(|_| folder.clone());
            let manifest_path = resolved_dir.join("jys.json");
            if manifest_path.is_file() {
                if seen_dirs.insert(path_key(&resolved_dir)) {
                    let rel_path = relative_issue_path(tools_dir, &folder.join("jys.json"));
                    load_manifest_candidate(
                        &manifest_path,
                        resolved_dir,
                        rel_path,
                        folder_name,
                        ToolSource::Workspace,
                        &mut candidates,
                        &mut snapshot.issues,
                    );
                }
                // Se o nível 1 já contém jys.json, não desce para subpastas nível 2.
                continue;
            }

            for (sub_name, sub_folder) in read_sorted_subdirs(&resolved_dir) {
                let sub_resolved =
                    dunce::canonicalize(&sub_folder).unwrap_or_else(|_| sub_folder.clone());
                let sub_manifest = sub_resolved.join("jys.json");
                if !sub_manifest.is_file() {
                    continue;
                }
                if !seen_dirs.insert(path_key(&sub_resolved)) {
                    continue;
                }
                let rel_path =
                    relative_issue_path(tools_dir, &folder.join(&sub_name).join("jys.json"));
                load_manifest_candidate(
                    &sub_manifest,
                    sub_resolved,
                    rel_path,
                    sub_name,
                    ToolSource::Workspace,
                    &mut candidates,
                    &mut snapshot.issues,
                );
            }
        }
    }

    // 3. Pastas vigiadas configuradas em catalog.json (subpastas diretas com jys.json)
    for watched_dir in watched_folders {
        if !watched_dir.is_dir() {
            continue;
        }
        for (folder_name, folder) in read_sorted_subdirs(&watched_dir) {
            let resolved_dir = dunce::canonicalize(&folder).unwrap_or_else(|_| folder.clone());
            let manifest_path = resolved_dir.join("jys.json");
            if !manifest_path.is_file() {
                continue;
            }
            if !seen_dirs.insert(path_key(&resolved_dir)) {
                continue;
            }
            let issue_path = manifest_path.to_string_lossy().replace('\\', "/");
            load_manifest_candidate(
                &manifest_path,
                resolved_dir,
                issue_path,
                folder_name,
                ToolSource::Watched,
                &mut candidates,
                &mut snapshot.issues,
            );
        }
    }

    // 4. Detecta ids duplicados entre todas as fontes.
    let mut id_counts: BTreeMap<String, usize> = BTreeMap::new();
    for tool in &candidates {
        *id_counts.entry(tool.id.clone()).or_insert(0) += 1;
    }
    let duplicates: BTreeSet<String> = id_counts
        .into_iter()
        .filter_map(|(id, count)| (count > 1).then_some(id))
        .collect();

    for tool in candidates {
        if duplicates.contains(&tool.id) {
            snapshot.issues.push(ToolIssue::error(
                "duplicate_id",
                format!("o id {:?} está associado a mais de uma ferramenta", tool.id),
                Some(tool.id.clone()),
                Some(tool.dir.to_string_lossy().replace('\\', "/")),
                Some("$.id".into()),
            ));
            continue;
        }
        snapshot.issues.extend(tool.warnings.clone());
        snapshot.tools.push(tool);
    }

    snapshot.tools.sort_by(|a, b| a.id.cmp(&b.id));
    snapshot.scanned_at = Utc::now().to_rfc3339();
    snapshot
}

/// Inspeciona uma pasta em modo somente leitura para pré-preencher o diálogo "Adicionar ferramenta".
pub fn inspect_folder(path: &Path) -> Result<FolderInspection> {
    let resolved = dunce::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let folder_name = resolved
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "ferramenta".to_string());

    if !resolved.is_dir() {
        return Ok(FolderInspection {
            path: resolved,
            folder_name: folder_name.clone(),
            exists: false,
            has_manifest: false,
            manifest_error: None,
            has_readme: false,
            has_skill_md: false,
            suggested_card: ToolCard {
                schema_version: Some(2),
                id: to_kebab_case(&folder_name),
                name: folder_name,
                tool_type: ToolType::Other,
                description: None,
                version: None,
                status: None,
                category: None,
                tags: None,
                users: None,
                link: None,
                notes: None,
                actions: None,
            },
        });
    }

    let manifest_path = resolved.join("jys.json");
    let readme_path = resolved.join("README.md");
    let skill_path = resolved.join("SKILL.md");

    let has_manifest = manifest_path.is_file();
    let has_readme = readme_path.is_file();
    let has_skill_md = skill_path.is_file();

    let mut manifest_error = None;
    let parsed_card = if has_manifest {
        let src = manifest_path.to_string_lossy().replace('\\', "/");
        match std::fs::read(&manifest_path) {
            Ok(bytes) => match parse_card(&bytes, Some(&src)) {
                Ok(parsed) => Some(parsed.card),
                Err(issues) => {
                    manifest_error = Some(
                        issues
                            .into_iter()
                            .map(|i| i.message)
                            .collect::<Vec<_>>()
                            .join("; "),
                    );
                    None
                }
            },
            Err(err) => {
                manifest_error = Some(format!("falha ao ler jys.json: {err}"));
                None
            }
        }
    } else {
        None
    };

    let suggested_card = if let Some(mut card) = parsed_card {
        card.normalize_legacy_category();
        card
    } else {
        let doc_path = if has_readme {
            Some(readme_path)
        } else if has_skill_md {
            Some(skill_path)
        } else {
            None
        };
        let (doc_name, doc_desc) = doc_path
            .as_deref()
            .and_then(|p| read_doc_limited(p).ok())
            .map(|text| extract_title_and_description(&text))
            .unwrap_or((None, None));

        ToolCard {
            schema_version: Some(2),
            id: to_kebab_case(&folder_name),
            name: doc_name.unwrap_or_else(|| folder_name.clone()),
            tool_type: if has_skill_md {
                ToolType::Skill
            } else {
                ToolType::Other
            },
            description: doc_desc,
            version: None,
            status: None,
            category: None,
            tags: None,
            users: None,
            link: None,
            notes: None,
            actions: None,
        }
    };

    Ok(FolderInspection {
        path: resolved,
        folder_name,
        exists: true,
        has_manifest,
        manifest_error,
        has_readme,
        has_skill_md,
        suggested_card,
    })
}

/// Inspeciona subpastas imediatas de `root_path` para importação em lote (somente leitura).
/// Ignora pastas ocultas/sistema e caminhos já presentes em `existing_dirs`.
pub fn inspect_batch_folder(root_path: &Path, existing_dirs: &[PathBuf]) -> Result<BatchInspection> {
    let resolved_root =
        dunce::canonicalize(root_path).unwrap_or_else(|_| root_path.to_path_buf());
    if !resolved_root.is_dir() {
        return Ok(BatchInspection {
            root_path: resolved_root,
            exists: false,
            candidates: Vec::new(),
            skipped_existing: 0,
        });
    }

    let known: BTreeSet<String> = existing_dirs.iter().map(|p| path_key(p)).collect();
    let mut subdirs = Vec::new();
    for entry in std::fs::read_dir(&resolved_root)?.flatten() {
        if let Ok(ft) = entry.file_type() {
            if ft.is_dir() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !is_hidden_or_system_dir(&name) {
                    subdirs.push((name, entry.path()));
                }
            }
        }
    }
    subdirs.sort_by(|a, b| a.0.cmp(&b.0));

    let mut candidates = Vec::new();
    let mut skipped_existing = 0usize;
    for (_name, dir) in subdirs {
        let cand_resolved = dunce::canonicalize(&dir).unwrap_or_else(|_| dir.clone());
        if known.contains(&path_key(&cand_resolved)) {
            skipped_existing += 1;
            continue;
        }
        if candidates.len() >= MAX_BATCH_CANDIDATES {
            break;
        }
        candidates.push(inspect_folder(&cand_resolved)?);
    }

    Ok(BatchInspection {
        root_path: resolved_root,
        exists: true,
        candidates,
        skipped_existing,
    })
}

/// Lê a documentação de uma ferramenta: `README.md`, senão `SKILL.md`, senão `tool.notes`, senão vazio.
pub fn read_doc(tool: &Tool) -> Result<ToolDoc> {
    if tool.path_exists {
        let readme = tool.dir.join("README.md");
        if readme.is_file() {
            return Ok(ToolDoc {
                tool_id: tool.id.clone(),
                source: DocSource::Readme,
                content: read_doc_limited(&readme)?,
            });
        }
        let skill = tool.dir.join("SKILL.md");
        if skill.is_file() {
            return Ok(ToolDoc {
                tool_id: tool.id.clone(),
                source: DocSource::Skill,
                content: read_doc_limited(&skill)?,
            });
        }
    }

    if !tool.notes.trim().is_empty() {
        return Ok(ToolDoc {
            tool_id: tool.id.clone(),
            source: DocSource::Notes,
            content: tool.notes.clone(),
        });
    }

    Ok(ToolDoc {
        tool_id: tool.id.clone(),
        source: DocSource::None,
        content: String::new(),
    })
}

/// Hash estável do snapshot usado apenas pelo watcher para suprimir eventos redundantes.
pub fn snapshot_fingerprint(snapshot: &ToolSnapshot) -> String {
    let mut copy = snapshot.clone();
    copy.scanned_at.clear();
    let bytes = serde_json::to_vec(&copy).unwrap_or_default();
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    hex::encode(hasher.finalize())
}

fn read_doc_limited(path: &Path) -> Result<String> {
    let file = std::fs::File::open(path)?;
    let mut bytes = Vec::new();
    file.take(MAX_DOC_BYTES as u64).read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn relative_issue_path(tools_dir: &Path, path: &Path) -> String {
    if let Ok(relative) = path.strip_prefix(tools_dir) {
        let mut out = PathBuf::from("tools");
        out.push(relative);
        return out.to_string_lossy().replace('\\', "/");
    }
    path.to_string_lossy().replace('\\', "/")
}

/// Extrai o primeiro título `# ...` e o primeiro parágrafo de um Markdown (ignorando frontmatter YAML).
fn extract_title_and_description(text: &str) -> (Option<String>, Option<String>) {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = text.lines().peekable();

    // Ignora frontmatter YAML inicial (`--- ... ---`)
    if lines.peek().is_some_and(|l| l.trim() == "---") {
        lines.next();
        for line in lines.by_ref() {
            if line.trim() == "---" {
                break;
            }
        }
    }

    let mut title: Option<String> = None;
    let mut para_lines: Vec<String> = Vec::new();
    let mut in_code_block = false;

    for line in lines {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_code_block = !in_code_block;
            continue;
        }
        if in_code_block {
            continue;
        }
        if title.is_none() {
            if let Some(rest) = trimmed.strip_prefix("# ") {
                let t = rest.trim();
                if !t.is_empty() {
                    title = Some(t.chars().take(100).collect());
                    continue;
                }
            }
        }
        if trimmed.is_empty() {
            if !para_lines.is_empty() {
                break;
            }
            continue;
        }
        if trimmed.starts_with('#') {
            if !para_lines.is_empty() {
                break;
            }
            continue;
        }
        para_lines.push(trimmed.to_string());
    }

    let description = if para_lines.is_empty() {
        None
    } else {
        let joined = para_lines.join(" ");
        Some(joined.chars().take(500).collect())
    };

    (title, description)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{add_entry, CatalogEntry};

    fn card(id: &str, name: &str, tool_type: ToolType) -> ToolCard {
        ToolCard {
            schema_version: Some(2),
            id: id.into(),
            name: name.into(),
            tool_type,
            description: None,
            version: None,
            status: None,
            category: None,
            tags: None,
            users: None,
            link: None,
            notes: None,
            actions: None,
        }
    }

    #[test]
    fn scan_catalog_combina_tools_e_catalog_json_sem_erro_para_pasta_sem_jys() {
        let workspace = tempfile::tempdir().unwrap();
        let data_dir = tempfile::tempdir().unwrap();
        let external_tool = tempfile::tempdir().unwrap();
        let tools_dir = workspace.path().join("tools");

        // Ferramenta no workspace com jys.json v2
        let ws_tool = tools_dir.join("ws-cli");
        std::fs::create_dir_all(&ws_tool).unwrap();
        std::fs::write(
            ws_tool.join("jys.json"),
            br#"{"id":"ws-cli","name":"WS CLI","type":"cli"}"#,
        )
        .unwrap();

        // Pasta em tools/ SEM jys.json -> não deve gerar erro
        let empty_dir = tools_dir.join("pasta-solta");
        std::fs::create_dir_all(&empty_dir).unwrap();

        // Ferramenta externa cadastrada em catalog.json sem jys.json dentro da pasta
        add_entry(
            data_dir.path(),
            CatalogEntry {
                id: "ext-app".into(),
                path: external_tool.path().to_path_buf(),
                source: CatalogEntrySource::External,
                card: Some(card("ext-app", "Ext App", ToolType::App)),
            },
        )
        .unwrap();

        let snap = scan_catalog(&tools_dir, data_dir.path());
        assert_eq!(snap.tools.len(), 2);
        assert!(snap.issues.is_empty());
        assert_eq!(snap.tools[0].id, "ext-app");
        assert_eq!(snap.tools[0].source, ToolSource::External);
        assert_eq!(snap.tools[1].id, "ws-cli");
        assert_eq!(snap.tools[1].source, ToolSource::Workspace);
    }

    #[test]
    fn pasta_ausente_gera_warning_missing_path_sem_quebrar() {
        let workspace = tempfile::tempdir().unwrap();
        let data_dir = tempfile::tempdir().unwrap();
        let missing = workspace.path().join("nao-existe");

        add_entry(
            data_dir.path(),
            CatalogEntry {
                id: "sumida".into(),
                path: missing,
                source: CatalogEntrySource::External,
                card: Some(card("sumida", "Sumida", ToolType::Other)),
            },
        )
        .unwrap();

        let snap = scan_catalog(&workspace.path().join("tools"), data_dir.path());
        assert_eq!(snap.tools.len(), 1);
        assert!(!snap.tools[0].path_exists);
        assert!(snap.issues.iter().any(|i| i.code == "missing_path"));
    }

    #[test]
    fn duplicate_id_e_reportado_como_erro() {
        let workspace = tempfile::tempdir().unwrap();
        let data_dir = tempfile::tempdir().unwrap();
        let tools_dir = workspace.path().join("tools");

        let a = tools_dir.join("pasta-a");
        let b = tools_dir.join("pasta-b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(
            a.join("jys.json"),
            br#"{"id":"dup-id","name":"Dup A","type":"cli"}"#,
        )
        .unwrap();
        std::fs::write(
            b.join("jys.json"),
            br#"{"id":"dup-id","name":"Dup B","type":"cli"}"#,
        )
        .unwrap();

        let snap = scan_catalog(&tools_dir, data_dir.path());
        assert!(snap.tools.is_empty());
        assert!(snap.issues.iter().any(|i| i.code == "duplicate_id"));
    }

    #[test]
    fn inspect_folder_sugere_campos_a_partir_de_readme_e_skill() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("README.md"),
            b"# Meu Script Legal\n\nAutomatiza tarefas locais com facilidade.\n\nMais detalhes.",
        )
        .unwrap();

        let insp = inspect_folder(dir.path()).unwrap();
        assert!(insp.exists);
        assert!(!insp.has_manifest);
        assert!(insp.has_readme);
        assert!(!insp.has_skill_md);
        assert_eq!(insp.suggested_card.name, "Meu Script Legal");
        assert_eq!(
            insp.suggested_card.description.as_deref(),
            Some("Automatiza tarefas locais com facilidade.")
        );
        assert_eq!(insp.suggested_card.tool_type, ToolType::Other);

        let skill_dir = tempfile::tempdir().unwrap();
        std::fs::write(
            skill_dir.path().join("SKILL.md"),
            b"---\nname: resumo\ndescription: Resume docs\n---\n\n# Resumo\n\nSkill para resumir arquivos.\n",
        )
        .unwrap();
        let skill_insp = inspect_folder(skill_dir.path()).unwrap();
        assert!(skill_insp.has_skill_md);
        assert_eq!(skill_insp.suggested_card.tool_type, ToolType::Skill);
        assert_eq!(skill_insp.suggested_card.name, "Resumo");
    }

    #[test]
    fn read_doc_respeita_ordem_readme_skill_notes_none() {
        let dir = tempfile::tempdir().unwrap();
        let mut t = Tool::from_card(
            card("doc-tool", "Doc Tool", ToolType::Other),
            dir.path().to_path_buf(),
            ToolSource::External,
            true,
            Vec::new(),
        );

        assert_eq!(read_doc(&t).unwrap().source, DocSource::None);

        t.notes = "Notas internas".into();
        let doc = read_doc(&t).unwrap();
        assert_eq!(doc.source, DocSource::Notes);
        assert_eq!(doc.content, "Notas internas");

        std::fs::write(dir.path().join("SKILL.md"), b"Skill content").unwrap();
        let doc = read_doc(&t).unwrap();
        assert_eq!(doc.source, DocSource::Skill);
        assert_eq!(doc.content, "Skill content");

        std::fs::write(dir.path().join("README.md"), b"Readme content").unwrap();
        let doc = read_doc(&t).unwrap();
        assert_eq!(doc.source, DocSource::Readme);
        assert_eq!(doc.content, "Readme content");
    }

    #[test]
    fn inspect_folder_mescla_category_legado_em_tags() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("jys.json"),
            br#"{"id":"com-cat","name":"Com Cat","type":"cli","category":"exemplos","tags":["python"]}"#,
        )
        .unwrap();

        let insp = inspect_folder(dir.path()).unwrap();
        assert_eq!(
            insp.suggested_card.tags,
            Some(vec!["python".into(), "exemplos".into()])
        );
    }
}
