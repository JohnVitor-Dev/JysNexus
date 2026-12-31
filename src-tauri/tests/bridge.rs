//! Testes da ponte Tauri sem runtime/janela: paths e contrato JSON v2.

use jysnexus_app_lib::paths::resolve_workspace;
use jysnexus_core::model::{
    ActionKind, AddToolInput, Agent, IntegrationKind, RunActionRequest, ToolCard, ToolType,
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
