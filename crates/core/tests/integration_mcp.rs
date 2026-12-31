mod integration_support;

use integration_support::*;
use jysnexus_core::execution::resolve_tool_command;
use jysnexus_core::integrations::{list_activations, set_activation};
use jysnexus_core::model::{
    ActivationState, Agent, IntegrationKind, ResolvedCommand, Tool, UserType,
};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

fn opencode_entry(command: &ResolvedCommand) -> Value {
    json!({
        "type": "local",
        "command": command.argv(),
        "cwd": command.cwd.clone(),
    })
}

fn copilot_entry(command: &ResolvedCommand) -> Value {
    json!({
        "type": "local",
        "command": command.program.clone(),
        "args": command.args.clone(),
        "cwd": command.cwd.clone(),
        "tools": ["*"],
    })
}

fn mcp_status(fx: &Fixture, tool: &Tool, agent: Agent) -> jysnexus_core::model::ActivationStatus {
    list_activations(&fx.store, &fx.workspace, tool)
        .unwrap()
        .into_iter()
        .find(|status| status.agent == agent && status.kind == IntegrationKind::Mcp)
        .unwrap()
}

#[test]
fn opencode_cria_config_e_grava_comando_absoluto() {
    let fx = Fixture::new();
    let tool = fx.write_tool(
        "ferramenta-mcp",
        &mcp_manifest("ferramenta-mcp", &["bin/app", "--mcp", "fixo"]),
        &[],
    );
    write_program(&tool, "bin/app");
    let expected = resolve_tool_command(&tool, true).unwrap();
    assert!(Path::new(&expected.program).is_absolute());
    assert!(Path::new(&expected.cwd).is_absolute());
    assert!(expected
        .program
        .ends_with(if cfg!(windows) { "app.exe" } else { "app" }));

    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Active);
    assert!(status.interface_available);
    assert_eq!(
        status.entry_key.as_deref(),
        Some("mcp.servers.jysnexus-ferramenta-mcp")
    );
    assert_eq!(status.command.as_ref(), Some(&expected));

    let config_path = fx.workspace.join(".opencode").join("opencode.json");
    assert_eq!(
        status.target_path.as_deref(),
        Some(config_path.to_string_lossy().as_ref())
    );
    assert!(config_path.is_file());
    assert!(!fx.workspace.join(".mcp.json").exists());
    assert!(!fx.workspace.join("opencode.json").exists());

    let config = read_json(&config_path);
    let entry = &config["mcp"]["servers"]["jysnexus-ferramenta-mcp"];
    assert_eq!(entry, &opencode_entry(&expected));
    assert_eq!(entry["command"][0], Value::String(expected.program.clone()));
    assert_eq!(entry["cwd"], Value::String(expected.cwd.clone()));

    let record = fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool.id)
        .unwrap()
        .unwrap();
    assert_eq!(record.target_path, config_path.to_string_lossy());
    assert_eq!(record.entry_key, "mcp.servers.jysnexus-ferramenta-mcp");
    assert_eq!(record.installed_fingerprint, fingerprint_json(entry));
    assert_eq!(record.installed_fingerprint.len(), 64);
    assert!(!record.created_at.is_empty());
    assert_no_temp_leftovers(&fx.workspace.join(".opencode"));
    assert_no_temp_leftovers(&fx.workspace);
}

