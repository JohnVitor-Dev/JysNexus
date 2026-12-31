mod integration_support;

use integration_support::*;
use jysnexus_core::integrations::{list_activations, set_activation};
use jysnexus_core::model::{ActivationState, Agent, IntegrationKind, IntegrationRecord, Tool};
use serde_json::json;
use std::fs;
use std::path::Path;

fn skill_status(fx: &Fixture, tool: &Tool, agent: Agent) -> jysnexus_core::model::ActivationStatus {
    list_activations(&fx.store, &fx.workspace, tool)
        .unwrap()
        .into_iter()
        .find(|status| status.agent == agent && status.kind == IntegrationKind::Skill)
        .unwrap()
}

fn skill_tool(fx: &Fixture, id: &str) -> Tool {
    fx.write_tool(
        id,
        &skill_manifest(id),
        &[("SKILL.md", "# Skill de teste\n")],
    )
}

#[test]
fn skill_opencode_cria_link_aponta_para_ferramenta_e_desativa_apenas_o_link() {
    let fx = Fixture::new();
    let tool = skill_tool(&fx, "skill-opencode");
    let link = fx.workspace.join(".opencode").join("skills").join(&tool.id);
    let tool_dir = dunce::canonicalize(&tool.dir).unwrap();
    let expected_fp = fingerprint_path(&tool_dir);

    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        true,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Active);
    assert!(status.interface_available);
    assert_eq!(status.command, None);
    assert_eq!(
        status.entry_key.as_deref(),
        Some(".opencode/skills/skill-opencode")
    );
    assert_eq!(
        status.target_path.as_deref(),
        Some(link.to_string_lossy().as_ref())
    );

    assert_points_to(&link, &tool_dir);
    assert_eq!(
        fs::read_to_string(link.join("SKILL.md")).unwrap(),
        "# Skill de teste\n"
    );
    assert!(tool_dir.join("SKILL.md").is_file());
    assert!(!fx.workspace.join(".github").exists());

    let record = fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Skill, &tool.id)
        .unwrap()
        .unwrap();
    assert_eq!(record.target_path, link.to_string_lossy());
    assert_eq!(record.entry_key, ".opencode/skills/skill-opencode");
    assert_eq!(record.installed_fingerprint, expected_fp);
    assert_eq!(record.installed_fingerprint.len(), 64);
    assert!(!record.created_at.is_empty());

    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        false,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Inactive);
    assert!(fs::symlink_metadata(&link).is_err());
    assert!(tool_dir.join("SKILL.md").is_file());
    assert_eq!(
        fs::read_to_string(tool_dir.join("SKILL.md")).unwrap(),
        "# Skill de teste\n"
    );
    assert!(fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Skill, &tool.id)
        .unwrap()
        .is_none());
    assert_no_temp_leftovers(&fx.workspace.join(".opencode").join("skills"));
}

#[test]
fn skill_copilot_usa_github_skills_e_conflita_com_pasta_real() {
    let fx = Fixture::new();
    let tool = skill_tool(&fx, "skill-copilot");
    let link = fx.workspace.join(".github").join("skills").join(&tool.id);
    fs::create_dir_all(&link).unwrap();
    fs::write(link.join("sentinel.txt"), "conteúdo original").unwrap();

    let err = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Copilot,
        IntegrationKind::Skill,
        true,
    )
    .unwrap_err();
    assert_eq!(err.code(), "integration_conflict");
    assert_eq!(
        fs::read_to_string(link.join("sentinel.txt")).unwrap(),
        "conteúdo original"
    );
    assert!(fx
        .store
        .get_integration(Agent::Copilot, IntegrationKind::Skill, &tool.id)
        .unwrap()
        .is_none());
    assert_eq!(
        skill_status(&fx, &tool, Agent::Copilot).state,
        ActivationState::Conflict
    );

    fs::remove_dir_all(&link).unwrap();
    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Copilot,
        IntegrationKind::Skill,
        true,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Active);
    assert_eq!(
        status.entry_key.as_deref(),
        Some(".github/skills/skill-copilot")
    );
    assert_points_to(&link, &dunce::canonicalize(&tool.dir).unwrap());
    assert!(!fx.workspace.join(".opencode").exists());

    let record = fx
        .store
        .get_integration(Agent::Copilot, IntegrationKind::Skill, &tool.id)
        .unwrap()
        .unwrap();
    assert_eq!(record.target_path, link.to_string_lossy());
    assert_eq!(record.entry_key, ".github/skills/skill-copilot");
    assert_eq!(
        record.installed_fingerprint,
        fingerprint_path(&dunce::canonicalize(&tool.dir).unwrap())
    );

    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Copilot,
        IntegrationKind::Skill,
        false,
    )
    .unwrap();
    assert!(fs::symlink_metadata(&link).is_err());
    assert!(dunce::canonicalize(&tool.dir)
        .unwrap()
        .join("SKILL.md")
        .is_file());
}

