//! Varredura de `tools/` e leitura de documentação (T1). Contrato: `docs/arquitetura.md` §4.

use crate::error::{CoreError, Result};
use crate::manifest::{fingerprint_manifest, parse_manifest};
use crate::model::{DocSource, TargetOs, Tool, ToolDoc, ToolIssue, ToolSnapshot};
use crate::paths::{is_valid_relative_path, is_valid_tool_id, safe_join_within};
use chrono::Utc;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Limite da documentação Markdown lida por ferramenta (README/SKILL).
pub const MAX_DOC_BYTES: usize = 512 * 1024;

/// Varre os filhos diretos de `tools_dir` e devolve ferramentas válidas + todos os problemas.
///
/// Nunca entra em pânico por causa de manifestos inválidos ou erros de leitura.
pub fn scan_tools(tools_dir: &Path) -> ToolSnapshot {
    let mut snapshot = ToolSnapshot::empty(tools_dir.to_path_buf());
    if !tools_dir.is_dir() {
        snapshot.scanned_at = Utc::now().to_rfc3339();
        return snapshot;
    }

    let mut entries = Vec::new();
    if let Ok(read_dir) = std::fs::read_dir(tools_dir) {
        for entry in read_dir.flatten() {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_dir() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name != ".git" && name != ".github" {
                        entries.push((name, entry.path()));
                    }
                }
            }
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let mut parsed: Vec<(String, PathBuf, crate::model::Manifest)> = Vec::new();
    let mut valid_by_folder: BTreeMap<String, Tool> = BTreeMap::new();

    for (folder_name, folder) in &entries {
        let manifest_path = folder.join("jys.json");
        if !manifest_path.is_file() {
            snapshot.issues.push(ToolIssue::error(
                "missing_manifest",
                "pasta não contém jys.json",
                Some(folder_name.clone()),
                Some(relative_issue_path(tools_dir, folder)),
                Some("$".into()),
            ));
            continue;
        }

        let bytes = match std::fs::read(&manifest_path) {
            Ok(bytes) => bytes,
            Err(err) => {
                snapshot.issues.push(ToolIssue::error(
                    "read_error",
                    format!("falha ao ler jys.json: {err}"),
                    Some(folder_name.clone()),
                    Some(relative_issue_path(tools_dir, &manifest_path)),
                    Some("$".into()),
                ));
                continue;
            }
        };
        match parse_manifest(&bytes, folder_name) {
            Ok(manifest) => {
                parsed.push((folder_name.clone(), folder.clone(), manifest));
            }
            Err(issues) => snapshot.issues.extend(issues),
        }
    }

    let mut ids: BTreeMap<String, Vec<(String, PathBuf)>> = BTreeMap::new();
    for (folder_name, folder, manifest) in &parsed {
        ids.entry(manifest.id.clone())
            .or_default()
            .push((folder_name.clone(), folder.clone()));
    }
    let duplicate_pairs: Vec<(&str, &str)> = ids
        .iter()
        .flat_map(|(id, folders)| {
            folders
                .iter()
                .map(move |(folder, _)| (id.as_str(), folder.as_str()))
        })
        .collect();
    let duplicates: std::collections::BTreeSet<String> =
        duplicate_ids(&duplicate_pairs).into_iter().collect();

    for (folder_name, folder, manifest) in parsed {
        if duplicates.contains(&manifest.id) {
            let issue = ToolIssue::error(
                "duplicate_id",
                format!("o id {:?} está associado a mais de uma pasta", manifest.id),
                Some(manifest.id.clone()),
                Some(relative_issue_path(tools_dir, &folder)),
                Some("$.id".into()),
            );
            snapshot.issues.push(issue);
            continue;
        }

        let fingerprint = match fingerprint_manifest(&manifest) {
            Ok(fingerprint) => fingerprint,
            Err(_) => {
                snapshot.issues.push(ToolIssue::error(
                    "invalid_json",
                    "não foi possível calcular o fingerprint do manifesto",
                    Some(manifest.id.clone()),
                    Some(relative_issue_path(tools_dir, &folder.join("jys.json"))),
                    Some("$".into()),
                ));
                continue;
            }
        };

        let warnings = runtime_warnings(tools_dir, &folder, &folder_name, &manifest);
        let tool = Tool {
            id: manifest.id.clone(),
            name: manifest.name.clone(),
            description: manifest.description.clone(),
            version: manifest.version.clone(),
            category: manifest.category.clone(),
            users: manifest.users.clone(),
            requirements: manifest.requirements.clone(),
            commands: manifest.commands.clone(),
            permissions: manifest.permissions.clone(),
            interfaces: manifest.interfaces.clone(),
            manifest,
            dir: dunce::canonicalize(&folder).unwrap_or_else(|_| folder.clone()),
            fingerprint,
            warnings,
        };
        valid_by_folder.insert(folder_name, tool);
    }

    for (_folder_name, tool) in valid_by_folder {
        snapshot.issues.extend(tool.warnings.clone());
        snapshot.tools.push(tool);
    }
    snapshot.tools.sort_by(|a, b| a.id.cmp(&b.id));
    snapshot.scanned_at = Utc::now().to_rfc3339();
    snapshot
}

