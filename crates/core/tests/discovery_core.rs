use jysnexus_core::discovery::{load_tool_doc, scan_tools, snapshot_fingerprint};
use std::fs;

#[test]
fn discovery_carrega_as_quatro_ferramentas_exemplo() {
    let tools_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("tools");
    let snapshot = scan_tools(&tools_dir);
    let ids: Vec<_> = snapshot.tools.iter().map(|tool| tool.id.as_str()).collect();
    assert!(ids.contains(&"exemplo-app"));
    assert!(ids.contains(&"exemplo-cli"));
    assert!(ids.contains(&"exemplo-mcp"));
    assert!(ids.contains(&"exemplo-skill"));
}

#[test]
fn discovery_retorna_problemas_e_snapshot_fingerprints() {
    let dir = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");
    fs::create_dir_all(&tools).unwrap();
    fs::create_dir(tools.join("sem-manifesto")).unwrap();

    let snapshot = scan_tools(&tools);
    assert!(snapshot
        .issues
        .iter()
        .any(|issue| issue.code == "missing_manifest"));
    let first = snapshot_fingerprint(&snapshot);
    assert_eq!(first, snapshot_fingerprint(&snapshot));
}

#[test]
fn load_doc_nao_le_fora_da_pasta() {
    let dir = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");
    fs::create_dir_all(tools.join("teste")).unwrap();
    let err = load_tool_doc(&tools, "../fora").unwrap_err();
    assert_eq!(err.code(), "tool_not_found");
}