#[test]
fn opencode_preserva_jsonc_com_comentarios_crlf_e_outras_chaves() {
    let fx = Fixture::new();
    let tool = fx.write_tool(
        "jsonc-teste",
        &mcp_manifest("jsonc-teste", &["bin/app", "--mcp"]),
        &[],
    );
    write_program(&tool, "bin/app");

    let config_path = fx.workspace.join(".opencode").join("opencode.jsonc");
    let initial = "{\r\n  // comentário do usuário\r\n  \"$schema\": \"https://opencode.ai/config.json\",\r\n  \"mcp\": {\r\n    // servidores existentes\r\n    \"servers\": {\r\n      \"outro\": {\r\n        \"type\": \"local\",\r\n        \"command\": [\"echo\", \"oi\"],\r\n      },\r\n    },\r\n  },\r\n  \"tema\": \"escuro\", // inline\r\n}\r\n";
    write_config(&config_path, initial);

    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Active);
    assert!(status.target_path.unwrap().ends_with("opencode.jsonc"));
    assert!(!fx
        .workspace
        .join(".opencode")
        .join("opencode.json")
        .exists());

    let after_enable = read_text(&config_path);
    for needle in [
        "// comentário do usuário",
        "// servidores existentes",
        "// inline",
        "\"$schema\": \"https://opencode.ai/config.json\"",
        "\"tema\": \"escuro\"",
        "\"outro\"",
    ] {
        assert!(
            after_enable.contains(needle),
            "trecho {needle:?} sumiu:\n{after_enable}"
        );
    }
    assert!(
        !after_enable.replace("\r\n", "").contains('\n'),
        "quebras de linha CRLF foram misturadas:\n{after_enable}"
    );
    let value = read_jsonc(&config_path);
    assert_eq!(value["tema"], "escuro");
    assert_eq!(value["mcp"]["servers"]["outro"]["command"][1], "oi");
    let expected = resolve_tool_command(&tool, true).unwrap();
    assert_eq!(
        value["mcp"]["servers"]["jysnexus-jsonc-teste"],
        opencode_entry(&expected)
    );

    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        false,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Inactive);
    let after_disable = read_text(&config_path);
    assert!(after_disable.contains("// comentário do usuário"));
    assert!(after_disable.contains("// inline"));
    assert!(after_disable.contains("\"outro\""));
    assert!(!after_disable.replace("\r\n", "").contains('\n'));
    let value = read_jsonc(&config_path);
    assert!(value["mcp"]["servers"]
        .get("jysnexus-jsonc-teste")
        .is_none());
    assert_eq!(value["mcp"]["servers"]["outro"]["command"][1], "oi");
    assert!(fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool.id)
        .unwrap()
        .is_none());
    assert_no_temp_leftovers(&fx.workspace.join(".opencode"));
}

