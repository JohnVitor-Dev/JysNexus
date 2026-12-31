mod integration_support;

use integration_support::*;
use jysnexus_core::integrations::{apply_mcp_config, list_activations, remove_mcp_config};
use jysnexus_core::model::{ActivationState, Agent, IntegrationKind, Tool};
use serde_json::json;
use std::fs;

fn mcp_status(fx: &Fixture, tool: &Tool, agent: Agent) -> jysnexus_core::model::ActivationStatus {
    list_activations(&fx.store, &fx.workspace, tool)
        .unwrap()
        .into_iter()
        .find(|s| s.agent == agent && s.kind == IntegrationKind::Mcp)
        .unwrap()
}

#[test]
fn opencode_aplica_config_da_ficha_e_usa_server_name_ou_id() {
    let fx = Fixture::new();
    let cfg = json!({ "command": "python", "args": ["server.py"] });
    let tool = fx.write_tool("meu-mcp", &mcp_card("meu-mcp", None, cfg.clone()), &[]);

    let status = apply_mcp_config(&fx.store, &fx.workspace, &tool, Agent::Opencode).unwrap();
    assert_eq!(status.state, ActivationState::Active);
    assert!(status.available);
    assert_eq!(status.entry_key.as_deref(), Some("mcp.servers.meu-mcp"));
    assert!(status.snippet.as_deref().unwrap().contains("meu-mcp"));

    let config_path = fx.workspace.join(".opencode").join("opencode.json");
    let value = read_json(&config_path);
    assert_eq!(value["mcp"]["servers"]["meu-mcp"], cfg);

    let record = fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool.id)
        .unwrap()
        .unwrap();
    assert_eq!(record.entry_key, "mcp.servers.meu-mcp");
    assert_eq!(record.installed_fingerprint, fingerprint_json(&cfg));
    assert_no_temp_leftovers(&fx.workspace.join(".opencode"));
}

#[test]
fn opencode_preserva_jsonc_com_comentarios_crlf_e_remove_apenas_nosso() {
    let fx = Fixture::new();
    let cfg = json!({ "type": "local", "command": ["python", "srv.py"] });
    let tool = fx.write_tool(
        "jsonc-teste",
        &mcp_card("jsonc-teste", Some("srv-custom"), cfg.clone()),
        &[],
    );

    let config_path = fx.workspace.join(".opencode").join("opencode.jsonc");
    let initial = "{\r\n  // comentário do usuário\r\n  \"$schema\": \"https://opencode.ai/config.json\",\r\n  \"mcp\": {\r\n    // servidores existentes\r\n    \"servers\": {\r\n      \"outro\": {\r\n        \"type\": \"local\",\r\n        \"command\": [\"echo\", \"oi\"],\r\n      },\r\n    },\r\n  },\r\n  \"tema\": \"escuro\", // inline\r\n}\r\n";
    write_config(&config_path, initial);

    let status = apply_mcp_config(&fx.store, &fx.workspace, &tool, Agent::Opencode).unwrap();
    assert_eq!(status.state, ActivationState::Active);
    assert_eq!(status.entry_key.as_deref(), Some("mcp.servers.srv-custom"));

    let after = read_text(&config_path);
    assert!(after.contains("// comentário do usuário"));
    assert!(after.contains("// servidores existentes"));
    assert!(after.contains("// inline"));
    assert!(!after.replace("\r\n", "").contains('\n'));
    let value = read_jsonc(&config_path);
    assert_eq!(value["mcp"]["servers"]["srv-custom"], cfg);
    assert_eq!(value["mcp"]["servers"]["outro"]["command"][1], "oi");

    let status = remove_mcp_config(&fx.store, &fx.workspace, &tool, Agent::Opencode).unwrap();
    assert_eq!(status.state, ActivationState::Inactive);
    let after_remove = read_text(&config_path);
    assert!(after_remove.contains("// comentário do usuário"));
    assert!(after_remove.contains("\"outro\""));
    let value = read_jsonc(&config_path);
    assert!(value["mcp"]["servers"].get("srv-custom").is_none());
}

#[test]
fn copilot_usa_mcp_json_e_nao_sobrescreve_entrada_alheia() {
    let fx = Fixture::new();
    let cfg = json!({ "command": "python", "args": ["server.py"] });
    let tool = fx.write_tool(
        "copilot-mcp",
        &mcp_card("copilot-mcp", Some("exemplo-mcp"), cfg.clone()),
        &[],
    );
    let config_path = fx.workspace.join(".mcp.json");
    write_config(
        &config_path,
        "{\n  \"mcpServers\": {\n    \"existente\": { \"command\": \"x\" }\n  }\n}\n",
    );

    let status = apply_mcp_config(&fx.store, &fx.workspace, &tool, Agent::Copilot).unwrap();
    assert_eq!(status.state, ActivationState::Active);
    assert_eq!(status.entry_key.as_deref(), Some("mcpServers.exemplo-mcp"));
    let value = read_json(&config_path);
    assert_eq!(value["mcpServers"]["existente"]["command"], "x");
    assert_eq!(value["mcpServers"]["exemplo-mcp"], cfg);

    // Modifica a entrada -> remover deve dar conflito e preservar o arquivo.
    let mut modified = value.clone();
    modified["mcpServers"]["exemplo-mcp"]["command"] = json!("alterado");
    write_config(&config_path, &serde_json::to_string_pretty(&modified).unwrap());
    let before = fs::read(&config_path).unwrap();
    assert_eq!(
        mcp_status(&fx, &tool, Agent::Copilot).state,
        ActivationState::Modified
    );
    let err = remove_mcp_config(&fx.store, &fx.workspace, &tool, Agent::Copilot).unwrap_err();
    assert_eq!(err.code(), "integration_conflict");
    assert_eq!(fs::read(&config_path).unwrap(), before);
}
