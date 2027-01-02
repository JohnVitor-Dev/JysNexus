use jysnexus_core::model::{
    ActivationState, AddToolInput, Agent, CoreConfig, InstallOfficialToolInput, IntegrationKind,
    McpAction, RemoveOrphanIntegrationInput, ToolActions, ToolCard, ToolType,
};
use jysnexus_core::{Core, CoreError};
use std::fs;
use std::path::Path;

fn write_official_catalog(official_dir: &Path, version: &str, body: &str) {
    let skill_dir = official_dir.join("skills").join("sample-skill");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(skill_dir.join("SKILL.md"), body).unwrap();
    let catalog = serde_json::json!({
        "schemaVersion": 1,
        "categories": [
            { "id": "skills", "name": "Skills", "description": "Skills oficiais" }
        ],
        "tools": [
            {
                "relativePath": "skills/sample-skill",
                "category": "skills",
                "featured": true,
                "card": {
                    "schemaVersion": 2,
                    "id": "sample-skill",
                    "name": "Sample Skill",
                    "type": "skill",
                    "version": version,
                    "description": "Skill de teste"
                }
            }
        ]
    });
    fs::write(
        official_dir.join("catalog.json"),
        serde_json::to_string_pretty(&catalog).unwrap(),
    )
    .unwrap();
}

#[tokio::test]
async fn integration_workspace_alterna_projetos_preservando_ledger_em_ambos() {
    let tmp = tempfile::tempdir().unwrap();
    let ws_default = tmp.path().join("default-ws");
    let proj_a = tmp.path().join("project-a");
    let proj_b = tmp.path().join("project-b");
    let tool_dir = tmp.path().join("mcp-tool");
    fs::create_dir_all(&ws_default).unwrap();
    fs::create_dir_all(&proj_a).unwrap();
    fs::create_dir_all(&proj_b).unwrap();
    fs::create_dir_all(&tool_dir).unwrap();

    let core = Core::open(CoreConfig {
        workspace_dir: ws_default.clone(),
        tools_dir: ws_default.join("tools"),
        data_dir: tmp.path().join("data"),
        official_tools_dir: None,
    })
    .await
    .unwrap();

    core.add_tool(AddToolInput {
        path: tool_dir,
        use_internal_manifest: false,
        card: ToolCard {
            schema_version: Some(2),
            id: "meu-mcp".into(),
            name: "Meu MCP".into(),
            tool_type: ToolType::Mcp,
            description: None,
            version: None,
            status: None,
            category: None,
            tags: None,
            users: None,
            link: None,
            notes: None,
            actions: Some(ToolActions {
                mcp: Some(McpAction {
                    server_name: Some("meu-mcp".into()),
                    instructions: None,
                    config: Some(serde_json::json!({ "command": "python", "args": ["srv.py"] })),
                }),
                ..Default::default()
            }),
        },
    })
    .await
    .unwrap();

    // Aplica em Projeto A
    let ws_view_a = core
        .set_integration_workspace(Some(proj_a.clone()))
        .await
        .unwrap();
    assert!(ws_view_a.is_custom);
    assert_eq!(ws_view_a.recent.len(), 1);
    let act_a = core
        .apply_mcp_config("meu-mcp", Agent::Copilot)
        .await
        .unwrap();
    assert_eq!(act_a.state, ActivationState::Active);
    assert!(proj_a.join(".mcp.json").is_file());

    // Alterna para Projeto B e aplica lá também
    let ws_view_b = core
        .set_integration_workspace(Some(proj_b.clone()))
        .await
        .unwrap();
    assert_eq!(ws_view_b.recent.len(), 2);
    let act_b = core
        .apply_mcp_config("meu-mcp", Agent::Copilot)
        .await
        .unwrap();
    assert_eq!(act_b.state, ActivationState::Active);
    assert!(proj_b.join(".mcp.json").is_file());

    // Volta para Projeto A: ledger ainda reconhece e permite remover com segurança
    core.set_integration_workspace(Some(proj_a.clone()))
        .await
        .unwrap();
    let removed_a = core
        .remove_mcp_config("meu-mcp", Agent::Copilot)
        .await
        .unwrap();
    assert_eq!(removed_a.state, ActivationState::Inactive);

    // Projeto B permanece ativo e intacto
    core.set_integration_workspace(Some(proj_b.clone()))
        .await
        .unwrap();
    let list_b = core.list_activations("meu-mcp").await.unwrap();
    let copilot_b = list_b
        .iter()
        .find(|item| item.agent == Agent::Copilot && item.kind == IntegrationKind::Mcp)
        .unwrap();
    assert_eq!(copilot_b.state, ActivationState::Active);

    // Restaura padrão
    let restored = core.set_integration_workspace(None).await.unwrap();
    assert!(!restored.is_custom);

    core.shutdown().await;
}