#[test]
fn opencode_escolhe_config_pela_ordem_de_prioridade() {
    // Todos os candidatos existem: vence `.opencode/opencode.jsonc`.
    {
        let fx = Fixture::new();
        let tool = fx.write_tool("prioridade", &mcp_manifest("prioridade", &["bin/app"]), &[]);
        write_program(&tool, "bin/app");
        let candidates = [
            (
                ".opencode/opencode.jsonc",
                "{\n  \"origem\": \"opencode-jsonc\"\n}\n",
            ),
            (
                ".opencode/opencode.json",
                "{\"origem\":\"opencode-json\"}\n",
            ),
            ("opencode.jsonc", "{\"origem\":\"raiz-jsonc\"}\n"),
            ("opencode.json", "{\"origem\":\"raiz-json\"}\n"),
        ];
        for (rel, content) in candidates {
            write_config(&fx.workspace.join(rel), content);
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
        let value = read_jsonc(&fx.workspace.join(".opencode").join("opencode.jsonc"));
        assert_eq!(value["origem"], "opencode-jsonc");
        assert!(value["mcp"]["servers"].get("jysnexus-prioridade").is_some());
        for (rel, content) in &candidates[1..] {
            assert_eq!(&read_text(&fx.workspace.join(rel)), content);
        }
    }

    // Sem `.opencode/opencode.jsonc`, vence `.opencode/opencode.json`.
    {
        let fx = Fixture::new();
        let tool = fx.write_tool("prioridade", &mcp_manifest("prioridade", &["bin/app"]), &[]);
        write_program(&tool, "bin/app");
        let candidates = [
            (
                ".opencode/opencode.json",
                "{\n  \"origem\": \"opencode-json\"\n}\n",
            ),
            ("opencode.jsonc", "{\"origem\":\"raiz-jsonc\"}\n"),
            ("opencode.json", "{\"origem\":\"raiz-json\"}\n"),
        ];
        for (rel, content) in candidates {
            write_config(&fx.workspace.join(rel), content);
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
        let value = read_jsonc(&fx.workspace.join(".opencode").join("opencode.json"));
        assert_eq!(value["origem"], "opencode-json");
        assert!(value["mcp"]["servers"].get("jysnexus-prioridade").is_some());
        for (rel, content) in &candidates[1..] {
            assert_eq!(&read_text(&fx.workspace.join(rel)), content);
        }
    }

    // Sem config em `.opencode`, vence `opencode.jsonc` na raiz.
    {
        let fx = Fixture::new();
        let tool = fx.write_tool("prioridade", &mcp_manifest("prioridade", &["bin/app"]), &[]);
        write_program(&tool, "bin/app");
        write_config(
            &fx.workspace.join("opencode.jsonc"),
            "{\n  \"origem\": \"raiz-jsonc\"\n}\n",
        );
        write_config(
            &fx.workspace.join("opencode.json"),
            "{\"origem\":\"raiz-json\"}\n",
        );
        set_activation(
            &fx.store,
            &fx.workspace,
            &tool,
            Agent::Opencode,
            IntegrationKind::Mcp,
            true,
        )
        .unwrap();
        let value = read_jsonc(&fx.workspace.join("opencode.jsonc"));
        assert_eq!(value["origem"], "raiz-jsonc");
        assert!(value["mcp"]["servers"].get("jysnexus-prioridade").is_some());
        assert_eq!(
            read_text(&fx.workspace.join("opencode.json")),
            "{\"origem\":\"raiz-json\"}\n"
        );
    }

    // Só `opencode.json` na raiz existe: usa esse arquivo.
    {
        let fx = Fixture::new();
        let tool = fx.write_tool("prioridade", &mcp_manifest("prioridade", &["bin/app"]), &[]);
        write_program(&tool, "bin/app");
        write_config(
            &fx.workspace.join("opencode.json"),
            "{\"origem\":\"raiz-json\"}\n",
        );
        set_activation(
            &fx.store,
            &fx.workspace,
            &tool,
            Agent::Opencode,
            IntegrationKind::Mcp,
            true,
        )
        .unwrap();
        let value = read_jsonc(&fx.workspace.join("opencode.json"));
        assert_eq!(value["origem"], "raiz-json");
        assert!(value["mcp"]["servers"].get("jysnexus-prioridade").is_some());
        assert!(!fx.workspace.join(".opencode").exists());
        assert_no_temp_leftovers(&fx.workspace);
    }
}

#[test]
fn copilot_usa_mcp_json_com_formato_portatil_e_preserva_existentes() {
    let fx = Fixture::new();
    let tool = fx.write_tool(
        "copilot-mcp",
        &mcp_manifest("copilot-mcp", &["bin/app", "--stdio"]),
        &[],
    );
    write_program(&tool, "bin/app");
    let expected = resolve_tool_command(&tool, true).unwrap();

    let config_path = fx.workspace.join(".mcp.json");
    write_config(
        &config_path,
        "{\n  // configuração existente do copilot\n  \"mcpServers\": {\n    \"existente\": { \"command\": \"x\" }\n  },\n  \"outra\": true\n}\n",
    );

    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Copilot,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Active);
    assert!(status.interface_available);
    assert_eq!(
        status.entry_key.as_deref(),
        Some("mcpServers.jysnexus-copilot-mcp")
    );
    assert_eq!(
        status.target_path.as_deref(),
        Some(config_path.to_string_lossy().as_ref())
    );
    assert!(!fx.workspace.join(".opencode").exists());

    let text = read_text(&config_path);
    assert!(text.contains("// configuração existente do copilot"));
    let value = read_jsonc(&config_path);
    assert_eq!(value["outra"], true);
    assert_eq!(value["mcpServers"]["existente"]["command"], "x");
    let entry = &value["mcpServers"]["jysnexus-copilot-mcp"];
    assert_eq!(entry, &copilot_entry(&expected));
    assert_eq!(entry["command"], Value::String(expected.program.clone()));
    assert_eq!(entry["tools"], json!(["*"]));
    assert!(!entry.get("args").unwrap().as_array().unwrap().is_empty());

    let record = fx
        .store
        .get_integration(Agent::Copilot, IntegrationKind::Mcp, &tool.id)
        .unwrap()
        .unwrap();
    assert_eq!(record.target_path, config_path.to_string_lossy());
    assert_eq!(record.entry_key, "mcpServers.jysnexus-copilot-mcp");
    assert_eq!(record.installed_fingerprint, fingerprint_json(entry));

    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Copilot,
        IntegrationKind::Mcp,
        false,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Inactive);
    let text = read_text(&config_path);
    assert!(text.contains("// configuração existente do copilot"));
    let value = read_jsonc(&config_path);
    assert_eq!(value["outra"], true);
    assert_eq!(value["mcpServers"]["existente"]["command"], "x");
    assert!(value["mcpServers"].get("jysnexus-copilot-mcp").is_none());
    assert_no_temp_leftovers(&fx.workspace);
}

