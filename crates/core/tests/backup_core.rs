//! Testes de backup/portabilidade (`backup.rs`) e `Core::resolve_issue_folder`.

use jysnexus_core::backup::{
    export_backup, import_backup, inspect_backup, MAX_BACKUP_BYTES, PREF_SIDEBAR_COLLAPSED,
};
use jysnexus_core::catalog::{
    add_entry, add_watched_folder, load_catalog, save_catalog, CatalogEntry, CatalogEntrySource,
    CatalogFile, MAX_WATCHED_FOLDERS,
};
use jysnexus_core::model::{
    BackupImportMode, CoreConfig, CoreEvent, ToolCard, ToolStatus, ToolType,
};
use jysnexus_core::organization::{
    create_collection, load_organization, update_tool_meta, CollectionInput, ToolOrgPatch,
    PREF_EDITOR_ARGV,
};
use jysnexus_core::state::Store;
use jysnexus_core::Core;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

fn card(id: &str, name: &str) -> ToolCard {
    ToolCard {
        schema_version: Some(2),
        id: id.into(),
        name: name.into(),
        tool_type: ToolType::Cli,
        description: Some("Desc".into()),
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
fn exporta_inspeciona_e_importa_em_modos_merge_e_replace() {
    let src_tmp = tempfile::tempdir().unwrap();
    let src_ws = src_tmp.path().join("ws");
    let src_data = src_tmp.path().join("data");
    let tool_a_dir = src_tmp.path().join("tool-a");
    let watched_dir = src_tmp.path().join("watched");
    fs::create_dir_all(&src_ws).unwrap();
    fs::create_dir_all(&src_data).unwrap();
    fs::create_dir_all(&tool_a_dir).unwrap();
    fs::create_dir_all(&watched_dir).unwrap();

    let src_store = Store::open(&src_data.join("jysnexus.db")).unwrap();
    src_store
        .set_preference(PREF_EDITOR_ARGV, r#"["code","{path}"]"#)
        .unwrap();
    src_store
        .set_preference(PREF_SIDEBAR_COLLAPSED, "true")
        .unwrap();

    add_entry(
        &src_data,
        CatalogEntry {
            id: "tool-a".into(),
            path: tool_a_dir.clone(),
            source: CatalogEntrySource::External,
            card: Some(card("tool-a", "Tool A")),
        },
    )
    .unwrap();
    add_entry(
        &src_data,
        CatalogEntry {
            id: "tool-missing".into(),
            path: src_tmp.path().join("sumida"),
            source: CatalogEntrySource::External,
            card: Some(card("tool-missing", "Tool Sumida")),
        },
    )
    .unwrap();
    add_watched_folder(&src_data, &watched_dir).unwrap();

    create_collection(
        &src_ws,
        &CollectionInput {
            id: Some("col-1".into()),
            name: "Coleção 1".into(),
            description: None,
            color: None,
        },
    )
    .unwrap();
    update_tool_meta(
        &src_ws,
        "tool-a",
        &ToolOrgPatch {
            status: Some(ToolStatus::Ready),
            favorite: Some(true),
            collections: Some(vec!["col-1".into()]),
            tags: Some(vec!["rust".into()]),
        },
    )
    .unwrap();

    let backup_path = src_tmp.path().join("backup.json");
    let export_summary = export_backup(&src_data, &src_ws, &src_store, &backup_path).unwrap();
    assert_eq!(export_summary.catalog_entries, 2);
    assert_eq!(export_summary.watched_folders, 1);
    assert_eq!(export_summary.collections, 1);
    assert_eq!(export_summary.organized_tools, 1);
    assert_eq!(export_summary.missing_paths_on_host, 1);

    // Destino já tem "tool-a" com nome diferente -> merge deve preservar.
    let dst_tmp = tempfile::tempdir().unwrap();
    let dst_ws = dst_tmp.path().join("ws");
    let dst_data = dst_tmp.path().join("data");
    fs::create_dir_all(&dst_ws).unwrap();
    fs::create_dir_all(&dst_data).unwrap();
    let dst_store = Store::open(&dst_data.join("jysnexus.db")).unwrap();

    add_entry(
        &dst_data,
        CatalogEntry {
            id: "tool-a".into(),
            path: tool_a_dir.clone(),
            source: CatalogEntrySource::External,
            card: Some(card("tool-a", "Tool A Local")),
        },
    )
    .unwrap();

    let insp = inspect_backup(&backup_path, &dst_data).unwrap();
    assert_eq!(insp.conflicting_tool_ids, vec!["tool-a"]);
    assert_eq!(insp.missing_paths_on_host, 1);

    let merge_res =
        import_backup(&backup_path, BackupImportMode::Merge, &dst_data, &dst_ws, &dst_store)
            .unwrap();
    assert_eq!(merge_res.added_tools, 1);
    assert_eq!(merge_res.skipped_tools, 1);
    assert_eq!(merge_res.added_watched_folders, 1);
    assert_eq!(merge_res.merged_collections, 1);
    assert_eq!(merge_res.warnings.len(), 1);

    let merged_cat = load_catalog(&dst_data).unwrap();
    assert_eq!(merged_cat.entries.len(), 2);
    assert_eq!(
        merged_cat
            .entries
            .iter()
            .find(|e| e.id == "tool-a")
            .unwrap()
            .card
            .as_ref()
            .unwrap()
            .name,
        "Tool A Local"
    );
    assert_eq!(
        dst_store
            .get_preference(PREF_EDITOR_ARGV)
            .unwrap()
            .as_deref(),
        Some(r#"["code","{path}"]"#)
    );

    // Replace substitui integralmente.
    let replace_res = import_backup(
        &backup_path,
        BackupImportMode::Replace,
        &dst_data,
        &dst_ws,
        &dst_store,
    )
    .unwrap();
    assert_eq!(replace_res.added_tools, 2);
    let replaced_cat = load_catalog(&dst_data).unwrap();
    assert_eq!(
        replaced_cat
            .entries
            .iter()
            .find(|e| e.id == "tool-a")
            .unwrap()
            .card
            .as_ref()
            .unwrap()
            .name,
        "Tool A"
    );
    let replaced_org = load_organization(&dst_ws).unwrap();
    assert!(replaced_org.tools["tool-a"].favorite);
}

#[test]
fn backup_invalido_ou_gigante_nunca_sobrescreve_estado_em_replace() {
    let tmp = tempfile::tempdir().unwrap();
    let ws = tmp.path().join("ws");
    let data = tmp.path().join("data");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&data).unwrap();
    let store = Store::open(&data.join("jysnexus.db")).unwrap();

    save_catalog(
        &data,
        &CatalogFile {
            schema_version: 1,
            entries: vec![CatalogEntry {
                id: "preservar".into(),
                path: tmp.path().to_path_buf(),
                source: CatalogEntrySource::External,
                card: Some(card("preservar", "Preservar")),
            }],
            watched_folders: Vec::new(),
        },
    )
    .unwrap();

    // 1. Backup com atalho inválido
    let bad_shortcut = tmp.path().join("bad-shortcut.json");
    fs::write(
        &bad_shortcut,
        r#"{
  "schemaVersion": 1,
  "catalog": { "schemaVersion": 1, "entries": [], "watchedFolders": [] },
  "organization": { "schemaVersion": 1, "collections": [], "tools": {} },
  "preferences": { "shortcut.editor.argv": "nao-e-json" }
}"#,
    )
    .unwrap();
    let err = import_backup(&bad_shortcut, BackupImportMode::Replace, &data, &ws, &store)
        .unwrap_err();
    assert_eq!(err.code(), "invalid_config");
    assert_eq!(load_catalog(&data).unwrap().entries[0].id, "preservar");

    // 2. Backup com > 16 pastas vigiadas
    let too_many_watched: Vec<PathBuf> = (0..=MAX_WATCHED_FOLDERS)
        .map(|i| tmp.path().join(format!("w-{i}")))
        .collect();
    let bad_watched = tmp.path().join("bad-watched.json");
    fs::write(
        &bad_watched,
        serde_json::json!({
            "schemaVersion": 1,
            "catalog": { "schemaVersion": 1, "entries": [], "watchedFolders": too_many_watched },
            "organization": { "schemaVersion": 1, "collections": [], "tools": {} },
            "preferences": {}
        })
        .to_string(),
    )
    .unwrap();
    let err = inspect_backup(&bad_watched, &data).unwrap_err();
    assert_eq!(err.code(), "invalid_args");

    // 3. Backup acima de 16 MiB
    let huge = tmp.path().join("huge.json");
    {
        let mut f = fs::File::create(&huge).unwrap();
        f.set_len(MAX_BACKUP_BYTES + 1).unwrap();
        f.flush().unwrap();
    }
    let err = inspect_backup(&huge, &data).unwrap_err();
    assert_eq!(err.code(), "invalid_args");
}

#[tokio::test]
async fn core_import_backup_atualiza_watcher_emite_eventos_e_resolve_issue_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let ws = tmp.path().join("ws");
    let tools = ws.join("tools");
    let data = tmp.path().join("data");
    let watched = tmp.path().join("watched");
    fs::create_dir_all(&watched).unwrap();

    // Cria backup válido com `watched` como pasta vigiada.
    let backup_path = tmp.path().join("bkp.json");
    fs::write(
        &backup_path,
        serde_json::json!({
            "schemaVersion": 1,
            "catalog": { "schemaVersion": 1, "entries": [], "watchedFolders": [watched] },
            "organization": {
                "schemaVersion": 1,
                "collections": [{ "id": "col-bkp", "name": "Backup Col" }],
                "tools": {}
            },
            "preferences": {}
        })
        .to_string(),
    )
    .unwrap();

    let core = Core::open(CoreConfig {
        workspace_dir: ws.clone(),
        tools_dir: tools.clone(),
        data_dir: data,
        official_tools_dir: None,
    })
    .await
    .unwrap();
    core.list_tools().await.unwrap();

    let mut rx = core.subscribe();
    let res = core
        .import_backup(&backup_path, BackupImportMode::Merge)
        .await
        .unwrap();
    assert_eq!(res.added_watched_folders, 1);
    assert_eq!(res.merged_collections, 1);

    let mut saw_tools = false;
    let mut saw_org = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
    while tokio::time::Instant::now() < deadline && (!saw_tools || !saw_org) {
        if let Ok(Ok(ev)) = tokio::time::timeout(Duration::from_millis(200), rx.recv()).await {
            match ev {
                CoreEvent::ToolsChanged { .. } => saw_tools = true,
                CoreEvent::OrganizationChanged { .. } => saw_org = true,
                _ => {}
            }
        }
    }
    assert!(saw_tools, "ToolsChanged esperado após import_backup");
    assert!(saw_org, "OrganizationChanged esperado após import_backup");

    // Cria ferramenta na pasta vigiada recém-importada e valida que o watcher reescaneia.
    let watched_tool = watched.join("dinamica");
    fs::create_dir_all(&watched_tool).unwrap();
    fs::write(
        watched_tool.join("jys.json"),
        r#"{"id":"dinamica","name":"Dinâmica","type":"cli"}"#.as_bytes(),
    )
    .unwrap();

    let mut detected = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    while tokio::time::Instant::now() < deadline {
        if core
            .list_tools()
            .await
            .unwrap()
            .tools
            .iter()
            .any(|t| t.id == "dinamica")
        {
            detected = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(detected, "watcher deveria detectar ferramenta na pasta vigiada importada");

    // Testa Core::resolve_issue_folder com relativo, absoluto e ausente.
    let ws_tool = tools.join("local-t");
    fs::create_dir_all(&ws_tool).unwrap();
    fs::write(ws_tool.join("jys.json"), b"{bad").unwrap();
    let resolved_rel = core.resolve_issue_folder("tools/local-t/jys.json").unwrap();
    assert_eq!(resolved_rel, dunce::canonicalize(&ws_tool).unwrap());

    let resolved_abs = core
        .resolve_issue_folder(&watched_tool.to_string_lossy())
        .unwrap();
    assert_eq!(resolved_abs, dunce::canonicalize(&watched_tool).unwrap());

    let err = core.resolve_issue_folder("tools/nao-existe").unwrap_err();
    assert_eq!(err.code(), "cwd_invalid");

    core.shutdown().await;
}
