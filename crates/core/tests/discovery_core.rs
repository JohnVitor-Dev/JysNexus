use jysnexus_core::catalog::{
    add_entries_batch, add_watched_folder, relocate_entry, remove_watched_folder, CatalogEntry,
    CatalogEntrySource, MAX_WATCHED_FOLDERS,
};
use jysnexus_core::discovery::{
    inspect_batch_folder, read_doc, scan_catalog, snapshot_fingerprint,
};
use jysnexus_core::model::{IssueSeverity, ToolSource, ToolType};
use std::fs;

#[test]
fn discovery_carrega_quatro_ferramentas_v2_e_repo_tools_sem_erro() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");

    let manifests = [
        (
            "demo-app",
            r#"{"schemaVersion":2,"id":"demo-app","name":"Demo App","type":"app","actions":{"open":{"path":"index.html"}}}"#,
        ),
        (
            "demo-cli",
            r#"{"schemaVersion":2,"id":"demo-cli","name":"Demo CLI","type":"cli","actions":{"run":{"command":["python","main.py"]}}}"#,
        ),
        (
            "demo-mcp",
            r#"{"schemaVersion":2,"id":"demo-mcp","name":"Demo MCP","type":"mcp","actions":{"mcp":{"config":{"command":"python","args":["server.py"]}}}}"#,
        ),
        (
            "demo-skill",
            r#"{"schemaVersion":2,"id":"demo-skill","name":"Demo Skill","type":"skill","actions":{"skill":{"entry":"SKILL.md"}}}"#,
        ),
    ];

    for (folder, content) in manifests {
        let tool_dir = tools.join(folder);
        fs::create_dir_all(&tool_dir).unwrap();
        fs::write(tool_dir.join("jys.json"), content.as_bytes()).unwrap();
    }

    let snapshot = scan_catalog(&tools, data.path());
    assert_eq!(snapshot.tools.len(), 4);
    assert!(snapshot.tools.iter().any(|t| t.id == "demo-app" && t.tool_type == ToolType::App));
    assert!(snapshot.tools.iter().any(|t| t.id == "demo-cli" && t.tool_type == ToolType::Cli));
    assert!(snapshot.tools.iter().any(|t| t.id == "demo-mcp" && t.tool_type == ToolType::Mcp));
    assert!(snapshot.tools.iter().any(|t| t.id == "demo-skill" && t.tool_type == ToolType::Skill));
    assert!(
        snapshot
            .issues
            .iter()
            .all(|i| i.severity != IssueSeverity::Error),
        "erros inesperados no tempdir: {:?}",
        snapshot.issues
    );

    // Verifica que a pasta tools/ do repositório (categorizada e sem jys.json) não gera erros.
    let repo_data = tempfile::tempdir().unwrap();
    let repo_tools_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("tools");
    let repo_snapshot = scan_catalog(&repo_tools_dir, repo_data.path());
    assert!(
        repo_snapshot
            .issues
            .iter()
            .all(|i| i.severity != IssueSeverity::Error),
        "erros inesperados ao escanear tools/ do repositório: {:?}",
        repo_snapshot.issues
    );
}

#[test]
fn discovery_pasta_sem_manifesto_nao_gera_erro_e_fingerprint_estavel() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");
    fs::create_dir_all(&tools).unwrap();
    fs::create_dir(tools.join("sem-manifesto")).unwrap();

    let snapshot = scan_catalog(&tools, data.path());
    assert!(snapshot.tools.is_empty());
    assert!(snapshot.issues.is_empty());
    let first = snapshot_fingerprint(&snapshot);
    assert_eq!(first, snapshot_fingerprint(&snapshot));
}

#[test]
fn read_doc_lida_com_readme_e_notes() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");
    let folder = tools.join("doc-teste");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("jys.json"),
        r#"{"id":"doc-teste","name":"Doc Teste","type":"other","notes":"Anotação fallback"}"#
            .as_bytes(),
    )
    .unwrap();

    let snapshot = scan_catalog(&tools, data.path());
    assert_eq!(snapshot.tools.len(), 1);
    let doc = read_doc(&snapshot.tools[0]).unwrap();
    assert_eq!(doc.source, jysnexus_core::model::DocSource::Notes);
    assert_eq!(doc.content, "Anotação fallback");

    fs::write(folder.join("README.md"), b"# Ola").unwrap();
    let doc = read_doc(&snapshot.tools[0]).unwrap();
    assert_eq!(doc.source, jysnexus_core::model::DocSource::Readme);
    assert_eq!(doc.content, "# Ola");
}

#[test]
fn discovery_dois_niveis_com_guarda_e_pastas_ignoradas() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");

    // Nível 2 válido: tools/cli/meu-cli/jys.json
    let level2 = tools.join("cli").join("meu-cli");
    fs::create_dir_all(&level2).unwrap();
    fs::write(
        level2.join("jys.json"),
        br#"{"id":"meu-cli","name":"Meu CLI","type":"cli"}"#,
    )
    .unwrap();

    // Nível 1 com jys.json NÃO deve descer para subpastas nível 2.
    let level1 = tools.join("pai");
    let nested_inside_level1 = level1.join("sub");
    fs::create_dir_all(&nested_inside_level1).unwrap();
    fs::write(
        level1.join("jys.json"),
        br#"{"id":"pai-app","name":"Pai App","type":"app"}"#,
    )
    .unwrap();
    fs::write(
        nested_inside_level1.join("jys.json"),
        br#"{"id":"sub-ignorado","name":"Sub Ignorado","type":"cli"}"#,
    )
    .unwrap();

    // Diretórios ignorados (.git, .github, __pycache__, node_modules, target)
    for ignored in [".git", ".github", "__pycache__", "node_modules", "target"] {
        let p = tools.join(ignored).join("oculta");
        fs::create_dir_all(&p).unwrap();
        fs::write(
            p.join("jys.json"),
            br#"{"id":"nao-deve-aparecer","name":"Oculta","type":"cli"}"#,
        )
        .unwrap();
    }

    let snapshot = scan_catalog(&tools, data.path());
    let ids: Vec<&str> = snapshot.tools.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, vec!["meu-cli", "pai-app"]);
    assert!(snapshot.issues.is_empty());
}