#[test]
fn mcp_prioriza_comando_mcp_e_usa_run_como_fallback() {
    let fx = Fixture::new();
    let mut manifest = base_manifest("prioridade-mcp");
    manifest["commands"] = commands_for_os(
        os_key(),
        json!({
            "mcp": ["bin/mcp-app", "--mcp"],
            "run": ["bin/run-app", "--run"],
            "cwd": "."
        }),
    );
    manifest["interfaces"] = json!({ "mcp": { "transport": "stdio" } });
    let tool = fx.write_tool("prioridade-mcp", &manifest, &[]);
    write_program(&tool, "bin/mcp-app");
    write_program(&tool, "bin/run-app");
    let mcp_cmd = resolve_tool_command(&tool, true).unwrap();
    assert!(mcp_cmd.program.ends_with(if cfg!(windows) {
        "mcp-app.exe"
    } else {
        "mcp-app"
    }));
    assert!(mcp_cmd.args.contains(&"--mcp".to_string()));

    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    let value = read_jsonc(&fx.workspace.join(".opencode").join("opencode.json"));
    assert_eq!(
        value["mcp"]["servers"]["jysnexus-prioridade-mcp"],
        opencode_entry(&mcp_cmd)
    );

    // Sem `mcp`, usa `run` como fallback.
    let mut fallback = base_manifest("fallback-mcp");
    fallback["commands"] = commands_for_os(
        os_key(),
        json!({ "run": ["bin/run-only", "--run"], "cwd": "." }),
    );
    fallback["interfaces"] = json!({ "mcp": { "transport": "stdio" } });
    let tool_fallback = fx.write_tool("fallback-mcp", &fallback, &[]);
    write_program(&tool_fallback, "bin/run-only");
    let run_cmd = resolve_tool_command(&tool_fallback, true).unwrap();
    assert!(run_cmd.program.ends_with(if cfg!(windows) {
        "run-only.exe"
    } else {
        "run-only"
    }));
    set_activation(
        &fx.store,
        &fx.workspace,
        &tool_fallback,
        Agent::Copilot,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    let value = read_jsonc(&fx.workspace.join(".mcp.json"));
    assert_eq!(
        value["mcpServers"]["jysnexus-fallback-mcp"],
        copilot_entry(&run_cmd)
    );
}

#[test]
fn conflito_com_entrada_alheia_ou_modificada_nao_altera_o_arquivo() {
    let fx = Fixture::new();
    let tool = fx.write_tool(
        "conflito",
        &mcp_manifest("conflito", &["bin/app", "--mcp"]),
        &[],
    );
    write_program(&tool, "bin/app");
    let config_path = fx.workspace.join(".opencode").join("opencode.json");
    let initial = "{\n  \"mcp\": {\n    \"servers\": {\n      \"jysnexus-conflito\": {\n        \"type\": \"local\",\n        \"command\": [\"outro\"],\n        \"cwd\": \".\"\n      }\n    }\n  }\n}\n";
    write_config(&config_path, initial);
    let before = fs::read(&config_path).unwrap();

    let err = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap_err();
    assert_eq!(err.code(), "integration_conflict");
    assert_eq!(fs::read(&config_path).unwrap(), before);
    assert!(fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool.id)
        .unwrap()
        .is_none());
    let status = mcp_status(&fx, &tool, Agent::Opencode);
    assert_eq!(status.state, ActivationState::Conflict);
    assert!(status.interface_available);

    let err = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        false,
    )
    .unwrap_err();
    assert_eq!(err.code(), "integration_conflict");
    assert_eq!(fs::read(&config_path).unwrap(), before);

    // Agora instala em um workspace limpo, modifica a entrada e tenta reativar/desativar.
    let fx2 = Fixture::new();
    let tool2 = fx2.write_tool(
        "conflito",
        &mcp_manifest("conflito", &["bin/app", "--mcp"]),
        &[],
    );
    write_program(&tool2, "bin/app");
    set_activation(
        &fx2.store,
        &fx2.workspace,
        &tool2,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    let record_before = fx2
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool2.id)
        .unwrap()
        .unwrap();
    let config2 = fx2.workspace.join(".opencode").join("opencode.json");
    let mut value = read_json(&config2);
    value["mcp"]["servers"]["jysnexus-conflito"]["cwd"] = json!("alterado");
    write_config(&config2, &serde_json::to_string_pretty(&value).unwrap());
    let modified = fs::read(&config2).unwrap();

    assert_eq!(
        mcp_status(&fx2, &tool2, Agent::Opencode).state,
        ActivationState::Modified
    );

    let err = set_activation(
        &fx2.store,
        &fx2.workspace,
        &tool2,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap_err();
    assert_eq!(err.code(), "integration_conflict");
    assert_eq!(fs::read(&config2).unwrap(), modified);
    assert_eq!(
        fx2.store
            .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool2.id)
            .unwrap()
            .unwrap(),
        record_before
    );

    let err = set_activation(
        &fx2.store,
        &fx2.workspace,
        &tool2,
        Agent::Opencode,
        IntegrationKind::Mcp,
        false,
    )
    .unwrap_err();
    assert_eq!(err.code(), "integration_conflict");
    assert_eq!(fs::read(&config2).unwrap(), modified);
    assert_eq!(
        fx2.store
            .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool2.id)
            .unwrap()
            .unwrap(),
        record_before
    );
    assert_no_temp_leftovers(&fx2.workspace.join(".opencode"));
}

