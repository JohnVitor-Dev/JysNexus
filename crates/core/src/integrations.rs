//! Integrações com agentes (T3): MCP e skills para OpenCode e GitHub Copilot.
//! Contrato: `docs/arquitetura.md` §8.

use crate::error::{CoreError, Result};
use crate::execution::resolve_tool_command;
use crate::model::{
    ActivationState, ActivationStatus, Agent, IntegrationKind, IntegrationRecord, ResolvedCommand,
    Tool, UserType,
};
use crate::paths;
use crate::state::{now_timestamp, Store};
use jsonc_parser::ast::{Object as AstObject, ObjectProp, Value as AstValue};
use jsonc_parser::common::Ranged;
use jsonc_parser::{parse_to_ast, ParseOptions};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

// Candidatos de configuração do OpenCode, em ordem de prioridade. Os caminhos são montados
// com `Path::join` para manter separadores nativos consistentes no ledger.
const OPENCODE_CONFIG_CANDIDATES: [[&str; 2]; 4] = [
    [".opencode", "opencode.jsonc"],
    [".opencode", "opencode.json"],
    ["", "opencode.jsonc"],
    ["", "opencode.json"],
];

// ---------------------------------------------------------------------------
// API pública
// ---------------------------------------------------------------------------

/// Lista o estado das 4 combinações agente × recurso para a ferramenta.
///
/// Sempre retorna todas as combinações na ordem `Agent::ALL` × `IntegrationKind::ALL`.
/// Ferramentas sem o usuário `agent` ou sem a interface correspondente resultam em
/// `inactive` com `interface_available = false`; comandos/entradas de skill ausentes
/// resultam em `error` com `interface_available = false`. Configurações malformadas
/// resultam em `error` (nunca em pânico e nunca sobrescritas).
pub fn list_activations(
    store: &Store,
    workspace_dir: &Path,
    tool: &Tool,
) -> Result<Vec<ActivationStatus>> {
    let workspace = workspace_root(workspace_dir);
    let mut out = Vec::with_capacity(4);
    for agent in Agent::ALL {
        for kind in IntegrationKind::ALL {
            let ctx = build_context(&workspace, tool, agent, kind);
            out.push(status_from_context(store, &ctx, tool)?);
        }
    }
    Ok(out)
}

/// Ativa/atualiza ou desativa uma integração seguindo o merge seguro com ledger.
///
/// Requer `agent` em `tool.users`, interface correspondente e (para MCP) comando resolvido
/// para o SO atual. Nunca sobrescreve configuração alheia ou modificada.
pub fn set_activation(
    store: &Store,
    workspace_dir: &Path,
    tool: &Tool,
    agent: Agent,
    kind: IntegrationKind,
    enabled: bool,
) -> Result<ActivationStatus> {
    if !tool.users.contains(&UserType::Agent) {
        return Err(CoreError::ActivationNotAllowed(format!(
            "a ferramenta {} não declara o usuário \"agent\"",
            tool.id
        )));
    }
    let has_interface = match kind {
        IntegrationKind::Mcp => tool.interfaces.mcp.is_some(),
        IntegrationKind::Skill => tool.interfaces.skill.is_some(),
    };
    if !has_interface {
        return Err(CoreError::ActivationNotAllowed(format!(
            "a ferramenta {} não oferece a interface {}",
            tool.id,
            kind.id()
        )));
    }

    let workspace = workspace_root(workspace_dir);

    if enabled {
        match kind {
            IntegrationKind::Mcp => {
                let (path, entry_key, segments) = mcp_config_location(&workspace, agent, tool);
                let command = resolve_tool_command(tool, true)?;
                let desired = mcp_entry(agent, &command);
                enable_mcp(store, tool, agent, &path, &entry_key, &segments, &desired)?;
            }
            IntegrationKind::Skill => {
                let target_dir = skill_target_dir(tool).map_err(CoreError::ActivationNotAllowed)?;
                let desired_fp = fingerprint_path(&target_dir);
                let (link_path, target_path, rel_key) = skill_location(&workspace, agent, tool);
                enable_skill(
                    store,
                    tool,
                    agent,
                    &target_dir,
                    &desired_fp,
                    &link_path,
                    &target_path,
                    &rel_key,
                )?;
            }
        }
    } else {
        match kind {
            IntegrationKind::Mcp => {
                let (path, entry_key, segments) = mcp_config_location(&workspace, agent, tool);
                disable_mcp(store, tool, agent, &path, &entry_key, &segments)?;
            }
            IntegrationKind::Skill => {
                let (link_path, target_path, rel_key) = skill_location(&workspace, agent, tool);
                disable_skill(store, tool, agent, &link_path, &target_path, &rel_key)?;
            }
        }
    }

    let ctx = build_context(&workspace, tool, agent, kind);
    status_from_context(store, &ctx, tool)
}

// ---------------------------------------------------------------------------
// Localização dos alvos e contexto
// ---------------------------------------------------------------------------

fn workspace_root(workspace_dir: &Path) -> PathBuf {
    if let Ok(canon) = dunce::canonicalize(workspace_dir) {
        return canon;
    }
    if workspace_dir.is_absolute() {
        workspace_dir.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(workspace_dir))
            .unwrap_or_else(|_| workspace_dir.to_path_buf())
    }
}

