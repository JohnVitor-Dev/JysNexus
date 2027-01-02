//! Testes da ponte Tauri sem runtime/janela: paths e contrato JSON v2.

use jysnexus_app_lib::paths::{
    resolve_official_tools_dir, resolve_official_tools_dir_with, resolve_workspace,
};
use jysnexus_core::model::{
    ActionKind, ActivationState, ActivationStatus, AddToolInput, Agent, BackupImportMode,
    BackupImportResult, BackupSummary, BatchInspection, FolderInspection, InstallOfficialToolInput,
    IntegrationKind, OfficialCatalogItem, OfficialCatalogView, OfficialCategory, RunActionRequest,
    ToolActivationSummary, ToolCard, ToolSource, ToolType,
};
use jysnexus_core::organization::{
    CollectionInput, OrganizationView, ToolOrgPatch, ToolPageInput, ToolStatus,
};

#[test]
fn resolve_workspace_segue_a_precedencia() {
    let temp = tempfile::tempdir().unwrap();
    let data_dir = temp.path().join("data");
    let pref_dir = temp.path().join("pref");
    let repo_dir = temp.path().join("repo");
    let cwd_dir = temp.path().join("cwd");
    for dir in [&pref_dir, &repo_dir, &cwd_dir] {
        std::fs::create_dir_all(dir.join("tools")).unwrap();
    }

    assert_eq!(
        resolve_workspace(
            Some("  /caminho/env  "),
            Some(&pref_dir),
            true,
            Some(&repo_dir),
            Some(&cwd_dir),
            &data_dir
        ),
        std::path::PathBuf::from("/caminho/env")
    );

    // env vazia/espaços é ignorada; preferência com tools/ vence.
    assert_eq!(
        resolve_workspace(
            Some("   "),
            Some(&pref_dir),
            true,
            Some(&repo_dir),
            Some(&cwd_dir),
            &data_dir
        ),
        pref_dir
    );

    // preferência sem tools/ é ignorada → debug usa raiz do repositório.
    let pref_without_tools = temp.path().join("pref-sem-tools");
    std::fs::create_dir_all(&pref_without_tools).unwrap();
    assert_eq!(
        resolve_workspace(
            None,
            Some(&pref_without_tools),
            true,
            Some(&repo_dir),
            Some(&cwd_dir),
            &data_dir
        ),
        repo_dir
    );

    // fora de debug, cai para cwd com tools/.
    assert_eq!(
        resolve_workspace(
            None,
            Some(&pref_without_tools),
            false,
            Some(&repo_dir),
            Some(&cwd_dir),
            &data_dir
        ),
        cwd_dir
    );

    // último recurso: data_dir/workspace.
    let cwd_without_tools = temp.path().join("cwd-sem-tools");
    std::fs::create_dir_all(&cwd_without_tools).unwrap();
    assert_eq!(
        resolve_workspace(
            None,
            Some(&pref_without_tools),
            false,
            Some(&repo_dir),
            Some(&cwd_without_tools),
            &data_dir
        ),
        data_dir.join("workspace")
    );
    assert_eq!(
        resolve_workspace(None, None, false, None, None, &data_dir),
        data_dir.join("workspace")
    );
}

#[test]
fn contrato_json_v2_usa_camel_case_do_api_ts() {
    let request: RunActionRequest = serde_json::from_value(serde_json::json!({
        "toolId": "exemplo-cli",
        "action": "run"
    }))
    .unwrap();
    assert_eq!(request.tool_id, "exemplo-cli");
    assert_eq!(request.action, ActionKind::Run);

    let add_input: AddToolInput = serde_json::from_value(serde_json::json!({
        "path": "/caminho/ferramenta",
        "useInternalManifest": true,
        "card": {
            "id": "minha-cli",
            "name": "Minha CLI",
            "type": "cli",
            "actions": {
                "mcp": {
                    "serverName": "meu-mcp",
                    "config": { "command": "python", "args": ["server.py"] }
                }
            }
        }
    }))
    .unwrap();
    assert_eq!(add_input.card.id, "minha-cli");
    assert_eq!(add_input.card.tool_type, ToolType::Cli);
    assert!(add_input.use_internal_manifest);

    let card_json = serde_json::to_value(&add_input.card).unwrap();
    assert_eq!(card_json["actions"]["mcp"]["serverName"], "meu-mcp");

    let parsed_card: ToolCard = serde_json::from_value(serde_json::json!({
        "id": "minha-ideia",
        "name": "Minha Ideia",
        "type": "other"
    }))
    .unwrap();
    assert_eq!(parsed_card.tool_type, ToolType::Other);

    let agent: Agent = serde_json::from_value(serde_json::json!("opencode")).unwrap();
    assert_eq!(agent, Agent::Opencode);
    let kind: IntegrationKind = serde_json::from_value(serde_json::json!("skill")).unwrap();
    assert_eq!(kind, IntegrationKind::Skill);
}