#[test]
fn atualiza_entrada_propria_desatualizada_apos_mudanca_de_manifesto() {
    let fx = Fixture::new();
    let mut manifest = mcp_manifest("atualizavel", &["bin/app", "--v1"]);
    let tool = fx.write_tool("atualizavel", &manifest, &[]);
    write_program(&tool, "bin/app");
    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Active);
    let record_before = fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool.id)
        .unwrap()
        .unwrap();

    // Manifesto muda: a entrada instalada continua sendo nossa, mas está desatualizada.
    manifest["commands"] =
        commands_for_os(os_key(), json!({ "mcp": ["bin/app", "--v2"], "cwd": "." }));
    manifest["version"] = json!("0.2.0");
    write_config(
        &fx.tool_dir("atualizavel").join("jys.json"),
        &serde_json::to_string_pretty(&manifest).unwrap(),
    );
    let tool_v2 = fx.rescan("atualizavel");
    let status = mcp_status(&fx, &tool_v2, Agent::Opencode);
    assert_eq!(status.state, ActivationState::Modified);
    assert!(status
        .message
        .as_deref()
        .unwrap_or_default()
        .contains("desatualizada"));

    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool_v2,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Active);
    let expected = resolve_tool_command(&tool_v2, true).unwrap();
    assert!(expected.args.contains(&"--v2".to_string()));
    let config = read_jsonc(&fx.workspace.join(".opencode").join("opencode.json"));
    let entry = &config["mcp"]["servers"]["jysnexus-atualizavel"];
    assert_eq!(entry, &opencode_entry(&expected));

    let record_after = fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool_v2.id)
        .unwrap()
        .unwrap();
    assert_eq!(record_after.created_at, record_before.created_at);
    assert_ne!(
        record_after.installed_fingerprint,
        record_before.installed_fingerprint
    );
    assert_eq!(record_after.installed_fingerprint, fingerprint_json(entry));
}