fn path_string(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn opencode_config_path(workspace: &Path) -> PathBuf {
    for [dir, file] in OPENCODE_CONFIG_CANDIDATES {
        let path = if dir.is_empty() {
            workspace.join(file)
        } else {
            workspace.join(dir).join(file)
        };
        if path.is_file() {
            return path;
        }
    }
    workspace.join(".opencode").join("opencode.json")
}

/// Devolve `(caminho do config, entry_key, segmentos até a entrada)`.
fn mcp_config_location(
    workspace: &Path,
    agent: Agent,
    tool: &Tool,
) -> (PathBuf, String, Vec<String>) {
    let name = format!("jysnexus-{}", tool.id);
    match agent {
        Agent::Opencode => {
            let path = opencode_config_path(workspace);
            let entry_key = format!("mcp.servers.{name}");
            let segments = vec!["mcp".to_string(), "servers".to_string(), name];
            (path, entry_key, segments)
        }
        Agent::Copilot => {
            let path = workspace.join(".mcp.json");
            let entry_key = format!("mcpServers.{name}");
            let segments = vec!["mcpServers".to_string(), name];
            (path, entry_key, segments)
        }
    }
}

/// Devolve `(caminho absoluto do link, target_path, entry_key relativo)`.
fn skill_location(workspace: &Path, agent: Agent, tool: &Tool) -> (PathBuf, String, String) {
    let (rel_key, link) = match agent {
        Agent::Opencode => (
            format!(".opencode/skills/{}", tool.id),
            workspace.join(".opencode").join("skills").join(&tool.id),
        ),
        Agent::Copilot => (
            format!(".github/skills/{}", tool.id),
            workspace.join(".github").join("skills").join(&tool.id),
        ),
    };
    let target_path = path_string(&link);
    (link, target_path, rel_key)
}

struct Context {
    agent: Agent,
    kind: IntegrationKind,
    target_path: String,
    entry_key: String,
    command: Option<ResolvedCommand>,
    desired_mcp: Option<Value>,
    desired_skill_fp: Option<String>,
    link_path: Option<PathBuf>,
    config_segments: Vec<String>,
    interface_available: bool,
    precondition_error: Option<String>,
    precondition_state: ActivationState,
}

fn build_context(workspace: &Path, tool: &Tool, agent: Agent, kind: IntegrationKind) -> Context {
    match kind {
        IntegrationKind::Mcp => {
            let (path, entry_key, config_segments) = mcp_config_location(workspace, agent, tool);
            let mut ctx = Context {
                agent,
                kind,
                target_path: path_string(&path),
                entry_key,
                command: None,
                desired_mcp: None,
                desired_skill_fp: None,
                link_path: None,
                config_segments,
                interface_available: false,
                precondition_error: None,
                precondition_state: ActivationState::Inactive,
            };
            if !tool.users.contains(&UserType::Agent) {
                ctx.precondition_error = Some(format!(
                    "a ferramenta {} não declara o usuário \"agent\"",
                    tool.id
                ));
                return ctx;
            }
            if tool.interfaces.mcp.is_none() {
                ctx.precondition_error = Some(format!(
                    "a ferramenta {} não oferece a interface mcp",
                    tool.id
                ));
                return ctx;
            }
            match resolve_tool_command(tool, true) {
                Ok(command) => {
                    ctx.interface_available = true;
                    ctx.desired_mcp = Some(mcp_entry(agent, &command));
                    ctx.command = Some(command);
                }
                Err(err) => {
                    ctx.precondition_state = ActivationState::Error;
                    ctx.precondition_error = Some(format!("comando MCP indisponível: {err}"));
                }
            }
            ctx
        }
        IntegrationKind::Skill => {
            let (link_path, target_path, entry_key) = skill_location(workspace, agent, tool);
            let mut ctx = Context {
                agent,
                kind,
                target_path,
                entry_key,
                command: None,
                desired_mcp: None,
                desired_skill_fp: None,
                link_path: Some(link_path),
                config_segments: Vec::new(),
                interface_available: false,
                precondition_error: None,
                precondition_state: ActivationState::Inactive,
            };
            if !tool.users.contains(&UserType::Agent) {
                ctx.precondition_error = Some(format!(
                    "a ferramenta {} não declara o usuário \"agent\"",
                    tool.id
                ));
                return ctx;
            }
            if tool.interfaces.skill.is_none() {
                ctx.precondition_error = Some(format!(
                    "a ferramenta {} não oferece a interface skill",
                    tool.id
                ));
                return ctx;
            }
            match skill_target_dir(tool) {
                Ok(target_dir) => {
                    ctx.interface_available = true;
                    ctx.desired_skill_fp = Some(fingerprint_path(&target_dir));
                }
                Err(msg) => {
                    ctx.precondition_state = ActivationState::Error;
                    ctx.precondition_error = Some(msg);
                }
            }
            ctx
        }
    }
}

fn skill_target_dir(tool: &Tool) -> std::result::Result<PathBuf, String> {
    let skill = tool
        .interfaces
        .skill
        .as_ref()
        .ok_or_else(|| format!("a ferramenta {} não oferece a interface skill", tool.id))?;
    let entry = paths::safe_join_within(&tool.dir, &skill.entry, false).map_err(|err| {
        format!(
            "entrada de skill {:?} ausente ou inválida na ferramenta {}: {err}",
            skill.entry, tool.id
        )
    })?;
    if !entry.is_file() {
        return Err(format!(
            "entrada de skill {:?} não é um arquivo na ferramenta {}",
            skill.entry, tool.id
        ));
    }
    dunce::canonicalize(&tool.dir)
        .map_err(|err| format!("pasta da ferramenta {} inacessível: {err}", tool.id))
}

fn mcp_entry(agent: Agent, command: &ResolvedCommand) -> Value {
    let mut map = Map::new();
    match agent {
        Agent::Opencode => {
            map.insert("type".into(), Value::String("local".into()));
            map.insert(
                "command".into(),
                Value::Array(command.argv().into_iter().map(Value::String).collect()),
            );
            map.insert("cwd".into(), Value::String(command.cwd.clone()));
        }
        Agent::Copilot => {
            map.insert("type".into(), Value::String("local".into()));
            map.insert("command".into(), Value::String(command.program.clone()));
            map.insert(
                "args".into(),
                Value::Array(command.args.iter().cloned().map(Value::String).collect()),
            );
            map.insert("cwd".into(), Value::String(command.cwd.clone()));
            map.insert(
                "tools".into(),
                Value::Array(vec![Value::String("*".into())]),
            );
        }
    }
    Value::Object(map)
}

// ---------------------------------------------------------------------------
// Status (list_activations)
// ---------------------------------------------------------------------------

fn status_from_context(store: &Store, ctx: &Context, tool: &Tool) -> Result<ActivationStatus> {
    let mut status = ActivationStatus {
        agent: ctx.agent,
        kind: ctx.kind,
        state: ActivationState::Inactive,
        interface_available: ctx.interface_available,
        message: None,
        target_path: Some(ctx.target_path.clone()),
        entry_key: Some(ctx.entry_key.clone()),
        command: ctx.command.clone(),
    };

    if let Some(message) = &ctx.precondition_error {
        status.state = ctx.precondition_state;
        status.message = Some(message.clone());
        return Ok(status);
    }

    match ctx.kind {
        IntegrationKind::Mcp => inspect_mcp_status(store, ctx, tool, &mut status)?,
        IntegrationKind::Skill => inspect_skill_status(store, ctx, tool, &mut status)?,
    }
    Ok(status)
}

fn inspect_mcp_status(
    store: &Store,
    ctx: &Context,
    tool: &Tool,
    status: &mut ActivationStatus,
) -> Result<()> {
    let path = PathBuf::from(&ctx.target_path);
    let ledger = store.get_integration(ctx.agent, IntegrationKind::Mcp, &tool.id)?;
    let matching_ledger = ledger
        .as_ref()
        .filter(|rec| record_matches(rec, &ctx.target_path, &ctx.entry_key));

    let file = match read_config_file(&path) {
        Ok(Some(file)) => file,
        Ok(None) => {
            status.state = ActivationState::Inactive;
            if matching_ledger.is_some() {
                status.message = Some(
                    "configuração não existe mais; o ledger será limpo ao ativar ou desativar"
                        .into(),
                );
            }
            return Ok(());
        }
        Err(err) => {
            status.state = ActivationState::Error;
            status.message = Some(err.to_string());
            return Ok(());
        }
    };

    let root = match parse_root(&file.text) {
        Ok(root) => root,
        Err(err) => {
            status.state = ActivationState::Error;
            status.message = Some(err.to_string());
            return Ok(());
        }
    };

    let Some(current_ast) = ast_get(&root, &ctx.config_segments) else {
        status.state = ActivationState::Inactive;
        if matching_ledger.is_some() {
            status.message = Some(
                "entrada ausente na configuração; o ledger será limpo ao ativar ou desativar"
                    .into(),
            );
        }
        return Ok(());
    };

    let current = match ast_to_json(current_ast) {
        Ok(value) => value,
        Err(err) => {
            status.state = ActivationState::Error;
            status.message = Some(err.to_string());
            return Ok(());
        }
    };
    let current_fp = fingerprint_json(&current);
    let Some(desired) = ctx.desired_mcp.as_ref() else {
        status.state = ActivationState::Error;
        status.message = Some("contexto MCP sem comando resolvido".into());
        return Ok(());
    };

    if json_equal(&current, desired) {
        status.state = ActivationState::Active;
        return Ok(());
    }

    match matching_ledger {
        Some(rec) if rec.installed_fingerprint == current_fp => {
            status.state = ActivationState::Modified;
            status.message = Some(
                "entrada instalada pelo JysNexus está desatualizada em relação ao manifesto atual; reative para atualizar"
                    .into(),
            );
        }
        Some(_) => {
            status.state = ActivationState::Modified;
            status.message = Some(
                "entrada foi modificada após a instalação; reative ou desative após resolver manualmente"
                    .into(),
            );
        }
        None => {
            status.state = ActivationState::Conflict;
            status.message = Some(format!(
                "a entrada {:?} em {} já existe e não foi criada pelo JysNexus",
                ctx.entry_key,
                path.display()
            ));
        }
    }
    Ok(())
}

fn inspect_skill_status(
    store: &Store,
    ctx: &Context,
    tool: &Tool,
    status: &mut ActivationStatus,
) -> Result<()> {
    let ledger = store.get_integration(ctx.agent, IntegrationKind::Skill, &tool.id)?;
    let matching_ledger = ledger
        .as_ref()
        .filter(|rec| record_matches(rec, &ctx.target_path, &ctx.entry_key));
    let (Some(desired_fp), Some(link_path)) =
        (ctx.desired_skill_fp.as_ref(), ctx.link_path.as_ref())
    else {
        status.state = ActivationState::Error;
        status.message = Some("contexto de skill incompleto".into());
        return Ok(());
    };

    match inspect_link(link_path) {
        Err(err) => {
            status.state = ActivationState::Error;
            status.message = Some(err.to_string());
        }
        Ok(LinkInspect::Missing) => {
            status.state = ActivationState::Inactive;
            if matching_ledger.is_some() {
                status.message =
                    Some("link ausente; o ledger será limpo ao ativar ou desativar".into());
            }
        }
        Ok(LinkInspect::Link { fingerprint, .. }) => {
            if &fingerprint == desired_fp {
                status.state = ActivationState::Active;
            } else {
                match matching_ledger {
                    Some(rec) if &rec.installed_fingerprint == &fingerprint => {
                        status.state = ActivationState::Modified;
                        status.message = Some(
                            "link instalado pelo JysNexus aponta para destino diferente do atual; reative para atualizar"
                                .into(),
                        );
                    }
                    Some(_) => {
                        status.state = ActivationState::Modified;
                        status.message = Some(
                            "link foi modificado após a instalação; reative ou desative após resolver manualmente"
                                .into(),
                        );
                    }
                    None => {
                        status.state = ActivationState::Conflict;
                        status.message = Some(format!(
                            "o link {} já existe e não foi criado pelo JysNexus",
                            link_path.display()
                        ));
                    }
                }
            }
        }
        Ok(LinkInspect::Other) => {
            if matching_ledger.is_some() {
                status.state = ActivationState::Modified;
                status.message =
                    Some("o caminho do link foi substituído por outro arquivo ou pasta".into());
            } else {
                status.state = ActivationState::Conflict;
                status.message = Some(format!(
                    "o caminho {} já existe e não foi criado pelo JysNexus",
                    link_path.display()
                ));
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// MCP: ativar/desativar com merge JSONC e ledger
// ---------------------------------------------------------------------------

fn record_matches(record: &IntegrationRecord, target_path: &str, entry_key: &str) -> bool {
    paths_equal_str(&record.target_path, target_path) && record.entry_key == entry_key
}

fn paths_equal_str(a: &str, b: &str) -> bool {
    if cfg!(windows) {
        a.eq_ignore_ascii_case(b)
    } else {
        a == b
    }
}

fn load_config_for_edit(path: &Path) -> Result<(String, bool, bool, Option<u32>)> {
    match read_config_file(path)? {
        Some(file) => {
            parse_root(&file.text)?;
            Ok((file.text, true, file.bom, file.unix_mode))
        }
        None => Ok(("{}".to_string(), false, false, None)),
    }
}

#[allow(clippy::too_many_arguments)]
fn enable_mcp(
    store: &Store,
    tool: &Tool,
    agent: Agent,
    path: &Path,
    entry_key: &str,
    segments: &[String],
    desired: &Value,
) -> Result<()> {
    let target_path = path_string(path);
    let desired_fp = fingerprint_json(desired);
    let ledger = store.get_integration(agent, IntegrationKind::Mcp, &tool.id)?;
    let (original_text, existed, bom, unix_mode) = load_config_for_edit(path)?;
    let root = parse_root(&original_text)?;

    if let Some(current_ast) = ast_get(&root, segments) {
        let current = ast_to_json(current_ast)?;
        if json_equal(&current, desired) {
            ensure_ledger(
                store,
                ledger.as_ref(),
                agent,
                IntegrationKind::Mcp,
                &tool.id,
                &target_path,
                entry_key,
                &desired_fp,
            )?;
            return Ok(());
        }
        let current_fp = fingerprint_json(&current);
        let owned = ledger.as_ref().is_some_and(|rec| {
            record_matches(rec, &target_path, entry_key) && rec.installed_fingerprint == current_fp
        });
        if !owned {
            return Err(CoreError::IntegrationConflict(format!(
                "a entrada {:?} em {} já existe e não foi criada pelo JysNexus ou foi modificada; nada foi alterado",
                entry_key,
                path.display()
            )));
        }
        let edited = jsonc_set(&original_text, segments, desired)?;
        let final_text = ensure_trailing_newline(edited, existed);
        write_config_file(path, &final_text, bom, unix_mode)?;
        let created_at = ledger
            .as_ref()
            .map(|rec| rec.created_at.clone())
            .unwrap_or_else(now_timestamp);
        if let Err(err) = store.upsert_integration(&IntegrationRecord {
            agent,
            kind: IntegrationKind::Mcp,
            tool_id: tool.id.clone(),
            target_path,
            entry_key: entry_key.to_string(),
            installed_fingerprint: desired_fp,
            created_at,
        }) {
            rollback_config(path, &original_text, existed, bom, unix_mode);
            return Err(err);
        }
        return Ok(());
    }

    let edited = jsonc_set(&original_text, segments, desired)?;
    let final_text = ensure_trailing_newline(edited, existed);
    write_config_file(path, &final_text, bom, unix_mode)?;
    let created_at = ledger
        .as_ref()
        .map(|rec| rec.created_at.clone())
        .unwrap_or_else(now_timestamp);
    if let Err(err) = store.upsert_integration(&IntegrationRecord {
        agent,
        kind: IntegrationKind::Mcp,
        tool_id: tool.id.clone(),
        target_path,
        entry_key: entry_key.to_string(),
        installed_fingerprint: desired_fp,
        created_at,
    }) {
        rollback_config(path, &original_text, existed, bom, unix_mode);
        return Err(err);
    }
    Ok(())
}

fn ensure_trailing_newline(mut text: String, existed: bool) -> String {
    if !existed && !text.ends_with('\n') {
        text.push('\n');
    }
    text
}

fn rollback_config(path: &Path, original: &str, existed: bool, bom: bool, unix_mode: Option<u32>) {
    if existed {
        let _ = write_config_file(path, original, bom, unix_mode);
    } else {
        let _ = fs::remove_file(path);
    }
}

fn disable_mcp(
    store: &Store,
    tool: &Tool,
    agent: Agent,
    path: &Path,
    entry_key: &str,
    segments: &[String],
) -> Result<()> {
    let target_path = path_string(path);
    let ledger = store.get_integration(agent, IntegrationKind::Mcp, &tool.id)?;
    let ledger_matches = ledger
        .as_ref()
        .is_some_and(|rec| record_matches(rec, &target_path, entry_key));

    let Some(file) = read_config_file(path)? else {
        if ledger_matches {
            store.delete_integration(agent, IntegrationKind::Mcp, &tool.id)?;
        }
        return Ok(());
    };
    let original_text = file.text.clone();
    let root = parse_root(&original_text)?;
    let Some(current_ast) = ast_get(&root, segments) else {
        if ledger_matches {
            store.delete_integration(agent, IntegrationKind::Mcp, &tool.id)?;
        }
        return Ok(());
    };
    let current = ast_to_json(current_ast)?;
    let current_fp = fingerprint_json(&current);

    let Some(record) = ledger.as_ref().filter(|_| ledger_matches) else {
        return Err(CoreError::IntegrationConflict(format!(
            "a entrada {:?} em {} não foi criada pelo JysNexus; nada foi alterado",
            entry_key,
            path.display()
        )));
    };
    if record.installed_fingerprint != current_fp {
        return Err(CoreError::IntegrationConflict(format!(
            "a entrada {:?} em {} foi modificada após a instalação; nada foi alterado",
            entry_key,
            path.display()
        )));
    }

    let (edited, removed) = jsonc_remove(&original_text, segments)?;
    if removed {
        write_config_file(path, &edited, file.bom, file.unix_mode)?;
    }
    if let Err(err) = store.delete_integration(agent, IntegrationKind::Mcp, &tool.id) {
        if removed {
            let _ = write_config_file(path, &original_text, file.bom, file.unix_mode);
        }
        return Err(err);
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn ensure_ledger(
    store: &Store,
    existing: Option<&IntegrationRecord>,
    agent: Agent,
    kind: IntegrationKind,
    tool_id: &str,
    target_path: &str,
    entry_key: &str,
    fingerprint: &str,
) -> Result<()> {
    let up_to_date = existing.is_some_and(|rec| {
        record_matches(rec, target_path, entry_key) && rec.installed_fingerprint == fingerprint
    });
    if up_to_date {
        return Ok(());
    }
    let created_at = existing
        .map(|rec| rec.created_at.clone())
        .unwrap_or_else(now_timestamp);
    store.upsert_integration(&IntegrationRecord {
        agent,
        kind,
        tool_id: tool_id.to_string(),
        target_path: target_path.to_string(),
        entry_key: entry_key.to_string(),
        installed_fingerprint: fingerprint.to_string(),
        created_at,
    })
}

// ---------------------------------------------------------------------------
// Skills: links (junction no Windows, symlink no Unix)
// ---------------------------------------------------------------------------

enum LinkInspect {
    Missing,
    Link {
        #[allow(dead_code)]
        target: PathBuf,
        fingerprint: String,
    },
    Other,
}

#[allow(clippy::too_many_arguments)]
fn enable_skill(
    store: &Store,
    tool: &Tool,
    agent: Agent,
    target_dir: &Path,
    desired_fp: &str,
    link_path: &Path,
    target_path: &str,
    rel_key: &str,
) -> Result<()> {
    let ledger = store.get_integration(agent, IntegrationKind::Skill, &tool.id)?;
    match inspect_link(link_path)? {
        LinkInspect::Missing => {
            create_dir_link(target_dir, link_path)?;
            let created_at = ledger
                .as_ref()
                .map(|rec| rec.created_at.clone())
                .unwrap_or_else(now_timestamp);
            if let Err(err) = store.upsert_integration(&IntegrationRecord {
                agent,
                kind: IntegrationKind::Skill,
                tool_id: tool.id.clone(),
                target_path: target_path.to_string(),
                entry_key: rel_key.to_string(),
                installed_fingerprint: desired_fp.to_string(),
                created_at,
            }) {
                let _ = remove_dir_link(link_path);
                return Err(err);
            }
        }
        LinkInspect::Link {
            target: old_target,
            fingerprint: current_fp,
        } => {
            if current_fp == desired_fp {
                ensure_ledger(
                    store,
                    ledger.as_ref(),
                    agent,
                    IntegrationKind::Skill,
                    &tool.id,
                    target_path,
                    rel_key,
                    desired_fp,
                )?;
            } else {
                let owned = ledger.as_ref().is_some_and(|rec| {
                    record_matches(rec, target_path, rel_key)
                        && rec.installed_fingerprint == current_fp
                });
                if !owned {
                    return Err(CoreError::IntegrationConflict(format!(
                        "o link {} já existe e não foi criado pelo JysNexus ou foi modificado; nada foi alterado",
                        link_path.display()
                    )));
                }
                remove_dir_link(link_path)?;
                if let Err(err) = create_dir_link(target_dir, link_path) {
                    let _ = create_dir_link(&old_target, link_path);
                    return Err(err);
                }
                let created_at = ledger
                    .as_ref()
                    .map(|rec| rec.created_at.clone())
                    .unwrap_or_else(now_timestamp);
                if let Err(err) = store.upsert_integration(&IntegrationRecord {
                    agent,
                    kind: IntegrationKind::Skill,
                    tool_id: tool.id.clone(),
                    target_path: target_path.to_string(),
                    entry_key: rel_key.to_string(),
                    installed_fingerprint: desired_fp.to_string(),
                    created_at,
                }) {
                    let _ = remove_dir_link(link_path);
                    let _ = create_dir_link(&old_target, link_path);
                    return Err(err);
                }
            }
        }
        LinkInspect::Other => {
            return Err(CoreError::IntegrationConflict(format!(
                "o caminho {} já existe e não é um link criado pelo JysNexus; nada foi alterado",
                link_path.display()
            )));
        }
    }
    Ok(())
}

fn disable_skill(
    store: &Store,
    tool: &Tool,
    agent: Agent,
    link_path: &Path,
    target_path: &str,
    rel_key: &str,
) -> Result<()> {
    let ledger = store.get_integration(agent, IntegrationKind::Skill, &tool.id)?;
    let matching = ledger
        .as_ref()
        .filter(|rec| record_matches(rec, target_path, rel_key));
    match inspect_link(link_path)? {
        LinkInspect::Missing => {
            if matching.is_some() {
                store.delete_integration(agent, IntegrationKind::Skill, &tool.id)?;
            }
            Ok(())
        }
        LinkInspect::Link {
            target,
            fingerprint,
        } => {
            let Some(record) = matching else {
                return Err(CoreError::IntegrationConflict(format!(
                    "o link {} não foi criado pelo JysNexus; nada foi alterado",
                    link_path.display()
                )));
            };
            if record.installed_fingerprint != fingerprint {
                return Err(CoreError::IntegrationConflict(format!(
                    "o link {} foi modificado após a instalação; nada foi alterado",
                    link_path.display()
                )));
            }
            remove_dir_link(link_path)?;
            if let Err(err) = store.delete_integration(agent, IntegrationKind::Skill, &tool.id) {
                let _ = create_dir_link(&target, link_path);
                return Err(err);
            }
            Ok(())
        }
        LinkInspect::Other => Err(CoreError::IntegrationConflict(format!(
            "o caminho {} não é um link criado pelo JysNexus; nada foi alterado",
            link_path.display()
        ))),
    }
}

fn create_dir_link(target: &Path, link: &Path) -> Result<()> {
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent)?;
    }
    #[cfg(windows)]
    {
        junction::create(target, link).map_err(|err| {
            CoreError::Io(io::Error::new(
                err.kind(),
                format!(
                    "falha ao criar junction {} -> {}: {err}",
                    link.display(),
                    target.display()
                ),
            ))
        })
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link).map_err(|err| {
            CoreError::Io(io::Error::new(
                err.kind(),
                format!(
                    "falha ao criar symlink {} -> {}: {err}",
                    link.display(),
                    target.display()
                ),
            ))
        })
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = (target, link);
        Err(CoreError::UnsupportedOs(
            "links de skill não são suportados neste sistema operacional".into(),
        ))
    }
}

fn remove_dir_link(link: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        match junction::exists(link) {
            Ok(true) => {
                junction::delete(link).map_err(|err| {
                    CoreError::Io(io::Error::new(
                        err.kind(),
                        format!("falha ao remover junction {}: {err}", link.display()),
                    ))
                })?;
                // `FSCTL_DELETE_REPARSE_POINT` transforma o junction em um diretório vazio;
                // removemos apenas essa pasta vazia (nunca o destino da ferramenta).
                fs::remove_dir(link).map_err(|err| {
                    CoreError::Io(io::Error::new(
                        err.kind(),
                        format!(
                            "falha ao remover diretório vazio do junction {}: {err}",
                            link.display()
                        ),
                    ))
                })
            }
            _ => {
                // Symlink criado externamente: remove somente o link, nunca o destino.
                if let Ok(meta) = fs::symlink_metadata(link) {
                    if meta.file_type().is_symlink() {
                        return fs::remove_dir(link)
                            .or_else(|_| fs::remove_file(link))
                            .map_err(|err| {
                                CoreError::Io(io::Error::new(
                                    err.kind(),
                                    format!("falha ao remover link {}: {err}", link.display()),
                                ))
                            });
                    }
                }
                fs::remove_file(link).map_err(CoreError::Io)
            }
        }
    }
    #[cfg(unix)]
    {
        fs::remove_file(link).map_err(|err| {
            CoreError::Io(io::Error::new(
                err.kind(),
                format!("falha ao remover link {}: {err}", link.display()),
            ))
        })
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = link;
        Err(CoreError::UnsupportedOs(
            "links de skill não são suportados neste sistema operacional".into(),
        ))
    }
}

fn inspect_link(link: &Path) -> Result<LinkInspect> {
    let meta = match fs::symlink_metadata(link) {
        Ok(meta) => meta,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(LinkInspect::Missing),
        Err(err) => return Err(CoreError::Io(err)),
    };

    #[cfg(windows)]
    {
        match junction::exists(link) {
            Ok(true) => {
                let target = junction::get_target(link).map_err(CoreError::Io)?;
                let resolved = resolve_link_target(link, &target);
                let fingerprint = fingerprint_path(&resolved);
                return Ok(LinkInspect::Link {
                    target: resolved,
                    fingerprint,
                });
            }
            // Caminho comum (não é reparse point) ou erro ao consultar o reparse point:
            // segue para a checagem de symlink/pasta comum.
            Ok(false) | Err(_) => {}
        }
        if meta.file_type().is_symlink() {
            let target = fs::read_link(link).map_err(CoreError::Io)?;
            let resolved = resolve_link_target(link, &target);
            let fingerprint = fingerprint_path(&resolved);
            return Ok(LinkInspect::Link {
                target: resolved,
                fingerprint,
            });
        }
        Ok(LinkInspect::Other)
    }

    #[cfg(not(windows))]
    {
        let _ = meta;
        if meta.file_type().is_symlink() {
            let target = fs::read_link(link).map_err(CoreError::Io)?;
            let resolved = resolve_link_target(link, &target);
            let fingerprint = fingerprint_path(&resolved);
            return Ok(LinkInspect::Link {
                target: resolved,
                fingerprint,
            });
        }
        Ok(LinkInspect::Other)
    }
}

fn resolve_link_target(link: &Path, target: &Path) -> PathBuf {
    if target.is_absolute() {
        target.to_path_buf()
    } else {
        link.parent().unwrap_or_else(|| Path::new(".")).join(target)
    }
}

fn fingerprint_path(path: &Path) -> String {
    let normalized = dunce::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let text = normalized.to_string_lossy();
    sha256_hex(text.as_bytes())
}

// ---------------------------------------------------------------------------
// JSONC: parse estrito, leitura, edição cirúrgica e escrita atômica
// ---------------------------------------------------------------------------

struct ConfigFile {
    text: String,
    bom: bool,
    unix_mode: Option<u32>,
}

fn read_config_file(path: &Path) -> Result<Option<ConfigFile>> {
    let meta = match fs::metadata(path) {
        Ok(meta) => meta,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(CoreError::Io(err)),
    };
    if !meta.is_file() {
        return Err(CoreError::InvalidConfig(format!(
            "configuração não é um arquivo: {}",
            path.display()
        )));
    }
    let bytes = fs::read(path)?;
    let raw = String::from_utf8(bytes).map_err(|_| {
        CoreError::InvalidConfig(format!(
            "configuração não está em UTF-8 válido: {}",
            path.display()
        ))
    })?;
    let (bom, text) = match raw.strip_prefix('\u{feff}') {
        Some(rest) => (true, rest.to_string()),
        None => (false, raw),
    };
    #[cfg(unix)]
    let unix_mode = {
        use std::os::unix::fs::PermissionsExt;
        Some(meta.permissions().mode() & 0o7777)
    };
    #[cfg(not(unix))]
    let unix_mode = {
        let _ = &meta;
        None
    };
    Ok(Some(ConfigFile {
        text,
        bom,
        unix_mode,
    }))
}

fn write_config_file(path: &Path, text: &str, bom: bool, unix_mode: Option<u32>) -> Result<()> {
    let mut bytes = Vec::with_capacity(text.len() + 3);
    if bom {
        bytes.extend_from_slice("\u{feff}".as_bytes());
    }
    bytes.extend_from_slice(text.as_bytes());
    atomic_write(path, &bytes, unix_mode)
}

fn atomic_write(path: &Path, bytes: &[u8], unix_mode: Option<u32>) -> Result<()> {
    let parent = path.parent().ok_or_else(|| {
        CoreError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("caminho sem diretório: {}", path.display()),
        ))
    })?;
    fs::create_dir_all(parent)?;
    let file_name = path.file_name().ok_or_else(|| {
        CoreError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("caminho sem nome de arquivo: {}", path.display()),
        ))
    })?;
    let tmp_path = parent.join(format!(
        ".{}.tmp-{}",
        file_name.to_string_lossy(),
        uuid::Uuid::new_v4().simple()
    ));

    let result: io::Result<()> = (|| {
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            if let Some(mode) = unix_mode {
                options.mode(mode);
            }
        }
        let mut file = options.open(&tmp_path)?;
        file.write_all(bytes)?;
        file.flush()?;
        file.sync_all()?;
        drop(file);
        #[cfg(unix)]
        if let Some(mode) = unix_mode {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&tmp_path, fs::Permissions::from_mode(mode))?;
        }
        let _ = unix_mode;
        fs::rename(&tmp_path, path)?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    result.map_err(CoreError::Io)
}

