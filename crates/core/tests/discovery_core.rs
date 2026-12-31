use jysnexus_core::discovery::{read_doc, scan_catalog, snapshot_fingerprint};
use std::fs;

#[test]
fn discovery_carrega_as_quatro_ferramentas_exemplo_v2() {
    let data = tempfile::tempdir().unwrap();
    let tools_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("tools");
    let snapshot = scan_catalog(&tools_dir, data.path());
    let ids: Vec<_> = snapshot.tools.iter().map(|tool| tool.id.as_str()).collect();
    assert!(ids.contains(&"exemplo-app"));
    assert!(ids.contains(&"exemplo-cli"));
    assert!(ids.contains(&"exemplo-mcp"));
    assert!(ids.contains(&"exemplo-skill"));
    assert!(
        snapshot
            .issues
            .iter()
            .all(|i| i.severity != jysnexus_core::model::IssueSeverity::Error),
        "erros inesperados: {:?}",
        snapshot.issues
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