#[test]
fn idempotencia_e_adocao_de_entrada_identica_existente() {
    let fx = Fixture::new();
    let tool = fx.write_tool(
        "idempotente",
        &mcp_manifest("idempotente", &["bin/app"]),
        &[],
    );
    write_program(&tool, "bin/app");
    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    let config_path = fx.workspace.join(".opencode").join("opencode.json");
    let bytes_before = fs::read(&config_path).unwrap();
    let record_before = fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool.id)
        .unwrap()
        .unwrap();

    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Active);
    assert_eq!(fs::read(&config_path).unwrap(), bytes_before);
    assert_eq!(
        fx.store
            .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool.id)
            .unwrap()
            .unwrap(),
        record_before
    );

    // Entrada idêntica já presente, sem ledger: ativação adota sem reescrever o arquivo.
    let fx2 = Fixture::new();
    let tool2 = fx2.write_tool("adotada", &mcp_manifest("adotada", &["bin/app"]), &[]);
    write_program(&tool2, "bin/app");
    let cmd = resolve_tool_command(&tool2, true).unwrap();
    let config2 = fx2.workspace.join(".opencode").join("opencode.json");
    let adopted = json!({
        "tema": "escuro",
        "mcp": { "servers": { "jysnexus-adotada": opencode_entry(&cmd) } }
    });
    write_config(&config2, &serde_json::to_string_pretty(&adopted).unwrap());
    let before = fs::read(&config2).unwrap();
    assert!(fx2
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool2.id)
        .unwrap()
        .is_none());
    assert_eq!(
        mcp_status(&fx2, &tool2, Agent::Opencode).state,
        ActivationState::Active
    );

    let status = set_activation(
        &fx2.store,
        &fx2.workspace,
        &tool2,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Active);
    assert_eq!(fs::read(&config2).unwrap(), before);
    let record = fx2
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool2.id)
        .unwrap()
        .unwrap();
    assert_eq!(record.entry_key, "mcp.servers.jysnexus-adotada");
    assert_eq!(
        record.installed_fingerprint,
        fingerprint_json(&opencode_entry(&cmd))
    );

    // Como agora está no ledger, desativar remove apenas a nossa entrada.
    set_activation(
        &fx2.store,
        &fx2.workspace,
        &tool2,
        Agent::Opencode,
        IntegrationKind::Mcp,
        false,
    )
    .unwrap();
    let value = read_jsonc(&config2);
    assert_eq!(value["tema"], "escuro");
    assert!(value["mcp"]["servers"].get("jysnexus-adotada").is_none());
}

#[test]
fn desativacao_segura_e_limpeza_quando_entrada_ou_arquivo_some() {
    let fx = Fixture::new();
    let tool = fx.write_tool("desativar", &mcp_manifest("desativar", &["bin/app"]), &[]);
    write_program(&tool, "bin/app");
    let config_path = fx.workspace.join(".opencode").join("opencode.json");
    write_config(&config_path, "{\n  \"tema\": \"escuro\"\n}\n");
    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();

    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        false,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Inactive);
    let value = read_jsonc(&config_path);
    assert_eq!(value["tema"], "escuro");
    assert!(value["mcp"]
        .get("servers")
        .map_or(true, |s| s.get("jysnexus-desativar").is_none()));
    assert!(fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool.id)
        .unwrap()
        .is_none());

    // Desativar de novo é idempotente.
    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        false,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Inactive);

    // Entrada removida manualmente: desativar apenas limpa o ledger.
    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    write_config(&config_path, "{\n  \"tema\": \"escuro\"\n}\n");
    let status = mcp_status(&fx, &tool, Agent::Opencode);
    assert_eq!(status.state, ActivationState::Inactive);
    assert!(status
        .message
        .as_deref()
        .unwrap_or_default()
        .contains("ledger"));
    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        false,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Inactive);
    assert!(fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool.id)
        .unwrap()
        .is_none());

    // Arquivo inteiro removido: desativar limpa o ledger e não recria o arquivo.
    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    fs::remove_file(&config_path).unwrap();
    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        false,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Inactive);
    assert!(!config_path.exists());
    assert!(fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool.id)
        .unwrap()
        .is_none());
}