/// Hash estável do snapshot para o watcher suprimir eventos redundantes.
pub fn snapshot_fingerprint(snapshot: &ToolSnapshot) -> String {
    let mut copy = snapshot.clone();
    copy.scanned_at.clear();
    let bytes = serde_json::to_vec(&copy).unwrap_or_default();
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    hex::encode(hasher.finalize())
}

fn duplicate_ids(ids: &[(&str, &str)]) -> Vec<String> {
    let mut counts = BTreeMap::<&str, usize>::new();
    for (id, _folder) in ids {
        *counts.entry(id).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .filter_map(|(id, count)| (count > 1).then(|| id.to_string()))
        .collect()
}

/// Lê a documentação de uma ferramenta: `README.md`, senão `SKILL.md`, senão um resumo gerado.
pub fn load_tool_doc(tools_dir: &Path, tool_id: &str) -> Result<ToolDoc> {
    if !is_valid_tool_id(tool_id) {
        return Err(CoreError::ToolNotFound(tool_id.to_string()));
    }
    let tool_dir = tools_dir.join(tool_id);
    let base =
        dunce::canonicalize(tools_dir).map_err(|_| CoreError::ToolNotFound(tool_id.to_string()))?;
    let tool_dir =
        dunce::canonicalize(&tool_dir).map_err(|_| CoreError::ToolNotFound(tool_id.to_string()))?;
    if !tool_dir.starts_with(&base) {
        return Err(CoreError::ToolNotFound(tool_id.to_string()));
    }
    if !tool_dir.is_dir() {
        return Err(CoreError::ToolNotFound(tool_id.to_string()));
    }

    if tool_dir.join("README.md").is_file() {
        let content = read_doc_limited(&tool_dir.join("README.md"))?;
        return Ok(ToolDoc {
            tool_id: tool_id.into(),
            source: DocSource::Readme,
            content,
        });
    }
    if tool_dir.join("SKILL.md").is_file() {
        let content = read_doc_limited(&tool_dir.join("SKILL.md"))?;
        return Ok(ToolDoc {
            tool_id: tool_id.into(),
            source: DocSource::Skill,
            content,
        });
    }

    let manifest_path = tool_dir.join("jys.json");
    let bytes =
        std::fs::read(&manifest_path).map_err(|_| CoreError::ToolNotFound(tool_id.to_string()))?;
    let manifest = parse_manifest(&bytes, tool_id)
        .map_err(|_| CoreError::ToolNotFound(tool_id.to_string()))?;
    let content = format!(
        "# {}\n\n{}\n\n- Versão: {}\n- Categoria: {}\n",
        manifest.name, manifest.description, manifest.version, manifest.category
    );
    Ok(ToolDoc {
        tool_id: tool_id.into(),
        source: DocSource::Generated,
        content,
    })
}

fn read_doc_limited(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path)?;
    use std::io::Read;
    let mut bytes = vec![0u8; MAX_DOC_BYTES];
    let read = file.read(&mut bytes)?;
    bytes.truncate(read);
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn relative_issue_path(tools_dir: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(tools_dir).ok();
    if let Some(relative) = relative {
        let mut out = PathBuf::from("tools");
        out.push(relative);
        return out.to_string_lossy().replace('\\', "/");
    }
    path.to_string_lossy().replace('\\', "/")
}

fn has_valid_skill_frontmatter(text: &str) -> bool {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if !text.starts_with("---") {
        return false;
    }
    let mut lines = text.lines();
    if lines.next() != Some("---") {
        return false;
    }
    let mut name = false;
    let mut description = false;
    for line in lines {
        if line == "---" {
            break;
        }
        if let Some(value) = line.strip_prefix("name:") {
            name = !value.trim().is_empty();
        }
        if let Some(value) = line.strip_prefix("description:") {
            description = !value.trim().is_empty();
        }
    }
    name && description
}

fn runtime_warnings(
    tools_dir: &Path,
    tool_dir: &Path,
    folder_name: &str,
    manifest: &crate::model::Manifest,
) -> Vec<ToolIssue> {
    let mut warnings = Vec::new();
    let tool_path = Some(relative_issue_path(tools_dir, tool_dir));

    if !tool_dir.join("README.md").is_file() && !tool_dir.join("SKILL.md").is_file() {
        warnings.push(ToolIssue::warning(
            "missing_docs",
            "nem README.md nem SKILL.md estão presentes",
            Some(folder_name.into()),
            tool_path.clone(),
            None,
        ));
    }

    if let Some(app) = &manifest.interfaces.app {
        if !is_valid_relative_path(&app.entry, false) {
            warnings.push(ToolIssue::warning(
                "missing_app_entry",
                "app.entry contém um caminho inválido",
                Some(folder_name.into()),
                tool_path.clone(),
                Some("$.interfaces.app.entry".into()),
            ));
        } else if safe_join_within(tool_dir, &app.entry, false).is_err() {
            warnings.push(ToolIssue::warning(
                "missing_app_entry",
                "app.entry não existe ou escapa da pasta da ferramenta",
                Some(folder_name.into()),
                tool_path.clone(),
                Some("$.interfaces.app.entry".into()),
            ));
        }
    }

    if let Some(skill) = &manifest.interfaces.skill {
        if !is_valid_relative_path(&skill.entry, false) {
            warnings.push(ToolIssue::warning(
                "missing_skill_entry",
                "skill.entry contém um caminho inválido",
                Some(folder_name.into()),
                tool_path.clone(),
                Some("$.interfaces.skill.entry".into()),
            ));
        } else if safe_join_within(tool_dir, &skill.entry, false).is_err() {
            warnings.push(ToolIssue::warning(
                "missing_skill_entry",
                "skill.entry não existe ou escapa da pasta da ferramenta",
                Some(folder_name.into()),
                tool_path.clone(),
                Some("$.interfaces.skill.entry".into()),
            ));
        }
    }

    if tool_dir.join("SKILL.md").is_file() {
        if let Ok(bytes) = std::fs::read(tool_dir.join("SKILL.md")) {
            let mut text = String::from_utf8_lossy(&bytes).into_owned();
            if text.starts_with('\u{feff}') {
                text.remove(0);
            }
            let text = text.replace("\r\n", "\n").replace('\r', "\n");
            let frontmatter_valid = has_valid_skill_frontmatter(&text);
            if !frontmatter_valid {
                warnings.push(ToolIssue::warning(
                    "invalid_skill_frontmatter",
                    "SKILL.md não contém frontmatter reconhecível com name e description",
                    Some(folder_name.into()),
                    tool_path.clone(),
                    None,
                ));
            }
        }
    }

    if let Some(os) = TargetOs::current() {
        if manifest.interfaces.cli.is_some() {
            let has_run = manifest
                .commands
                .for_os(os)
                .and_then(|commands| commands.run.as_ref())
                .is_some_and(|argv| !argv.is_empty());
            if !has_run {
                warnings.push(ToolIssue::warning(
                    "unsupported_os",
                    "interface cli não possui comando run para este sistema operacional",
                    Some(folder_name.into()),
                    tool_path.clone(),
                    Some("$.interfaces.cli".into()),
                ));
            }
        }
        if manifest.interfaces.mcp.is_some() {
            let has_mcp = manifest
                .commands
                .for_os(os)
                .and_then(|commands| commands.mcp_or_run())
                .is_some_and(|argv| !argv.is_empty());
            if !has_mcp {
                warnings.push(ToolIssue::warning(
                    "unsupported_os",
                    "interface mcp não possui comando efetivo para este sistema operacional",
                    Some(folder_name.into()),
                    tool_path.clone(),
                    Some("$.interfaces.mcp".into()),
                ));
            }
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::duplicate_ids;

    #[test]
    fn duplicate_ids_retorna_todos_os_ids_repetidos() {
        let pairs = [
            ("mesmo", "pasta-a"),
            ("mesmo", "pasta-b"),
            ("unico", "pasta-c"),
        ];
        assert_eq!(duplicate_ids(&pairs), vec!["mesmo"]);
    }
}