#[test]
fn contrato_json_da_organizacao_usa_camel_case() {
    let page: ToolPageInput = serde_json::from_value(serde_json::json!({
        "purpose": "Serve para testar",
        "howTo": "Use assim",
        "examples": "exemplo",
        "notes": "anotação",
        "pending": [{ "id": "p1", "text": "Revisar", "done": false }]
    }))
    .unwrap();
    assert_eq!(page.how_to, "Use assim");
    assert_eq!(page.pending[0].text, "Revisar");

    let patch: ToolOrgPatch = serde_json::from_value(serde_json::json!({
        "status": "ready",
        "favorite": true,
        "collections": ["estudos"],
        "tags": ["python"]
    }))
    .unwrap();
    assert_eq!(patch.status, Some(ToolStatus::Ready));

    let view = OrganizationView {
        collections: vec![],
        tools: Default::default(),
        orphans: vec![],
        error: None,
    };
    let value = serde_json::to_value(&view).unwrap();
    assert!(value.get("collections").is_some());
    assert!(value.get("orphans").is_some());
    assert!(value.get("error").is_some());

    let input: CollectionInput = serde_json::from_value(
        serde_json::json!({ "id": "estudos", "name": "Estudos", "color": "#8b5cf6" }),
    )
    .unwrap();
    assert_eq!(input.name, "Estudos");
}

#[test]
fn resolve_official_tools_dir_segue_a_precedencia() {
    let temp = tempfile::tempdir().unwrap();
    let res_dir = temp.path().join("resources");
    let res_official = res_dir.join("official-tools");
    let repo_dir = temp.path().join("repo");
    let repo_tools = repo_dir.join("tools");
    let ws_dir = temp.path().join("workspace");
    let ws_tools = ws_dir.join("tools");
    let empty_dir = temp.path().join("empty");

    for dir in [&res_official, &repo_tools, &ws_tools] {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("catalog.json"), "{}").unwrap();
    }
    std::fs::create_dir_all(&empty_dir).unwrap();

    // 1. JYSNEXUS_OFFICIAL_TOOLS_DIR explícito (com trim) vence todos os outros.
    assert_eq!(
        resolve_official_tools_dir_with(
            Some("  /custom/official  "),
            Some(&res_dir),
            true,
            Some(&repo_dir),
            &ws_dir
        ),
        Some(std::path::PathBuf::from("/custom/official"))
    );

    // Env vazia/espaços é ignorada -> <resource_dir>/official-tools com catalog.json vence.
    assert_eq!(
        resolve_official_tools_dir_with(
            Some("   "),
            Some(&res_dir),
            true,
            Some(&repo_dir),
            &ws_dir
        ),
        Some(res_official.clone())
    );

    // Sem catalog.json em resource_dir -> em debug usa <repo_root>/tools.
    assert_eq!(
        resolve_official_tools_dir_with(
            None,
            Some(&empty_dir),
            true,
            Some(&repo_dir),
            &ws_dir
        ),
        Some(repo_tools)
    );

    // Fora de debug -> fallback para <workspace_dir>/tools.
    assert_eq!(
        resolve_official_tools_dir_with(
            None,
            Some(&empty_dir),
            false,
            Some(&repo_dir),
            &ws_dir
        ),
        Some(ws_tools)
    );

    // Sem catalog.json em nenhum lugar -> None.
    assert_eq!(
        resolve_official_tools_dir_with(None, Some(&empty_dir), false, None, &empty_dir),
        None
    );

    // Função pública usando resource_dir com official-tools/catalog.json vence repo_root.
    if std::env::var_os("JYSNEXUS_OFFICIAL_TOOLS_DIR").is_none() {
        assert_eq!(
            resolve_official_tools_dir(Some(&res_dir), &empty_dir),
            Some(res_official)
        );
    }
}