#[test]
fn arquivo_malformado_nunca_e_sobrescrito() {
    let fx = Fixture::new();
    let tool = fx.write_tool("malformado", &mcp_manifest("malformado", &["bin/app"]), &[]);
    write_program(&tool, "bin/app");
    let opencode_path = fx.workspace.join(".opencode").join("opencode.json");
    let invalid = "{ \"mcp\": [";
    write_config(&opencode_path, invalid);
    let before = fs::read(&opencode_path).unwrap();

    let err = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap_err();
    assert_eq!(err.code(), "invalid_config");
    assert_eq!(fs::read(&opencode_path).unwrap(), before);
    assert!(fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool.id)
        .unwrap()
        .is_none());
    assert_no_temp_leftovers(&fx.workspace.join(".opencode"));

    let statuses = list_activations(&fx.store, &fx.workspace, &tool).unwrap();
    assert_eq!(statuses.len(), 4);
    let opencode = statuses
        .iter()
        .find(|s| s.agent == Agent::Opencode && s.kind == IntegrationKind::Mcp)
        .unwrap();
    assert_eq!(opencode.state, ActivationState::Error);
    assert!(opencode.interface_available);
    assert!(opencode.message.is_some());

    let err = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        false,
    )
    .unwrap_err();
    assert_eq!(err.code(), "invalid_config");
    assert_eq!(fs::read(&opencode_path).unwrap(), before);

    // `.mcp.json` malformado para Copilot também é reportado sem escrita.
    let copilot_path = fx.workspace.join(".mcp.json");
    write_config(&copilot_path, "não é json");
    let copilot_before = fs::read(&copilot_path).unwrap();
    let err = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Copilot,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap_err();
    assert_eq!(err.code(), "invalid_config");
    assert_eq!(fs::read(&copilot_path).unwrap(), copilot_before);
    assert_no_temp_leftovers(&fx.workspace);
    let statuses = list_activations(&fx.store, &fx.workspace, &tool).unwrap();
    let copilot = statuses
        .iter()
        .find(|s| s.agent == Agent::Copilot && s.kind == IntegrationKind::Mcp)
        .unwrap();
    assert_eq!(copilot.state, ActivationState::Error);
}

#[test]
fn sem_comando_para_o_so_atual_retorna_erro_explicativo() {
    let fx = Fixture::new();
    let mut manifest = base_manifest("so-errado");
    manifest["commands"] = commands_for_os(
        other_os_key(),
        json!({ "mcp": ["python", "server.py"], "cwd": "." }),
    );
    manifest["interfaces"] = json!({ "mcp": { "transport": "stdio" } });
    let tool = fx.write_tool("so-errado", &manifest, &[]);

    let err = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap_err();
    assert_eq!(err.code(), "unsupported_os");
    assert!(!fx.workspace.join(".opencode").exists());
    assert!(!fx.workspace.join(".mcp.json").exists());
    assert!(fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Mcp, &tool.id)
        .unwrap()
        .is_none());

    let statuses = list_activations(&fx.store, &fx.workspace, &tool).unwrap();
    assert_eq!(statuses.len(), 4);
    for agent in Agent::ALL {
        let status = statuses
            .iter()
            .find(|s| s.agent == agent && s.kind == IntegrationKind::Mcp)
            .unwrap();
        assert_eq!(status.state, ActivationState::Error);
        assert!(!status.interface_available);
        assert!(status.message.is_some());
    }
}

