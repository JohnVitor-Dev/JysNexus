mod integration_support;

use integration_support::*;
use jysnexus_core::integrations::{copy_skill, install_skill, list_activations, remove_skill};
use jysnexus_core::model::{ActivationState, Agent, IntegrationKind, Tool};
use std::fs;

fn skill_status(fx: &Fixture, tool: &Tool, agent: Agent) -> jysnexus_core::model::ActivationStatus {
    list_activations(&fx.store, &fx.workspace, tool)
        .unwrap()
        .into_iter()
        .find(|s| s.agent == agent && s.kind == IntegrationKind::Skill)
        .unwrap()
}

fn skill_tool(fx: &Fixture, id: &str) -> Tool {
    fx.write_tool(
        id,
        &skill_card(id),
        &[
            ("SKILL.md", "# Skill de teste\n"),
            ("extra/dados.txt", "conteudo"),
        ],
    )
}

#[test]
fn skill_instala_link_e_remove_apenas_o_link() {
    let fx = Fixture::new();
    let tool = skill_tool(&fx, "skill-opencode");
    let link = fx.workspace.join(".opencode").join("skills").join(&tool.id);
    let tool_dir = dunce::canonicalize(&tool.dir).unwrap();

    let status = install_skill(&fx.store, &fx.workspace, &tool, Agent::Opencode).unwrap();
    assert_eq!(status.state, ActivationState::Active);
    assert!(status.available);
    assert_points_to(&link, &tool_dir);
    assert_eq!(
        fs::read_to_string(link.join("SKILL.md")).unwrap(),
        "# Skill de teste\n"
    );

    let status = remove_skill(&fx.store, &fx.workspace, &tool, Agent::Opencode).unwrap();
    assert_eq!(status.state, ActivationState::Inactive);
    assert!(fs::symlink_metadata(&link).is_err());
    assert!(tool_dir.join("SKILL.md").is_file());
    assert!(fx
        .store
        .get_integration(Agent::Opencode, IntegrationKind::Skill, &tool.id)
        .unwrap()
        .is_none());
}

#[test]
fn skill_conflita_com_pasta_ou_link_alheio() {
    let fx = Fixture::new();
    let tool = skill_tool(&fx, "skill-conflito");
    let link = fx.workspace.join(".github").join("skills").join(&tool.id);
    fs::create_dir_all(&link).unwrap();
    fs::write(link.join("sentinel.txt"), "alheio").unwrap();

    let err = install_skill(&fx.store, &fx.workspace, &tool, Agent::Copilot).unwrap_err();
    assert_eq!(err.code(), "integration_conflict");
    assert_eq!(
        skill_status(&fx, &tool, Agent::Copilot).state,
        ActivationState::Conflict
    );
    assert_eq!(fs::read_to_string(link.join("sentinel.txt")).unwrap(), "alheio");
    let err = remove_skill(&fx.store, &fx.workspace, &tool, Agent::Copilot).unwrap_err();
    assert_eq!(err.code(), "integration_conflict");
    assert_eq!(fs::read_to_string(link.join("sentinel.txt")).unwrap(), "alheio");
}

#[test]
fn copy_skill_copia_sem_git_e_recusa_sobrescrever() {
    let fx = Fixture::new();
    let tool = skill_tool(&fx, "skill-copia");
    // Simula diretório .git dentro da skill (não deve ser copiado).
    fs::create_dir_all(tool.dir.join(".git")).unwrap();
    fs::write(tool.dir.join(".git").join("HEAD"), "ref: refs/heads/main").unwrap();

    let target_root = fx._tmp.path().join("destino-skills");
    let created = copy_skill(&tool, &target_root).unwrap();
    let dest = std::path::PathBuf::from(&created);
    assert_eq!(dest, target_root.join("skill-copia"));
    assert!(dest.join("SKILL.md").is_file());
    assert!(dest.join("extra").join("dados.txt").is_file());
    assert!(!dest.join(".git").exists());

    // Segunda cópia para o mesmo destino deve falhar sem sobrescrever.
    fs::write(dest.join("extra").join("dados.txt"), "modificado-local").unwrap();
    let err = copy_skill(&tool, &target_root).unwrap_err();
    assert_eq!(err.code(), "integration_conflict");
    assert_eq!(
        fs::read_to_string(dest.join("extra").join("dados.txt")).unwrap(),
        "modificado-local"
    );
}