#[test]
fn discovery_pastas_vigiadas_dedup_e_limite_dezesseis() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");
    fs::create_dir_all(&tools).unwrap();

    let watched_a = dir.path().join("meus-projetos");
    let watched_tool = watched_a.join("script-vigiado");
    fs::create_dir_all(&watched_tool).unwrap();
    fs::write(
        watched_tool.join("jys.json"),
        br#"{"id":"script-vigiado","name":"Script Vigiado","type":"cli"}"#,
    )
    .unwrap();
    // Subpasta sem jys.json na pasta vigiada é ignorada sem erro.
    fs::create_dir_all(watched_a.join("pasta-vazia")).unwrap();

    let list = add_watched_folder(data.path(), &watched_a).unwrap();
    assert_eq!(list.len(), 1);
    // Adicionar novamente a mesma pasta (ou com barra final) deduplica sem erro.
    let again = add_watched_folder(data.path(), &watched_a.join(".")).unwrap();
    assert_eq!(again.len(), 1);

    // Se tools_dir também for adicionada como vigiada ou se a mesma pasta estiver em catalog.json,
    // seen_dirs evita erro falso de duplicate_id.
    add_watched_folder(data.path(), &tools).unwrap();
    let ws_tool = tools.join("ws-unica");
    fs::create_dir_all(&ws_tool).unwrap();
    fs::write(
        ws_tool.join("jys.json"),
        r#"{"id":"ws-unica","name":"WS Única","type":"cli"}"#.as_bytes(),
    )
    .unwrap();

    let snapshot = scan_catalog(&tools, data.path());
    assert!(snapshot.issues.is_empty());
    let vigiada = snapshot
        .tools
        .iter()
        .find(|t| t.id == "script-vigiado")
        .unwrap();
    assert_eq!(vigiada.source, ToolSource::Watched);
    assert!(snapshot.tools.iter().any(|t| t.id == "ws-unica"));

    remove_watched_folder(data.path(), &tools).unwrap();
    // Limite de 16 pastas vigiadas.
    for i in 1..MAX_WATCHED_FOLDERS {
        let p = dir.path().join(format!("w-{i}"));
        fs::create_dir_all(&p).unwrap();
        add_watched_folder(data.path(), &p).unwrap();
    }
    let overflow = dir.path().join("w-overflow");
    fs::create_dir_all(&overflow).unwrap();
    let err = add_watched_folder(data.path(), &overflow).unwrap_err();
    assert_eq!(err.code(), "invalid_args");
}

#[test]
fn inspect_batch_folder_add_entries_batch_e_relocate() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let batch_root = dir.path().join("lote");

    let already = batch_root.join("ja-catalogada");
    let sem_manifesto = batch_root.join("Novo Script");
    let com_skill = batch_root.join("minha-skill");
    let oculta = batch_root.join(".oculta");
    fs::create_dir_all(&already).unwrap();
    fs::create_dir_all(&sem_manifesto).unwrap();
    fs::create_dir_all(&com_skill).unwrap();
    fs::create_dir_all(&oculta).unwrap();
    fs::write(
        sem_manifesto.join("README.md"),
        "# Novo Script\n\nFaz algo útil.".as_bytes(),
    )
    .unwrap();
    fs::write(com_skill.join("SKILL.md"), b"# Minha Skill\n\nAjuda agentes.").unwrap();

    let insp = inspect_batch_folder(&batch_root, &[already.clone()]).unwrap();
    assert!(insp.exists);
    assert_eq!(insp.skipped_existing, 1);
    assert_eq!(insp.candidates.len(), 2);
    assert_eq!(insp.candidates[0].suggested_card.name, "Novo Script");
    assert_eq!(insp.candidates[1].suggested_card.tool_type, ToolType::Skill);

    let entries: Vec<CatalogEntry> = insp
        .candidates
        .into_iter()
        .map(|c| CatalogEntry {
            id: c.suggested_card.id.clone(),
            path: c.path,
            source: CatalogEntrySource::External,
            card: Some(c.suggested_card),
        })
        .collect();
    let cat = add_entries_batch(data.path(), entries).unwrap();
    assert_eq!(cat.entries.len(), 2);

    // Relocalizar uma entrada para outra pasta existente.
    let moved = dir.path().join("novo-local");
    fs::create_dir_all(&moved).unwrap();
    let relocated = relocate_entry(data.path(), "minha-skill", &moved).unwrap();
    assert_eq!(relocated.path, dunce::canonicalize(&moved).unwrap());

    // Relocalizar para pasta inexistente falha com cwd_invalid.
    let err = relocate_entry(data.path(), "minha-skill", &dir.path().join("nao-existe"))
        .unwrap_err();
    assert_eq!(err.code(), "cwd_invalid");
}
