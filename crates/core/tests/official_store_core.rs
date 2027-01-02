//! Testes do Catálogo Oficial (`official_store.rs`).

use jysnexus_core::catalog::{load_catalog, CatalogEntry, CatalogEntrySource};
use jysnexus_core::discovery::scan_catalog;
use jysnexus_core::model::{
    CoreConfig, InstallOfficialToolInput, Tool, ToolCard, ToolSource, ToolType,
};
use jysnexus_core::official_store::{install_official_tool, list_official_catalog};
use jysnexus_core::Core;
use std::fs;
use std::path::Path;

fn write_official_repo(root: &Path) {
    let skill_dir = root.join("skills").join("minha-skill");
    let cli_dir = root.join("cli").join("meu-cli");
    fs::create_dir_all(skill_dir.join(".git")).unwrap();
    fs::create_dir_all(cli_dir.join("__pycache__")).unwrap();
    fs::write(skill_dir.join("SKILL.md"), b"# Minha Skill\n").unwrap();
    fs::write(skill_dir.join(".git").join("HEAD"), b"ref: refs/heads/main").unwrap();
    fs::write(cli_dir.join("main.py"), b"print('oi')\n").unwrap();
    fs::write(cli_dir.join("temp.pyc"), b"compiled").unwrap();
    fs::write(cli_dir.join("temp.pyo"), b"optimized").unwrap();
    fs::write(cli_dir.join("__pycache__").join("x.pyc"), b"cached").unwrap();

    let catalog_json = r#"{
  "schemaVersion": 1,
  "categories": [
    { "id": "skills", "name": "Skills", "description": "Skills oficiais" },
    { "id": "cli", "name": "CLI", "description": "Ferramentas CLI" }
  ],
  "tools": [
    {
      "relativePath": "skills/minha-skill",
      "category": "skills",
      "featured": true,
      "card": {
        "schemaVersion": 2,
        "id": "minha-skill",
        "name": "Minha Skill",
        "type": "skill",
        "description": "Skill oficial de teste"
      }
    },
    {
      "relativePath": "cli/meu-cli",
      "category": "cli",
      "featured": false,
      "card": {
        "schemaVersion": 2,
        "id": "meu-cli",
        "name": "Meu CLI",
        "type": "cli",
        "actions": {
          "run": { "command": ["python", "main.py"] }
        }
      }
    }
  ]
}"#;
    fs::write(root.join("catalog.json"), catalog_json).unwrap();
}

#[test]
fn catalogo_ausente_ou_invalido_nao_falha_fatalmente() {
    let view_none = list_official_catalog(None, &[]);
    assert!(!view_none.available);
    assert!(view_none.error.is_none());

    let tmp = tempfile::tempdir().unwrap();
    let view_missing = list_official_catalog(Some(tmp.path()), &[]);
    assert!(!view_missing.available);
    assert!(view_missing.error.is_none());

    // Traversal em relativePath gera erro controlado no view.
    fs::create_dir_all(tmp.path().join("ok")).unwrap();
    fs::write(
        tmp.path().join("catalog.json"),
        r#"{
  "schemaVersion": 1,
  "categories": [],
  "tools": [{
    "relativePath": "../fora",
    "category": "skills",
    "card": { "schemaVersion": 2, "id": "evil-tool", "name": "Evil", "type": "skill" }
  }]
}"#,
    )
    .unwrap();
    let view_bad = list_official_catalog(Some(tmp.path()), &[]);
    assert!(!view_bad.available);
    assert!(view_bad.error.is_some());

    // IDs duplicados no catálogo oficial também são rejeitados.
    fs::write(
        tmp.path().join("catalog.json"),
        r#"{
  "schemaVersion": 1,
  "categories": [],
  "tools": [
    {
      "relativePath": "ok",
      "category": "skills",
      "card": { "schemaVersion": 2, "id": "dup-tool", "name": "A", "type": "skill" }
    },
    {
      "relativePath": "ok",
      "category": "skills",
      "card": { "schemaVersion": 2, "id": "dup-tool", "name": "B", "type": "skill" }
    }
  ]
}"#,
    )
    .unwrap();
    let view_dup = list_official_catalog(Some(tmp.path()), &[]);
    assert!(!view_dup.available);
    assert!(view_dup.error.is_some());
}