fn strict_parse_options() -> ParseOptions {
    ParseOptions {
        allow_comments: true,
        allow_loose_object_property_names: false,
        allow_trailing_commas: true,
        allow_missing_commas: false,
        allow_single_quoted_strings: false,
        allow_hexadecimal_numbers: false,
        allow_unary_plus_numbers: false,
        allow_bare_decimal_point_numbers: false,
        allow_non_finite_numbers: false,
        allow_extended_string_escapes: false,
    }
}

fn parse_root<'a>(text: &'a str) -> Result<AstValue<'a>> {
    let result = parse_to_ast(text, &Default::default(), &strict_parse_options())
        .map_err(|err| CoreError::InvalidConfig(format!("configuração JSONC inválida: {err}")))?;
    let value = result
        .value
        .ok_or_else(|| CoreError::InvalidConfig("configuração JSONC vazia".into()))?;
    if value.as_object().is_none() {
        return Err(CoreError::InvalidConfig(
            "a raiz da configuração deve ser um objeto JSON".into(),
        ));
    }
    Ok(value)
}

fn ast_get<'a>(root: &'a AstValue<'a>, segments: &[String]) -> Option<&'a AstValue<'a>> {
    let mut current = root;
    for segment in segments {
        let object = current.as_object()?;
        let prop = object
            .properties
            .iter()
            .find(|prop| prop.name.as_str() == segment.as_str())?;
        current = &prop.value;
    }
    Some(current)
}