#[test]
fn recusa_ativacao_sem_usuario_agent_ou_sem_interface() {
    let fx = Fixture::new();
    let mut human_manifest = mcp_manifest("humana", &["bin/app"]);
    human_manifest["users"] = json!(["human"]);
    let human_tool = fx.write_tool("humana", &human_manifest, &[]);
    write_program(&human_tool, "bin/app");

    for enabled in [true, false] {
        let err = set_activation(
            &fx.store,
            &fx.workspace,
            &human_tool,
            Agent::Opencode,
            IntegrationKind::Mcp,
            enabled,
        )
        .unwrap_err();
        assert_eq!(err.code(), "activation_not_allowed");
    }
    for status in list_activations(&fx.store, &fx.workspace, &human_tool).unwrap() {
        assert_eq!(status.state, ActivationState::Inactive);
        assert!(!status.interface_available);
        assert!(status.message.is_some());
    }
    assert!(!fx.workspace.join(".opencode").exists());

    let mut without_mcp = base_manifest("sem-mcp");
    without_mcp["users"] = json!(["agent"]);
    without_mcp["interfaces"] = json!({ "skill": { "entry": "SKILL.md" } });
    let tool = fx.write_tool("sem-mcp", &without_mcp, &[("SKILL.md", "# Skill\n")]);
    let err = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Copilot,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap_err();
    assert_eq!(err.code(), "activation_not_allowed");
    let statuses = list_activations(&fx.store, &fx.workspace, &tool).unwrap();
    for status in statuses.iter().filter(|s| s.kind == IntegrationKind::Mcp) {
        assert_eq!(status.state, ActivationState::Inactive);
        assert!(!status.interface_available);
    }
}

#[test]
fn preserva_bom_utf8_do_config_existente() {
    let fx = Fixture::new();
    let tool = fx.write_tool("bom-teste", &mcp_manifest("bom-teste", &["bin/app"]), &[]);
    write_program(&tool, "bin/app");
    let config_path = fx.workspace.join(".opencode").join("opencode.json");
    write_config(&config_path, "\u{feff}{\"tema\":\"escuro\"}\n");

    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    let bytes = fs::read(&config_path).unwrap();
    assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF]);
    let value = read_jsonc(&config_path);
    assert_eq!(value["tema"], "escuro");
    assert!(value["mcp"]["servers"].get("jysnexus-bom-teste").is_some());
    assert_no_temp_leftovers(&fx.workspace.join(".opencode"));
}

#[cfg(unix)]
#[test]
fn preserva_permissoes_unix_do_config_existente() {
    use std::os::unix::fs::PermissionsExt;
    let fx = Fixture::new();
    let tool = fx.write_tool("perm-teste", &mcp_manifest("perm-teste", &["bin/app"]), &[]);
    write_program(&tool, "bin/app");
    let config_path = fx.workspace.join(".opencode").join("opencode.json");
    write_config(&config_path, "{\"tema\":\"escuro\"}\n");
    fs::set_permissions(&config_path, fs::Permissions::from_mode(0o640)).unwrap();

    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap();
    let mode = fs::metadata(&config_path).unwrap().permissions().mode() & 0o7777;
    assert_eq!(mode, 0o640);
    assert_no_temp_leftovers(&fx.workspace.join(".opencode"));
}

#[test]
fn ferramenta_skill_nao_aceita_ativacao_mcp_sem_comando() {
    // Usuário agent, interface skill apenas: MCP fica indisponível.
    let fx = Fixture::new();
    let tool = fx.write_tool(
        "so-skill",
        &skill_manifest("so-skill"),
        &[("SKILL.md", "# S\n")],
    );
    let err = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Mcp,
        true,
    )
    .unwrap_err();
    assert_eq!(err.code(), "activation_not_allowed");
    let user_types = &tool.users;
    assert!(user_types.contains(&UserType::Agent));
}