#[tokio::test]
async fn remove_orphan_integration_limpa_mcp_e_recusa_modificado() {
    let tmp = tempfile::tempdir().unwrap();
    let ws = tmp.path().join("ws");
    let tool_dir = tmp.path().join("mcp-tool");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&tool_dir).unwrap();

    let core = Core::open(CoreConfig {
        workspace_dir: ws.clone(),
        tools_dir: ws.join("tools"),
        data_dir: tmp.path().join("data"),
        official_tools_dir: None,
    })
    .await
    .unwrap();

    core.add_tool(AddToolInput {
        path: tool_dir,
        use_internal_manifest: false,
        card: ToolCard {
            schema_version: Some(2),
            id: "orphan-mcp".into(),
            name: "Orphan MCP".into(),
            tool_type: ToolType::Mcp,
            description: None,
            version: None,
            status: None,
            category: None,
            tags: None,
            users: None,
            link: None,
            notes: None,
            actions: Some(ToolActions {
                mcp: Some(McpAction {
                    server_name: Some("orphan-mcp".into()),
                    instructions: None,
                    config: Some(serde_json::json!({ "command": "node", "args": ["srv.js"] })),
                }),
                ..Default::default()
            }),
        },
    })
    .await
    .unwrap();

    let applied = core
        .apply_mcp_config("orphan-mcp", Agent::Cursor)
        .await
        .unwrap();
    assert_eq!(applied.state, ActivationState::Active);
    let target_path = applied.target_path.clone().unwrap();

    // Remove ferramenta do catálogo deixando integração órfã no ledger
    core.remove_tool("orphan-mcp").await.unwrap();
    let all = core.list_all_activations().await.unwrap();
    let orphan = all.iter().find(|s| s.tool_id == "orphan-mcp").unwrap();
    assert!(!orphan.in_catalog);

    // Modifica o arquivo manualmente -> remoção deve recusar com IntegrationConflict
    let modified = r#"{ "mcpServers": { "orphan-mcp": { "command": "custom" } } }"#;
    fs::write(&target_path, modified).unwrap();
    let err = core
        .remove_orphan_integration(RemoveOrphanIntegrationInput {
            tool_id: "orphan-mcp".into(),
            agent: Agent::Cursor,
            kind: IntegrationKind::Mcp,
            target_path: target_path.clone(),
        })
        .await
        .unwrap_err();
    assert!(matches!(err, CoreError::IntegrationConflict(_)));

    // Restaura conteúdo original -> limpeza órfã deve remover entrada e limpar ledger
    let original = r#"{ "mcpServers": { "orphan-mcp": { "command": "node", "args": ["srv.js"] } } }"#;
    fs::write(&target_path, original).unwrap();
    core.remove_orphan_integration(RemoveOrphanIntegrationInput {
        tool_id: "orphan-mcp".into(),
        agent: Agent::Cursor,
        kind: IntegrationKind::Mcp,
        target_path: target_path.clone(),
    })
    .await
    .unwrap();

    let after = core.list_all_activations().await.unwrap();
    assert!(after.iter().all(|s| s.tool_id != "orphan-mcp"));

    core.shutdown().await;
}

#[tokio::test]
async fn official_store_detecta_e_aplica_atualizacao_sem_criar_jys_json() {
    let tmp = tempfile::tempdir().unwrap();
    let ws = tmp.path().join("ws");
    let official_dir = tmp.path().join("official");
    fs::create_dir_all(&ws).unwrap();
    write_official_catalog(&official_dir, "1.0.0", "# Sample v1");

    let core = Core::open(CoreConfig {
        workspace_dir: ws.clone(),
        tools_dir: ws.join("tools"),
        data_dir: tmp.path().join("data"),
        official_tools_dir: Some(official_dir.clone()),
    })
    .await
    .unwrap();

    let installed = core
        .install_official_tool(InstallOfficialToolInput {
            tool_id: "sample-skill".into(),
            target_parent_dir: None,
        })
        .await
        .unwrap();
    assert_eq!(installed.version, "1.0.0");
    assert!(!installed.dir.join("jys.json").exists());

    // Sem atualização inicialmente
    let view1 = core.list_official_catalog().await.unwrap();
    assert!(!view1.items[0].update_available);
    assert_eq!(view1.items[0].installed_version.as_deref(), Some("1.0.0"));

    // Publica nova versão no catálogo oficial
    write_official_catalog(&official_dir, "1.1.0", "# Sample v1.1");
    let view2 = core.list_official_catalog().await.unwrap();
    assert!(view2.items[0].update_available);
    assert_eq!(view2.items[0].installed_version.as_deref(), Some("1.0.0"));
    assert_eq!(view2.items[0].card.version.as_deref(), Some("1.1.0"));

    // Atualiza localmente
    let updated = core.update_official_tool("sample-skill").await.unwrap();
    assert_eq!(updated.version, "1.1.0");
    assert!(!updated.dir.join("jys.json").exists());
    let skill_md = fs::read_to_string(updated.dir.join("SKILL.md")).unwrap();
    assert_eq!(skill_md, "# Sample v1.1");

    let view3 = core.list_official_catalog().await.unwrap();
    assert!(!view3.items[0].update_available);

    core.shutdown().await;
}
