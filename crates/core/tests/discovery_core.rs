use jysnexus_core::discovery::{read_doc, scan_catalog, snapshot_fingerprint};
use jysnexus_core::model::{IssueSeverity, ToolType};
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
