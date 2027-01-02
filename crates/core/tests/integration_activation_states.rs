mod integration_support;

use integration_support::*;
use jysnexus_core::integrations::{
    apply_mcp_config, install_skill, list_activations, list_all_activations, remove_mcp_config,
};
use jysnexus_core::model::{ActivationState, Agent, IntegrationKind, IntegrationRecord, ToolType};
use serde_json::json;

fn duplex_card(id: &str) -> serde_json::Value {
    json!({
        "schemaVersion": 2,
        "id": id,
        "name": "Ferramenta Dupla",
        "type": "mcp",
        "actions": {
            "mcp": {
                "serverName": "dupla-srv",
                "config": {
                    "type": "local",
                    "command": "python",
                    "args": ["server.py"]
                }
            },
            "skill": {
                "entry": "SKILL.md"
            }
        }
    })
}

#[test]
fn lista_dez_combinacoes_com_snippet_e_estados_basicos() {
    let fx = Fixture::new();
    let tool = fx.write_tool("dupla", &duplex_card("dupla"), &[("SKILL.md", "# Skill\n")]);

    let statuses = list_activations(&fx.store, &fx.workspace, &tool).unwrap();
    assert_eq!(statuses.len(), Agent::ALL.len() * IntegrationKind::ALL.len());
    assert_eq!(statuses.len(), 10);
    for status in &statuses {
        assert_eq!(status.state, ActivationState::Inactive);
        let expects_available = match (status.agent, status.kind) {
            (Agent::Claude | Agent::Agents, IntegrationKind::Mcp) => false,
            _ => true,
        };
        assert_eq!(status.available, expects_available);
        if expects_available {
            assert!(status.message.is_none());
            assert!(status.target_path.is_some());
            assert!(status.entry_key.is_some());
            match status.kind {
                IntegrationKind::Mcp => {
                    assert!(status.snippet.as_deref().unwrap().contains("dupla-srv"))
                }
                IntegrationKind::Skill => assert!(status.snippet.is_none()),
            }
        } else {
            assert!(status.message.is_some());
            assert!(status.snippet.is_none());
        }
    }

    // Claude e Agents não permitem MCP no workspace.
    for unsupported in [Agent::Claude, Agent::Agents] {
        let err = apply_mcp_config(&fx.store, &fx.workspace, &tool, unsupported).unwrap_err();
        assert_eq!(err.code(), "activation_not_allowed");
        let err = remove_mcp_config(&fx.store, &fx.workspace, &tool, unsupported).unwrap_err();
        assert_eq!(err.code(), "activation_not_allowed");
    }

    apply_mcp_config(&fx.store, &fx.workspace, &tool, Agent::Opencode).unwrap();
    apply_mcp_config(&fx.store, &fx.workspace, &tool, Agent::Cursor).unwrap();
    install_skill(&fx.store, &fx.workspace, &tool, Agent::Copilot).unwrap();
    install_skill(&fx.store, &fx.workspace, &tool, Agent::Claude).unwrap();
    install_skill(&fx.store, &fx.workspace, &tool, Agent::Agents).unwrap();

    assert!(fx.workspace.join(".cursor").join("mcp.json").is_file());
    assert_points_to(
        &fx.workspace.join(".claude").join("skills").join("dupla"),
        &tool.dir,
    );
    assert_points_to(
        &fx.workspace.join(".agents").join("skills").join("dupla"),
        &tool.dir,
    );

    let statuses = list_activations(&fx.store, &fx.workspace, &tool).unwrap();
    let state = |agent: Agent, kind: IntegrationKind| {
        statuses
            .iter()
            .find(|s| s.agent == agent && s.kind == kind)
            .unwrap()
            .state
    };
    assert_eq!(state(Agent::Opencode, IntegrationKind::Mcp), ActivationState::Active);
    assert_eq!(state(Agent::Opencode, IntegrationKind::Skill), ActivationState::Inactive);
    assert_eq!(state(Agent::Copilot, IntegrationKind::Mcp), ActivationState::Inactive);
    assert_eq!(state(Agent::Copilot, IntegrationKind::Skill), ActivationState::Active);
    assert_eq!(state(Agent::Cursor, IntegrationKind::Mcp), ActivationState::Active);
    assert_eq!(state(Agent::Claude, IntegrationKind::Skill), ActivationState::Active);
    assert_eq!(state(Agent::Agents, IntegrationKind::Skill), ActivationState::Active);

    // Registro órfão no ledger aparece em list_all_activations com in_catalog = false.
    fx.store
        .upsert_integration(&IntegrationRecord {
            agent: Agent::Cursor,
            kind: IntegrationKind::Skill,
            tool_id: "removida".into(),
            target_path: fx
                .workspace
                .join(".cursor")
                .join("skills")
                .join("removida")
                .to_string_lossy()
                .into_owned(),
            entry_key: ".cursor/skills/removida".into(),
            installed_fingerprint: "fp-old".into(),
            created_at: "2026-01-01T00:00:00.000Z".into(),
        })
        .unwrap();

    let all = list_all_activations(&fx.store, &fx.workspace, &[tool]).unwrap();
    assert_eq!(all.len(), 2);
    let dupla_summary = all.iter().find(|s| s.tool_id == "dupla").unwrap();
    assert!(dupla_summary.in_catalog);
    assert_eq!(dupla_summary.tool_type, ToolType::Mcp);
    assert_eq!(dupla_summary.activations.len(), 10);

    let orphan_summary = all.iter().find(|s| s.tool_id == "removida").unwrap();
    assert!(!orphan_summary.in_catalog);
    assert_eq!(orphan_summary.activations.len(), 1);
}

#[test]
fn conflito_e_jsonc_malformado_aparecem_sem_panico() {
    let fx = Fixture::new();
    let tool = fx.write_tool("estados", &duplex_card("estados"), &[("SKILL.md", "# S\n")]);

    let copilot_path = fx.workspace.join(".mcp.json");
    write_config(
        &copilot_path,
        "{\n  \"mcpServers\": {\n    \"dupla-srv\": {\n      \"command\": \"alheio\"\n    }\n  }\n}\n",
    );
    let bad = fx.workspace.join(".opencode").join("opencode.json");
    write_config(&bad, "{\"mcp\": ");

    let statuses = list_activations(&fx.store, &fx.workspace, &tool).unwrap();
    let find = |agent: Agent, kind: IntegrationKind| {
        statuses
            .iter()
            .find(|s| s.agent == agent && s.kind == kind)
            .unwrap()
    };
    assert_eq!(find(Agent::Copilot, IntegrationKind::Mcp).state, ActivationState::Conflict);
    assert_eq!(find(Agent::Opencode, IntegrationKind::Mcp).state, ActivationState::Error);
    assert_eq!(find(Agent::Opencode, IntegrationKind::Skill).state, ActivationState::Inactive);
    assert_eq!(
        remove_mcp_config(&fx.store, &fx.workspace, &tool, Agent::Copilot)
            .unwrap_err()
            .code(),
        "integration_conflict"
    );
}
