mod integration_support;

use integration_support::*;
use jysnexus_core::integrations::{list_activations, set_activation};
use jysnexus_core::model::{ActivationState, Agent, IntegrationKind};
use serde_json::json;

fn duplex_manifest(id: &str) -> serde_json::Value {
    let mut manifest = base_manifest(id);
    manifest["commands"] =
        commands_for_os(os_key(), json!({ "mcp": ["bin/app", "--mcp"], "cwd": "." }));
    manifest["interfaces"] = json!({
        "mcp": { "transport": "stdio" },
        "skill": { "entry": "SKILL.md" }
    });
    manifest
}

#[test]
fn lista_quatro_combinacoes_na_ordem_canonica_com_estados_basicos() {
    let fx = Fixture::new();
    let tool = fx.write_tool(
        "dupla",
        &duplex_manifest("dupla"),
        &[("SKILL.md", "# Skill\n")],
    );
    write_program(&tool, "bin/app");

    let statuses = list_activations(&fx.store, &fx.workspace, &tool).unwrap();
    assert_eq!(statuses.len(), 4);
    let order: Vec<(Agent, IntegrationKind)> = statuses
        .iter()
        .map(|status| (status.agent, status.kind))
        .collect();
    assert_eq!(
        order,
        vec![
            (Agent::Opencode, IntegrationKind::Mcp),
            (Agent::Opencode, IntegrationKind::Skill),
            (Agent::Copilot, IntegrationKind::Mcp),
            (Agent::Copilot, IntegrationKind::Skill),
        ]
    );
    for status in &statuses {
        assert_eq!(status.state, ActivationState::Inactive);
        assert!(status.interface_available);
        assert!(status.message.is_none());
        assert!(status.target_path.is_some());
        assert!(status.entry_key.is_some());
        match status.kind {
            IntegrationKind::Mcp => assert!(status.command.is_some()),
            IntegrationKind::Skill => assert!(status.command.is_none()),
        }
    }

    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Copilot,
        IntegrationKind::Skill,
        true,
    )
    .unwrap();

    let statuses = list_activations(&fx.store, &fx.workspace, &tool).unwrap();
    let state = |agent: Agent, kind: IntegrationKind| {
        statuses
            .iter()
            .find(|status| status.agent == agent && status.kind == kind)
            .unwrap()
            .state
    };
    assert_eq!(
        state(Agent::Opencode, IntegrationKind::Mcp),
        ActivationState::Active
    );
    assert_eq!(
        state(Agent::Opencode, IntegrationKind::Skill),
        ActivationState::Inactive
    );
    assert_eq!(
        state(Agent::Copilot, IntegrationKind::Mcp),
        ActivationState::Inactive
    );
    assert_eq!(
        state(Agent::Copilot, IntegrationKind::Skill),
        ActivationState::Active
    );
}

#[test]
fn skill_com_entrada_ausente_gera_error_e_recusa_ativacao() {
    let fx = Fixture::new();
    let tool = fx.write_tool(
        "skill-sem-arquivo",
        &skill_manifest("skill-sem-arquivo"),
        &[],
    );

    let statuses = list_activations(&fx.store, &fx.workspace, &tool).unwrap();
    assert_eq!(statuses.len(), 4);
    for status in &statuses {
        if status.kind == IntegrationKind::Skill {
            assert_eq!(status.state, ActivationState::Error);
            assert!(!status.interface_available);
            assert!(status
                .message
                .as_deref()
                .unwrap_or_default()
                .contains("SKILL.md"));
        } else {
            assert_eq!(status.state, ActivationState::Inactive);
            assert!(!status.interface_available);
        }
    }

    let err = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        true,
    )
    .unwrap_err();
    assert_eq!(err.code(), "activation_not_allowed");
    assert!(!fx.workspace.join(".opencode").exists());
    assert!(!fx.workspace.join(".github").exists());
    assert!(fx.store.list_integrations().unwrap().is_empty());
}