#[test]
fn skill_conflita_com_link_existente_de_outro_destino_sem_ledger() {
    let fx = Fixture::new();
    let tool = skill_tool(&fx, "skill-outro-link");
    let outro = fx.workspace.join("outro-destino");
    fs::create_dir_all(&outro).unwrap();
    fs::write(outro.join("arquivo.txt"), "alheio").unwrap();
    let link = fx.workspace.join(".opencode").join("skills").join(&tool.id);
    create_link(&outro, &link);

    let status = skill_status(&fx, &tool, Agent::Opencode);
    assert_eq!(status.state, ActivationState::Conflict);
    assert!(status.interface_available);

    let err = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        true,
    )
    .unwrap_err();
    assert_eq!(err.code(), "integration_conflict");
    assert_points_to(&link, &outro);
    assert!(fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Skill, &tool.id)
        .unwrap()
        .is_none());

    let err = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        false,
    )
    .unwrap_err();
    assert_eq!(err.code(), "integration_conflict");
    assert_points_to(&link, &outro);
}

#[test]
fn skill_modificada_apos_instalacao_gera_conflito_e_nao_e_removida() {
    let fx = Fixture::new();
    let tool = skill_tool(&fx, "skill-modificada");
    let link = fx.workspace.join(".opencode").join("skills").join(&tool.id);
    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        true,
    )
    .unwrap();
    let record_before = fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Skill, &tool.id)
        .unwrap()
        .unwrap();

    // Usuário substitui o link por uma pasta real.
    remove_link(&link);
    fs::create_dir_all(&link).unwrap();
    fs::write(link.join("sentinel.txt"), "substituído").unwrap();

    let status = skill_status(&fx, &tool, Agent::Opencode);
    assert_eq!(status.state, ActivationState::Modified);
    assert!(status.message.is_some());

    let err = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        true,
    )
    .unwrap_err();
    assert_eq!(err.code(), "integration_conflict");
    let err = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        false,
    )
    .unwrap_err();
    assert_eq!(err.code(), "integration_conflict");
    assert_eq!(
        fs::read_to_string(link.join("sentinel.txt")).unwrap(),
        "substituído"
    );
    assert_eq!(
        fx.store
            .get_integration(Agent::Opencode, IntegrationKind::Skill, &tool.id)
            .unwrap()
            .unwrap(),
        record_before
    );
}

