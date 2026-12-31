mod integration_support;

use integration_support::*;
use jysnexus_core::integrations::{
    apply_mcp_config, install_skill, list_activations, remove_mcp_config,
};
use jysnexus_core::model::{ActivationState, Agent, IntegrationKind};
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
fn lista_quatro_combinacoes_com_snippet_e_estados_basicos() {
    let fx = Fixture::new();
    let tool = fx.write_tool("dupla", &duplex_card("dupla"), &[("SKILL.md", "# Skill\n")]);

    let statuses = list_activations(&fx.store, &fx.workspace, &tool).unwrap();
    assert_eq!(statuses.len(), 4);
    for status in &statuses {
        assert_eq!(status.state, ActivationState::Inactive);
        assert!(status.available);
        assert!(status.message.is_none());
        assert!(status.target_path.is_some());
        assert!(status.entry_key.is_some());
        match status.kind {
            IntegrationKind::Mcp => assert!(status.snippet.as_deref().unwrap().contains("dupla-srv")),
            IntegrationKind::Skill => assert!(status.snippet.is_none()),
        }
    }

    apply_mcp_config(&fx.store, &fx.workspace, &tool, Agent::Opencode).unwrap();
    install_skill(&fx.store, &fx.workspace, &tool, Agent::Copilot).unwrap();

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