fn ast_to_json(value: &AstValue<'_>) -> Result<Value> {
    match value {
        AstValue::StringLit(lit) => Ok(Value::String(lit.value.as_ref().to_string())),
        AstValue::NumberLit(lit) => serde_json::from_str::<Value>(lit.value).map_err(|_| {
            CoreError::InvalidConfig(format!("número inválido na configuração: {}", lit.value))
        }),
        AstValue::BooleanLit(lit) => Ok(Value::Bool(lit.value)),
        AstValue::NullKeyword(_) => Ok(Value::Null),
        AstValue::Array(array) => {
            let mut items = Vec::with_capacity(array.elements.len());
            for item in &array.elements {
                items.push(ast_to_json(item)?);
            }
            Ok(Value::Array(items))
        }
        AstValue::Object(object) => {
            let mut map = Map::new();
            for prop in &object.properties {
                map.insert(prop.name.as_str().to_string(), ast_to_json(&prop.value)?);
            }
            Ok(Value::Object(map))
        }
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

fn sort_json(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut sorted = Map::new();
            for key in keys {
                sorted.insert(key.clone(), sort_json(&map[key]));
            }
            Value::Object(sorted)
        }
        Value::Array(items) => Value::Array(items.iter().map(sort_json).collect()),
        other => other.clone(),
    }
}