#[test]
fn skill_propria_desatualizada_e_atualizada_reativando() {
    let fx = Fixture::new();
    let tool = skill_tool(&fx, "skill-atualizada");
    let link = fx.workspace.join(".opencode").join("skills").join(&tool.id);
    let tool_dir = dunce::canonicalize(&tool.dir).unwrap();
    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        true,
    )
    .unwrap();
    let original = fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Skill, &tool.id)
        .unwrap()
        .unwrap();

    // Simula link nosso apontando para um destino antigo, registrado no ledger.
    let outro = fx.workspace.join("destino-antigo");
    fs::create_dir_all(&outro).unwrap();
    remove_link(&link);
    create_link(&outro, &link);
    let outdated = IntegrationRecord {
        agent: Agent::Opencode,
        kind: IntegrationKind::Skill,
        tool_id: tool.id.clone(),
        target_path: original.target_path.clone(),
        entry_key: original.entry_key.clone(),
        installed_fingerprint: fingerprint_path(&outro),
        created_at: original.created_at.clone(),
    };
    fx.store.upsert_integration(&outdated).unwrap();

    let status = skill_status(&fx, &tool, Agent::Opencode);
    assert_eq!(status.state, ActivationState::Modified);
    assert!(status
        .message
        .as_deref()
        .unwrap_or_default()
        .contains("destino"));

    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        true,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Active);
    assert_points_to(&link, &tool_dir);
    let updated = fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Skill, &tool.id)
        .unwrap()
        .unwrap();
    assert_eq!(updated.created_at, original.created_at);
    assert_eq!(updated.installed_fingerprint, fingerprint_path(&tool_dir));
    assert_eq!(updated.target_path, original.target_path);
    assert_eq!(updated.entry_key, original.entry_key);

    // Reativar de novo é idempotente e não mexe no link/ledger.
    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        true,
    )
    .unwrap();
    assert_points_to(&link, &tool_dir);
    assert_eq!(
        fx.store
            .get_integration(Agent::Opencode, IntegrationKind::Skill, &tool.id)
            .unwrap()
            .unwrap(),
        updated
    );
}

#[test]
fn skill_dos_dois_agentes_sao_independentes_e_limpeza_quando_link_some() {
    let fx = Fixture::new();
    let tool = skill_tool(&fx, "skill-dois");
    let opencode = fx.workspace.join(".opencode").join("skills").join(&tool.id);
    let copilot = fx.workspace.join(".github").join("skills").join(&tool.id);

    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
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
    assert_points_to(&opencode, &dunce::canonicalize(&tool.dir).unwrap());
    assert_points_to(&copilot, &dunce::canonicalize(&tool.dir).unwrap());
    assert_eq!(fx.store.list_integrations().unwrap().len(), 2);

    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        false,
    )
    .unwrap();
    assert!(fs::symlink_metadata(&opencode).is_err());
    assert_points_to(&copilot, &dunce::canonicalize(&tool.dir).unwrap());
    assert!(fx
        .store
        .get_integration(Agent::Copilot, IntegrationKind::Skill, &tool.id)
        .unwrap()
        .is_some());

    // Link do Copilot removido manualmente: desativar limpa o ledger sem erro.
    remove_link(&copilot);
    let status = skill_status(&fx, &tool, Agent::Copilot);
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
        Agent::Copilot,
        IntegrationKind::Skill,
        false,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Inactive);
    assert_eq!(fx.store.list_integrations().unwrap().len(), 0);
    let status = set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Copilot,
        IntegrationKind::Skill,
        false,
    )
    .unwrap();
    assert_eq!(status.state, ActivationState::Inactive);
}

#[test]
fn skill_nao_copia_arquivos_e_mantem_pasta_da_ferramenta() {
    let fx = Fixture::new();
    let id = "skill-sem-copia";
    let mut manifest = skill_manifest(id);
    manifest["description"] = json!("Skill de teste com descrição.");
    let tool = fx.write_tool(
        id,
        &manifest,
        &[("SKILL.md", "# Skill\n"), ("extra/recurso.txt", "dados")],
    );
    let link = fx.workspace.join(".opencode").join("skills").join(id);
    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        true,
    )
    .unwrap();
    assert_points_to(&link, &dunce::canonicalize(&tool.dir).unwrap());
    assert!(!link.join(".git").exists());
    assert_eq!(
        fs::read_to_string(link.join("extra").join("recurso.txt")).unwrap(),
        "dados"
    );
    // Modificar através do link altera o original (não é cópia).
    fs::write(link.join("novo.txt"), "criado pelo link").unwrap();
    assert_eq!(
        fs::read_to_string(tool.dir.join("novo.txt")).unwrap(),
        "criado pelo link"
    );
    // A desativação não apaga a ferramenta nem seus arquivos.
    set_activation(
        &fx.store,
        &fx.workspace,
        &tool,
        Agent::Opencode,
        IntegrationKind::Skill,
        false,
    )
    .unwrap();
    assert!(Path::new(&link).symlink_metadata().is_err());
    assert!(tool.dir.join("novo.txt").is_file());
    assert!(tool.dir.join("SKILL.md").is_file());
}