#[test]
fn ferramenta_humana_fica_indisponivel_em_todos_os_pares() {
    let fx = Fixture::new();
    let mut manifest = duplex_manifest("humana-dupla");
    manifest["users"] = json!(["human"]);
    let tool = fx.write_tool("humana-dupla", &manifest, &[("SKILL.md", "# S\n")]);
    write_program(&tool, "bin/app");

    let statuses = list_activations(&fx.store, &fx.workspace, &tool).unwrap();
    assert_eq!(statuses.len(), 4);
    for status in statuses {
        assert_eq!(status.state, ActivationState::Inactive);
        assert!(!status.interface_available);
        assert!(status.message.is_some());
        assert_eq!(status.command, None);
    }
    for agent in Agent::ALL {
        for kind in IntegrationKind::ALL {
            let err =
                set_activation(&fx.store, &fx.workspace, &tool, agent, kind, true).unwrap_err();
            assert_eq!(err.code(), "activation_not_allowed");
        }
    }
    assert!(fx.store.list_integrations().unwrap().is_empty());
}

#[test]
fn estados_modified_e_conflict_aparecem_em_list_activations() {
    let fx = Fixture::new();
    let tool = fx.write_tool(
        "estados",
        &duplex_manifest("estados"),
        &[("SKILL.md", "# S\n")],
    );
    write_program(&tool, "bin/app");

    // Conflito MCP: entrada alheia pré-existente para Copilot.
    let copilot_path = fx.workspace.join(".mcp.json");
    write_config(
        &copilot_path,
        "{\n  \"mcpServers\": {\n    \"jysnexus-estados\": {\n      \"type\": \"local\",\n      \"command\": \"alheio\"\n    }\n  }\n}\n",
    );

    // Skill OpenCode ativa e depois modificada (pasta real no lugar do link).
    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        true,
    )
    .unwrap();
    let link = fx.workspace.join(".opencode").join("skills").join(&tool.id);
    remove_link(&link);
    std::fs::create_dir_all(&link).unwrap();
    std::fs::write(link.join("sentinel.txt"), "x").unwrap();

    let statuses = list_activations(&fx.store, &fx.workspace, &tool).unwrap();
    let find = |agent: Agent, kind: IntegrationKind| {
        statuses
            .iter()
            .find(|status| status.agent == agent && status.kind == kind)
            .unwrap()
    };
    let conflict = find(Agent::Copilot, IntegrationKind::Mcp);
    assert_eq!(conflict.state, ActivationState::Conflict);
    assert!(conflict.interface_available);
    assert!(conflict.message.is_some());

    let modified = find(Agent::Opencode, IntegrationKind::Skill);
    assert_eq!(modified.state, ActivationState::Modified);
    assert!(modified.interface_available);
    assert!(modified.message.is_some());
}

#[test]
fn config_malformado_retorna_error_sem_panico_para_todas_as_combinacoes() {
    let fx = Fixture::new();
    let tool = fx.write_tool(
        "malformado-lista",
        &duplex_manifest("malformado-lista"),
        &[("SKILL.md", "# S\n")],
    );
    write_program(&tool, "bin/app");
    let bad = fx.workspace.join(".opencode").join("opencode.json");
    write_config(&bad, "{\"mcp\": ");
    let before = std::fs::read(&bad).unwrap();

    let statuses = list_activations(&fx.store, &fx.workspace, &tool).unwrap();
    assert_eq!(statuses.len(), 4);
    let opencode_mcp = statuses
        .iter()
        .find(|s| s.agent == Agent::Opencode && s.kind == IntegrationKind::Mcp)
        .unwrap();
    assert_eq!(opencode_mcp.state, ActivationState::Error);
    assert!(opencode_mcp.interface_available);
    assert!(opencode_mcp.message.is_some());

    // Skill OpenCode não lê o config MCP e permanece inativa e disponível.
    let opencode_skill = statuses
        .iter()
        .find(|s| s.agent == Agent::Opencode && s.kind == IntegrationKind::Skill)
        .unwrap();
    assert_eq!(opencode_skill.state, ActivationState::Inactive);
    assert!(opencode_skill.interface_available);

    // Copilot MCP não é afetado pelo JSONC malformado do OpenCode.
    let copilot_mcp = statuses
        .iter()
        .find(|s| s.agent == Agent::Copilot && s.kind == IntegrationKind::Mcp)
        .unwrap();
    assert_eq!(copilot_mcp.state, ActivationState::Inactive);
    assert!(copilot_mcp.interface_available);

    assert_eq!(std::fs::read(&bad).unwrap(), before);
    assert_no_temp_leftovers(&fx.workspace.join(".opencode"));
}