#[test]
fn contrato_json_v0_2_0_usa_camel_case_do_api_ts() {
    // 5 variantes de Agent e ToolSource::Watched
    for (raw, expected) in [
        ("opencode", Agent::Opencode),
        ("copilot", Agent::Copilot),
        ("cursor", Agent::Cursor),
        ("claude", Agent::Claude),
        ("agents", Agent::Agents),
    ] {
        let parsed: Agent = serde_json::from_value(serde_json::json!(raw)).unwrap();
        assert_eq!(parsed, expected);
        assert_eq!(serde_json::to_value(parsed).unwrap(), raw);
    }
    let watched: ToolSource = serde_json::from_value(serde_json::json!("watched")).unwrap();
    assert_eq!(watched, ToolSource::Watched);
    assert_eq!(serde_json::to_value(ToolSource::Watched).unwrap(), "watched");

    // RunActionRequest com argsOverride
    let req_with_args: RunActionRequest = serde_json::from_value(serde_json::json!({
        "toolId": "scriptorium",
        "action": "run",
        "argsOverride": ["--help", "--verbose"]
    }))
    .unwrap();
    assert_eq!(
        req_with_args.args_override,
        Some(vec!["--help".to_string(), "--verbose".to_string()])
    );
    let req_json = serde_json::to_value(&req_with_args).unwrap();
    assert_eq!(req_json["toolId"], "scriptorium");
    assert_eq!(req_json["argsOverride"], serde_json::json!(["--help", "--verbose"]));

    // OfficialCatalogView + InstallOfficialToolInput
    let view = OfficialCatalogView {
        available: true,
        root_dir: Some("/official".into()),
        categories: vec![OfficialCategory {
            id: "skills".into(),
            name: "Skills".into(),
            description: "Desc".into(),
        }],
        items: vec![OfficialCatalogItem {
            relative_path: "skills/diakosmo".into(),
            category: "skills".into(),
            featured: true,
            card: ToolCard {
                schema_version: Some(2),
                id: "diakosmo".into(),
                name: "Diakosmo".into(),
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
            installed: true,
            installed_dir: Some("/data/installed-tools/skills/diakosmo".into()),
            installed_version: Some("1.0.0".into()),
            update_available: false,
        }],
        error: None,
    };
    let view_json = serde_json::to_value(&view).unwrap();
    assert_eq!(view_json["rootDir"], "/official");
    assert_eq!(view_json["items"][0]["relativePath"], "skills/diakosmo");
    assert_eq!(
        view_json["items"][0]["installedDir"],
        "/data/installed-tools/skills/diakosmo"
    );

    let install_input: InstallOfficialToolInput = serde_json::from_value(serde_json::json!({
        "toolId": "diakosmo",
        "targetParentDir": "/custom/dir"
    }))
    .unwrap();
    assert_eq!(install_input.tool_id, "diakosmo");
    assert_eq!(
        install_input.target_parent_dir,
        Some(std::path::PathBuf::from("/custom/dir"))
    );

    // ToolActivationSummary (campo `type`)
    let summary = ToolActivationSummary {
        tool_id: "meu-mcp".into(),
        tool_name: "Meu MCP".into(),
        tool_type: ToolType::Mcp,
        in_catalog: true,
        activations: vec![ActivationStatus {
            agent: Agent::Cursor,
            kind: IntegrationKind::Mcp,
            state: ActivationState::Active,
            available: true,
            message: None,
            target_path: Some(".cursor/mcp.json".into()),
            entry_key: Some("meu-mcp".into()),
            snippet: None,
        }],
    };
    let summary_json = serde_json::to_value(&summary).unwrap();
    assert_eq!(summary_json["toolId"], "meu-mcp");
    assert_eq!(summary_json["toolName"], "Meu MCP");
    assert_eq!(summary_json["type"], "mcp");
    assert_eq!(summary_json["inCatalog"], true);
    assert_eq!(summary_json["activations"][0]["targetPath"], ".cursor/mcp.json");

    // BatchInspection
    let batch = BatchInspection {
        root_path: std::path::PathBuf::from("/lote"),
        exists: true,
        candidates: vec![FolderInspection {
            path: std::path::PathBuf::from("/lote/tool-a"),
            folder_name: "tool-a".into(),
            exists: true,
            has_manifest: false,
            manifest_error: None,
            has_readme: true,
            has_skill_md: false,
            suggested_card: ToolCard {
                schema_version: Some(2),
                id: "tool-a".into(),
                name: "Tool A".into(),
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
        }],
        skipped_existing: 2,
    };
    let batch_json = serde_json::to_value(&batch).unwrap();
    assert_eq!(batch_json["rootPath"], "/lote");
    assert_eq!(batch_json["skippedExisting"], 2);
    assert_eq!(batch_json["candidates"][0]["folderName"], "tool-a");

    // BackupSummary + BackupImportResult + BackupImportMode
    let backup_summary = BackupSummary {
        exported_at: Some("2027-01-01T00:00:00Z".into()),
        app_version: Some("0.2.0".into()),
        catalog_entries: 3,
        watched_folders: 1,
        collections: 2,
        organized_tools: 3,
        missing_paths_on_host: 1,
        conflicting_tool_ids: vec!["conflito-a".into()],
    };
    let bs_json = serde_json::to_value(&backup_summary).unwrap();
    assert_eq!(bs_json["exportedAt"], "2027-01-01T00:00:00Z");
    assert_eq!(bs_json["appVersion"], "0.2.0");
    assert_eq!(bs_json["catalogEntries"], 3);
    assert_eq!(bs_json["watchedFolders"], 1);
    assert_eq!(bs_json["organizedTools"], 3);
    assert_eq!(bs_json["missingPathsOnHost"], 1);
    assert_eq!(bs_json["conflictingToolIds"], serde_json::json!(["conflito-a"]));

    let import_result = BackupImportResult {
        added_tools: 2,
        skipped_tools: 1,
        added_watched_folders: 1,
        merged_collections: 2,
        warnings: vec!["aviso".into()],
    };
    let ir_json = serde_json::to_value(&import_result).unwrap();
    assert_eq!(ir_json["addedTools"], 2);
    assert_eq!(ir_json["skippedTools"], 1);
    assert_eq!(ir_json["addedWatchedFolders"], 1);
    assert_eq!(ir_json["mergedCollections"], 2);

    let mode: BackupImportMode = serde_json::from_value(serde_json::json!("replace")).unwrap();
    assert_eq!(mode, BackupImportMode::Replace);
}