#[test]
fn instala_ferramenta_oficial_sem_jys_json_ignora_lixo_e_nao_sobrescreve() {
    let tmp = tempfile::tempdir().unwrap();
    let official_root = tmp.path().join("official");
    let data_dir = tmp.path().join("data");
    fs::create_dir_all(&official_root).unwrap();
    fs::create_dir_all(&data_dir).unwrap();
    write_official_repo(&official_root);

    let view = list_official_catalog(Some(&official_root), &[]);
    assert!(view.available);
    assert_eq!(view.categories.len(), 2);
    assert_eq!(view.items.len(), 2);
    assert!(!view.items[0].installed);

    // 1. Instalação no destino padrão (<data_dir>/installed-tools/<category>/<id>)
    let installed = install_official_tool(
        Some(&official_root),
        &data_dir,
        &[],
        InstallOfficialToolInput {
            tool_id: "meu-cli".into(),
            target_parent_dir: None,
        },
    )
    .unwrap();
    assert_eq!(installed.source, CatalogEntrySource::External);
    let expected_dir = dunce::canonicalize(
        data_dir
            .join("installed-tools")
            .join("cli")
            .join("meu-cli"),
    )
    .unwrap();
    assert_eq!(installed.path, expected_dir);
    assert!(expected_dir.join("main.py").is_file());
    assert!(!expected_dir.join("jys.json").exists());
    assert!(!expected_dir.join("__pycache__").exists());
    assert!(!expected_dir.join("temp.pyc").exists());
    assert!(!expected_dir.join("temp.pyo").exists());

    // 2. Segunda instalação do mesmo id falha com already_exists antes de copiar.
    let custom_parent = tmp.path().join("custom");
    fs::create_dir_all(&custom_parent).unwrap();
    let dup_err = install_official_tool(
        Some(&official_root),
        &data_dir,
        &[],
        InstallOfficialToolInput {
            tool_id: "meu-cli".into(),
            target_parent_dir: Some(custom_parent.clone()),
        },
    )
    .unwrap_err();
    assert_eq!(dup_err.code(), "already_exists");
    assert!(!custom_parent.join("meu-cli").exists());

    // 3. Se o diretório destino já existir, retorna integration_conflict sem sobrescrever.
    let conflict_dest = custom_parent.join("minha-skill");
    fs::create_dir_all(&conflict_dest).unwrap();
    fs::write(conflict_dest.join("sentinel.txt"), b"preservar").unwrap();
    let conflict_err = install_official_tool(
        Some(&official_root),
        &data_dir,
        &[],
        InstallOfficialToolInput {
            tool_id: "minha-skill".into(),
            target_parent_dir: Some(custom_parent.clone()),
        },
    )
    .unwrap_err();
    assert_eq!(conflict_err.code(), "integration_conflict");
    assert_eq!(
        fs::read_to_string(conflict_dest.join("sentinel.txt")).unwrap(),
        "preservar"
    );

    // 4. Verifica que o snapshot inclui a ferramenta instalada e o catálogo oficial reflete installed=true.
    let snap = scan_catalog(&tmp.path().join("tools"), &data_dir);
    assert_eq!(snap.tools.len(), 1);
    let view_after = list_official_catalog(Some(&official_root), &snap.tools);
    let cli_item = view_after
        .items
        .iter()
        .find(|i| i.card.id == "meu-cli")
        .unwrap();
    assert!(cli_item.installed);
    assert!(cli_item.installed_dir.is_some());

    // 5. Instalação para outra pasta customizada funciona e pula .git.
    let other_parent = tmp.path().join("skills-dest");
    fs::create_dir_all(&other_parent).unwrap();
    let skill_entry = install_official_tool(
        Some(&official_root),
        &data_dir,
        &snap.tools,
        InstallOfficialToolInput {
            tool_id: "minha-skill".into(),
            target_parent_dir: Some(other_parent.clone()),
        },
    )
    .unwrap();
    assert!(skill_entry.path.join("SKILL.md").is_file());
    assert!(!skill_entry.path.join(".git").exists());
    assert!(!skill_entry.path.join("jys.json").exists());
    assert_eq!(load_catalog(&data_dir).unwrap().entries.len(), 2);
}

#[test]
fn verifica_duplicata_contra_snapshot_do_workspace_antes_de_copiar() {
    let tmp = tempfile::tempdir().unwrap();
    let official_root = tmp.path().join("official");
    let data_dir = tmp.path().join("data");
    let ws_dir = tmp.path().join("ws-skill");
    fs::create_dir_all(&official_root).unwrap();
    fs::create_dir_all(&data_dir).unwrap();
    fs::create_dir_all(&ws_dir).unwrap();
    write_official_repo(&official_root);

    let existing = Tool::from_card(
        ToolCard {
            schema_version: Some(2),
            id: "minha-skill".into(),
            name: "Já Existe".into(),
            tool_type: ToolType::Skill,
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
        ws_dir,
        ToolSource::Workspace,
        true,
        Vec::new(),
    );

    let err = install_official_tool(
        Some(&official_root),
        &data_dir,
        &[existing],
        InstallOfficialToolInput {
            tool_id: "minha-skill".into(),
            target_parent_dir: None,
        },
    )
    .unwrap_err();
    assert_eq!(err.code(), "already_exists");
    assert!(!data_dir
        .join("installed-tools")
        .join("skills")
        .join("minha-skill")
        .exists());
}

#[tokio::test]
async fn core_lista_e_instala_do_catalogo_oficial_do_repositorio() {
    let tmp = tempfile::tempdir().unwrap();
    let ws = tmp.path().join("ws");
    let tools = ws.join("tools");
    let data = tmp.path().join("data");
    let repo_tools = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("tools");

    let core = Core::open(CoreConfig {
        workspace_dir: ws,
        tools_dir: tools,
        data_dir: data,
        official_tools_dir: Some(repo_tools),
    })
    .await
    .unwrap();

    let view = core.list_official_catalog().await.unwrap();
    assert!(view.available);
    assert_eq!(view.items.len(), 4);
    assert!(view.items.iter().any(|i| i.card.id == "diakosmo"));
    assert!(view.items.iter().any(|i| i.card.id == "scriptorium"));

    let installed = core
        .install_official_tool(InstallOfficialToolInput {
            tool_id: "diakosmo".into(),
            target_parent_dir: None,
        })
        .await
        .unwrap();
    assert_eq!(installed.id, "diakosmo");
    assert_eq!(installed.source, ToolSource::External);
    assert!(!installed.dir.join("jys.json").exists());
    assert!(installed.dir.join("SKILL.md").is_file());

    let after = core.list_official_catalog().await.unwrap();
    assert!(after
        .items
        .iter()
        .find(|i| i.card.id == "diakosmo")
        .unwrap()
        .installed);

    let _ = CatalogEntry {
        id: "diakosmo".into(),
        path: installed.dir,
        source: CatalogEntrySource::External,
        card: None,
    };
    core.shutdown().await;
}