fn canonical_json(value: &Value) -> String {
    serde_json::to_string(&sort_json(value)).unwrap_or_default()
}

fn json_equal(a: &Value, b: &Value) -> bool {
    canonical_json(a) == canonical_json(b)
}

fn fingerprint_json(value: &Value) -> String {
    sha256_hex(canonical_json(value).as_bytes())
}

// --- edição cirúrgica sobre o texto ---

fn detect_newline(text: &str) -> &'static str {
    if text.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

fn detect_indent_unit(text: &str) -> String {
    for line in text.lines() {
        let trimmed = line.trim_start_matches([' ', '\t']);
        if trimmed.starts_with('"') {
            let indent = &line[..line.len() - trimmed.len()];
            if !indent.is_empty() {
                return indent.to_string();
            }
        }
    }
    "  ".to_string()
}

fn line_start_at(text: &str, pos: usize) -> usize {
    text[..pos].rfind('\n').map(|idx| idx + 1).unwrap_or(0)
}

fn line_indent_at(text: &str, pos: usize) -> String {
    let start = line_start_at(text, pos);
    let rest = &text[start..];
    rest[..rest.len() - rest.trim_start_matches([' ', '\t']).len()].to_string()
}

fn render_json(
    value: &Value,
    base_indent: &str,
    indent_unit: &str,
    newline: &str,
) -> Result<String> {
    match value {
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {
            serde_json::to_string(value).map_err(CoreError::from)
        }
        Value::Object(map) => {
            if map.is_empty() {
                return Ok("{}".to_string());
            }
            let inner_indent = format!("{base_indent}{indent_unit}");
            let mut out = String::from("{");
            out.push_str(newline);
            for (index, (key, child)) in map.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                    out.push_str(newline);
                }
                out.push_str(&inner_indent);
                out.push_str(&serde_json::to_string(key).map_err(CoreError::from)?);
                out.push_str(": ");
                out.push_str(&render_json(child, &inner_indent, indent_unit, newline)?);
            }
            out.push_str(newline);
            out.push_str(base_indent);
            out.push('}');
            Ok(out)
        }
        Value::Array(items) => {
            if items.is_empty() {
                return Ok("[]".to_string());
            }
            let all_primitive = items.iter().all(|item| {
                matches!(
                    item,
                    Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_)
                )
            });
            if all_primitive {
                let mut parts = Vec::with_capacity(items.len());
                for item in items {
                    parts.push(serde_json::to_string(item).map_err(CoreError::from)?);
                }
                let inline = format!("[{}]", parts.join(", "));
                if inline.chars().count() <= 80 {
                    return Ok(inline);
                }
            }
            let inner_indent = format!("{base_indent}{indent_unit}");
            let mut out = String::from("[");
            out.push_str(newline);
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                    out.push_str(newline);
                }
                out.push_str(&inner_indent);
                out.push_str(&render_json(item, &inner_indent, indent_unit, newline)?);
            }
            out.push_str(newline);
            out.push_str(base_indent);
            out.push(']');
            Ok(out)
        }
    }
}

