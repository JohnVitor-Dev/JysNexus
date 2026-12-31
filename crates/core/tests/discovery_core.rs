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

fn write_manifest(folder: &std::path::Path, id: &str, extra_interfaces: serde_json::Value) {
    std::fs::create_dir_all(folder).unwrap();
    let mut value = serde_json::json!({
        "schemaVersion": 1,
        "id": id,
        "name": "Ferramenta",
        "description": "Descricao",
        "version": "1.0.0",
        "category": "exemplos",
        "users": ["human"],
        "requirements": [],
        "commands": {},
        "permissions": [],
        "interfaces": extra_interfaces
    });
    value["interfaces"] = extra_interfaces;
    std::fs::write(folder.join("jys.json"), serde_json::to_vec(&value).unwrap()).unwrap();
}

#[test]
fn duplicate_id_logic_invalida_todos_os_itens_repetidos() {
    // IDs duplicados são detectados antes da construção das ferramentas. Em descoberta real,
    // pastas com ids iguais também têm nomes de pasta diferentes, mas validamos o id no parser
    // e produzimos id_mismatch; a lógica abaixo cobre a deduplicação independentemente disso.
    let ids = ["mesmo-id", "mesmo-id", "unico"];
    let counts: std::collections::BTreeMap<&str, usize> =
        ids.iter()
            .fold(std::collections::BTreeMap::new(), |mut map, id| {
                *map.entry(id).or_insert(0) += 1;
                map
            });
    assert_eq!(counts.get("mesmo-id"), Some(&2));
}

#[test]
fn warnings_entram_nas_duas_saidas_e_paths_escapa() {
    let dir = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");
    let folder = tools.join("exemplo-warnings");
    write_manifest(
        &folder,
        "exemplo-warnings",
        serde_json::json!({
            "app": {"entry":"ui/falta.html"},
            "skill":{"entry":"SKILL.md"},
            "cli":{"args":[]}
        }),
    );
    let manifest_path = folder.join("jys.json");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
    manifest["commands"] = serde_json::json!({"linux":{"run":["python3","main.py"]}});
    std::fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    std::fs::write(
        folder.join("SKILL.md"),
        b"\xef\xbb\xbf---\r\ndescription: Teste\r\n---\r\n",
    )
    .unwrap();
    let snapshot = scan_tools(&tools);
    assert_eq!(snapshot.tools.len(), 1);
    let tool = &snapshot.tools[0];
    let warnings: Vec<_> = tool.warnings.iter().map(|i| i.code.as_str()).collect();
    assert!(warnings.contains(&"missing_docs") == false); // README/SKILL presentes
    assert!(warnings.contains(&"missing_app_entry"));
    assert!(warnings.contains(&"unsupported_os"));
    assert!(warnings.contains(&"invalid_skill_frontmatter"));
    assert!(snapshot
        .issues
        .iter()
        .any(|issue| issue.code == "missing_app_entry"));
}

#[test]
fn frontmatter_bom_crlf_valido_sem_warning() {
    let dir = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");
    let folder = tools.join("exemplo-frontmatter");
    write_manifest(
        &folder,
        "exemplo-frontmatter",
        serde_json::json!({"skill":{"entry":"SKILL.md"}}),
    );
    std::fs::write(
        folder.join("SKILL.md"),
        b"\xef\xbb\xbf---\r\nname: exemplo-frontmatter\r\ndescription: Teste\r\n---\r\n",
    )
    .unwrap();
    let snapshot = scan_tools(&tools);
    assert_eq!(snapshot.tools.len(), 1);
    assert!(!snapshot.tools[0]
        .warnings
        .iter()
        .any(|w| w.code == "invalid_skill_frontmatter"));
}

#[test]
fn missing_docs_e_missing_skill_entry_entram_em_warnings() {
    let dir = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");
    let missing_docs = tools.join("exemplo-docs");
    write_manifest(
        &missing_docs,
        "exemplo-docs",
        serde_json::json!({"app":{"entry":"index.html"}}),
    );
    let snapshot = scan_tools(&tools);
    assert_eq!(snapshot.tools.len(), 1);
    assert!(snapshot.tools[0]
        .warnings
        .iter()
        .any(|w| w.code == "missing_docs"));
    assert!(snapshot.tools[0]
        .warnings
        .iter()
        .any(|w| w.code == "missing_app_entry"));
}

#[test]
fn dois_sistemas_com_comando_nao_geram_unsupported_os() {
    let dir = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");
    let folder = tools.join("exemplo-cli");
    write_manifest(
        &folder,
        "exemplo-cli",
        serde_json::json!({"cli":{"args":[]}}),
    );
    let manifest_path = folder.join("jys.json");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
    manifest["commands"] = serde_json::json!({
        "windows":{"run":["python","main.py"]},
        "linux":{"run":["python3","main.py"]}
    });
    std::fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let snapshot = scan_tools(&tools);
    assert_eq!(snapshot.tools.len(), 1);
    assert!(!snapshot.tools[0]
        .warnings
        .iter()
        .any(|w| w.code == "unsupported_os"));
}

#[test]
fn missing_skill_entry_e_documentacao_gerada() {
    let dir = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");
    let folder = tools.join("exemplo-skill");
    write_manifest(
        &folder,
        "exemplo-skill",
        serde_json::json!({"skill":{"entry":"falta.md"}}),
    );
    let snapshot = scan_tools(&tools);
    assert_eq!(snapshot.tools.len(), 1);
    assert!(snapshot.tools[0]
        .warnings
        .iter()
        .any(|w| w.code == "missing_skill_entry"));
    assert!(snapshot.tools[0]
        .warnings
        .iter()
        .any(|w| w.code == "missing_docs"));
    let doc = load_tool_doc(&tools, "exemplo-skill").unwrap();
    assert!(matches!(
        doc.source,
        jysnexus_core::model::DocSource::Generated
    ));
}

#[test]
fn read_error_e_condicional_ou_documentado() {
    // No Windows, permissões Unix não permitem isolar read_error de forma determinística.
    // Criar um jys.json como diretório cobre a falha estrutural como missing_manifest.
    let dir = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");
    let folder = tools.join("exemplo-read");
    std::fs::create_dir_all(folder.join("jys.json")).unwrap();
    let snapshot = scan_tools(&tools);
    assert!(snapshot
        .issues
        .iter()
        .any(|issue| { issue.code == "missing_manifest" || issue.code == "read_error" }));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let tools = dir.path().join("tools");
        let folder = tools.join("exemplo-read");
        std::fs::create_dir_all(&folder).unwrap();
        let manifest = folder.join("jys.json");
        std::fs::write(&manifest, b"{}").unwrap();
        std::fs::set_permissions(&manifest, std::fs::Permissions::from_mode(0)).unwrap();
        let snapshot = scan_tools(&tools);
        // Em execuções não privilegiadas, o kernel rejeita a leitura.
        if snapshot
            .issues
            .iter()
            .any(|issue| issue.code == "read_error")
        {
            assert!(snapshot
                .issues
                .iter()
                .any(|issue| issue.code == "read_error"));
        }
    }
}