fn apply_edits(text: &str, mut edits: Vec<(usize, usize, String)>) -> String {
    edits.sort_by_key(|(start, end, _)| (*start, *end));
    let mut out = String::with_capacity(text.len() + 128);
    let mut cursor = 0usize;
    for (start, end, replacement) in edits {
        if start < cursor {
            continue;
        }
        out.push_str(&text[cursor..start]);
        out.push_str(&replacement);
        cursor = end;
    }
    out.push_str(&text[cursor..]);
    out
}

fn is_horizontal_ws(text: &str) -> bool {
    text.chars().all(|c| c == ' ' || c == '\t' || c == '\r')
}

fn find_next_comma(text: &str, start: usize, end: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = start;
    while i < end {
        if bytes[i] == b',' {
            return Some(i);
        }
        if bytes[i] == b'/' && i + 1 < end {
            if bytes[i + 1] == b'/' {
                i += 2;
                while i < end && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            if bytes[i + 1] == b'*' {
                i += 2;
                while i + 1 < end && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                i = (i + 2).min(end);
                continue;
            }
        }
        i += 1;
    }
    None
}

fn object_indent(obj_text: &str, obj: &AstObject<'_>, indent_hint: &str) -> String {
    if obj.range.start == 0 {
        indent_hint.to_string()
    } else {
        line_indent_at(obj_text, obj.range.start)
    }
}

fn prop_indent_in(
    obj_text: &str,
    obj: &AstObject<'_>,
    prop: &ObjectProp<'_>,
    indent_hint: &str,
    indent_unit: &str,
) -> String {
    let prop_start = prop.range().start;
    let line_start = line_start_at(obj_text, prop_start);
    if line_start > obj.range.start
        && obj_text[line_start..prop_start]
            .chars()
            .all(|c| c == ' ' || c == '\t')
    {
        obj_text[line_start..prop_start].to_string()
    } else {
        format!("{indent_hint}{indent_unit}")
    }
}

fn jsonc_set(text: &str, segments: &[String], value: &Value) -> Result<String> {
    let root = parse_root(text)?;
    let range = root.range();
    let root_indent = line_indent_at(text, range.start);
    let indent_unit = detect_indent_unit(text);
    let newline = detect_newline(text);
    let edited = set_object_text(
        &text[range.start..range.end],
        segments,
        value,
        &root_indent,
        &indent_unit,
        newline,
    )?;
    let result = format!("{}{}{}", &text[..range.start], edited, &text[range.end..]);
    let reparsed = parse_root(&result)?;
    let got = ast_get(&reparsed, segments)
        .ok_or_else(|| CoreError::Internal("falha ao inserir entrada no config".into()))?;
    let got_json = ast_to_json(got)?;
    if !json_equal(&got_json, value) {
        return Err(CoreError::Internal(
            "verificação da edição JSONC falhou".into(),
        ));
    }
    Ok(result)
}

fn set_object_text(
    obj_text: &str,
    segments: &[String],
    value: &Value,
    indent_hint: &str,
    indent_unit: &str,
    newline: &str,
) -> Result<String> {
    let parsed = parse_root(obj_text)?;
    let obj = parsed
        .as_object()
        .ok_or_else(|| CoreError::InvalidConfig("objeto JSONC esperado".into()))?;
    let key = segments
        .first()
        .ok_or_else(|| CoreError::Internal("caminho JSONC vazio".into()))?;

    if let Some(prop) = obj
        .properties
        .iter()
        .find(|prop| prop.name.as_str() == key.as_str())
    {
        let prop_indent = prop_indent_in(obj_text, obj, prop, indent_hint, indent_unit);
        if segments.len() == 1 {
            let value_range = prop.value.range();
            let prop_line = line_start_at(obj_text, prop.range().start);
            let value_line = line_start_at(obj_text, value_range.start);
            let base_indent = if value_line > prop_line {
                line_indent_at(obj_text, value_range.start)
            } else {
                prop_indent
            };
            let rendered = render_json(value, &base_indent, indent_unit, newline)?;
            return Ok(format!(
                "{}{}{}",
                &obj_text[..value_range.start],
                rendered,
                &obj_text[value_range.end..]
            ));
        }
        let child = match &prop.value {
            AstValue::Object(child) => child,
            _ => {
                return Err(CoreError::InvalidConfig(format!(
                    "configuração inválida: a chave {key:?} deveria conter um objeto"
                )));
            }
        };
        let child_range = child.range;
        let value_line = line_start_at(obj_text, child_range.start);
        let prop_line = line_start_at(obj_text, prop.range().start);
        let child_hint = if value_line > prop_line {
            line_indent_at(obj_text, child_range.start)
        } else {
            prop_indent
        };
        let edited_child = set_object_text(
            &obj_text[child_range.start..child_range.end],
            &segments[1..],
            value,
            &child_hint,
            indent_unit,
            newline,
        )?;
        return Ok(format!(
            "{}{}{}",
            &obj_text[..child_range.start],
            edited_child,
            &obj_text[child_range.end..]
        ));
    }

    let mut nested = value.clone();
    for segment in segments.iter().skip(1).rev() {
        let mut map = Map::new();
        map.insert(segment.clone(), nested);
        nested = Value::Object(map);
    }
    let obj_indent = object_indent(obj_text, obj, indent_hint);
    insert_property(
        obj_text,
        obj,
        key,
        &nested,
        &obj_indent,
        indent_unit,
        newline,
    )
}

#[allow(clippy::too_many_arguments)]
fn insert_property(
    obj_text: &str,
    obj: &AstObject<'_>,
    key: &str,
    value: &Value,
    obj_indent: &str,
    indent_unit: &str,
    newline: &str,
) -> Result<String> {
    let prop_indent = if let Some(first) = obj.properties.first() {
        prop_indent_in(obj_text, obj, first, obj_indent, indent_unit)
    } else {
        format!("{obj_indent}{indent_unit}")
    };
    let rendered_value = render_json(value, &prop_indent, indent_unit, newline)?;
    let key_literal = serde_json::to_string(key).map_err(CoreError::from)?;
    let entry = format!("{prop_indent}{key_literal}: {rendered_value}");

    let close = obj.range.end - 1;
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    if let Some(last) = obj.properties.last() {
        let after_last = last.range().end;
        if find_next_comma(obj_text, after_last, close).is_none() {
            edits.push((after_last, after_last, ",".to_string()));
        }
    }

    let mut inserted_on_close_line = false;
    if let Some(rel_newline) = obj_text[..close].rfind('\n') {
        let line_start = rel_newline + 1;
        if line_start > obj.range.start + 1
            && obj_text[line_start..close]
                .chars()
                .all(|c| c == ' ' || c == '\t')
        {
            edits.push((line_start, line_start, format!("{entry}{newline}")));
            inserted_on_close_line = true;
        }
    }
    if !inserted_on_close_line {
        edits.push((
            close,
            close,
            format!("{newline}{entry}{newline}{obj_indent}"),
        ));
    }
    Ok(apply_edits(obj_text, edits))
}

fn jsonc_remove(text: &str, segments: &[String]) -> Result<(String, bool)> {
    let root = parse_root(text)?;
    let range = root.range();
    let indent_unit = detect_indent_unit(text);
    let newline = detect_newline(text);
    let (edited, removed) = remove_object_text(
        &text[range.start..range.end],
        segments,
        &indent_unit,
        newline,
    )?;
    if !removed {
        return Ok((text.to_string(), false));
    }
    let result = format!("{}{}{}", &text[..range.start], edited, &text[range.end..]);
    parse_root(&result)?;
    Ok((result, true))
}

fn remove_object_text(
    obj_text: &str,
    segments: &[String],
    indent_unit: &str,
    newline: &str,
) -> Result<(String, bool)> {
    let parsed = parse_root(obj_text)?;
    let obj = parsed
        .as_object()
        .ok_or_else(|| CoreError::InvalidConfig("objeto JSONC esperado".into()))?;
    let Some(key) = segments.first() else {
        return Err(CoreError::Internal("caminho JSONC vazio".into()));
    };
    let Some(index) = obj
        .properties
        .iter()
        .position(|prop| prop.name.as_str() == key.as_str())
    else {
        return Ok((obj_text.to_string(), false));
    };
    let prop = &obj.properties[index];

    if segments.len() > 1 {
        let Some(child) = prop.value.as_object() else {
            return Ok((obj_text.to_string(), false));
        };
        let child_range = child.range;
        let (edited_child, removed) = remove_object_text(
            &obj_text[child_range.start..child_range.end],
            &segments[1..],
            indent_unit,
            newline,
        )?;
        if !removed {
            return Ok((obj_text.to_string(), false));
        }
        let result = format!(
            "{}{}{}",
            &obj_text[..child_range.start],
            edited_child,
            &obj_text[child_range.end..]
        );
        return Ok((result, true));
    }

    let _ = (indent_unit, newline);
    let close = obj.range.end - 1;
    let prop_range = prop.range();
    let next_bound = obj
        .properties
        .get(index + 1)
        .map(|next| next.range().start)
        .unwrap_or(close);
    let comma_after = find_next_comma(obj_text, prop.value.range().end, next_bound);
    let mut edits: Vec<(usize, usize, String)> = Vec::new();

    let line_start = line_start_at(obj_text, prop_range.start);
    let line_prefix = &obj_text[line_start..prop_range.start];
    let (line_end_excl, line_full_end) = match obj_text[prop_range.end..].find('\n') {
        Some(offset) => {
            let end_excl = prop_range.end + offset;
            (end_excl, end_excl + 1)
        }
        None => (obj_text.len(), obj_text.len()),
    };

    if let Some(comma_pos) = comma_after {
        let between = &obj_text[prop_range.end..comma_pos];
        let tail = &obj_text[comma_pos + 1..line_end_excl];
        if is_horizontal_ws(line_prefix) && is_horizontal_ws(between) && is_horizontal_ws(tail) {
            edits.push((line_start, line_full_end, String::new()));
        } else {
            edits.push((prop_range.start, prop_range.end, String::new()));
            edits.push((comma_pos, comma_pos + 1, String::new()));
        }
    } else {
        if index > 0 {
            let prev = &obj.properties[index - 1];
            if let Some(comma_pos) =
                find_next_comma(obj_text, prev.value.range().end, prop_range.start)
            {
                edits.push((comma_pos, comma_pos + 1, String::new()));
            }
        }
        let tail = &obj_text[prop_range.end..line_end_excl];
        if line_start > obj.range.start && is_horizontal_ws(line_prefix) && is_horizontal_ws(tail) {
            edits.push((line_start, line_full_end, String::new()));
        } else {
            edits.push((prop_range.start, prop_range.end, String::new()));
        }
    }

    Ok((apply_edits(obj_text, edits), true))
}
