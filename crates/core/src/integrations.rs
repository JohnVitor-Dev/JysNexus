//! Integrações com agentes: MCP (merge seguro JSON/JSONC) e skills (link/junction ou cópia).
//! Contrato: `docs/arquitetura.md` §6.

use crate::error::{CoreError, Result};
use crate::jsonc::{
    ast_get, ast_to_json, fingerprint_json, json_equal, jsonc_remove, jsonc_set, parse_root,
    sha256_hex,
};
use crate::model::{
    ActivationState, ActivationStatus, Agent, IntegrationKind, IntegrationRecord, Tool,
    ToolActivationSummary, ToolType,
};
use crate::paths::atomic_write_file;
use crate::state::{now_timestamp, Store};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

// Candidatos de configuração do OpenCode, em ordem de prioridade.
const OPENCODE_CONFIG_CANDIDATES: [[&str; 2]; 4] = [
    [".opencode", "opencode.jsonc"],
    [".opencode", "opencode.json"],
    ["", "opencode.jsonc"],
    ["", "opencode.json"],
];

// ---------------------------------------------------------------------------
// API pública
// ---------------------------------------------------------------------------

/// Lista o estado das combinações agente × recurso (`Agent::ALL.len() * IntegrationKind::ALL.len()`)
/// para a ferramenta.
///
/// Sempre retorna todas as combinações na ordem `Agent::ALL` × `IntegrationKind::ALL`.
/// Configurações malformadas resultam em `ActivationState::Error` (nunca em pânico).
pub fn list_activations(
    store: &Store,
    workspace_dir: &Path,
    tool: &Tool,
) -> Result<Vec<ActivationStatus>> {
    let workspace = workspace_root(workspace_dir);
    let mut out = Vec::with_capacity(Agent::ALL.len() * IntegrationKind::ALL.len());
    for agent in Agent::ALL {
        for kind in IntegrationKind::ALL {
            let ctx = build_context(&workspace, tool, agent, kind);
            out.push(status_from_context(store, &ctx, tool)?);
        }
    }
    Ok(out)
}

/// Lista o resumo global de ativações para todas as ferramentas com capacidade MCP/Skill
/// ou registros no ledger (incluindo registros órfãos cujo `tool_id` não está mais no catálogo).
pub fn list_all_activations(
    store: &Store,
    workspace_dir: &Path,
    tools: &[Tool],
) -> Result<Vec<ToolActivationSummary>> {
    let ledger = store.list_integrations()?;
    let mut ledger_by_tool: BTreeMap<String, Vec<IntegrationRecord>> = BTreeMap::new();
    for rec in ledger {
        ledger_by_tool
            .entry(rec.tool_id.clone())
            .or_default()
            .push(rec);
    }

    let mut seen_ids = BTreeSet::new();
    let mut out = Vec::new();
    for tool in tools {
        seen_ids.insert(tool.id.clone());
        let has_capability = mcp_config_object(tool).is_some() || tool_supports_skill(tool);
        let has_ledger = ledger_by_tool.contains_key(&tool.id);
        if !has_capability && !has_ledger {
            continue;
        }
        let activations = list_activations(store, workspace_dir, tool)?;
        out.push(ToolActivationSummary {
            tool_id: tool.id.clone(),
            tool_name: tool.name.clone(),
            tool_type: tool.tool_type,
            in_catalog: true,
            activations,
        });
    }

    for (orphan_id, recs) in ledger_by_tool {
        if seen_ids.contains(&orphan_id) {
            continue;
        }
        let activations = recs
            .into_iter()
            .map(|rec| ActivationStatus {
                agent: rec.agent,
                kind: rec.kind,
                state: ActivationState::Modified,
                available: false,
                message: Some(
                    "ferramenta ausente do catálogo (registro órfão no ledger)".into(),
                ),
                target_path: Some(rec.target_path),
                entry_key: Some(rec.entry_key),
                snippet: None,
            })
            .collect();
        out.push(ToolActivationSummary {
            tool_id: orphan_id.clone(),
            tool_name: orphan_id,
            tool_type: ToolType::Other,
            in_catalog: false,
            activations,
        });
    }

    out.sort_by(|a, b| a.tool_id.cmp(&b.tool_id));
    Ok(out)
}

fn mcp_unsupported_message(agent: Agent) -> Option<&'static str> {
    match agent {
        Agent::Claude => Some(
            "Claude Code compartilha .mcp.json, já gerenciado pela integração Copilot/workspace",
        ),
        Agent::Agents => Some("O diretório .agents suporta apenas integração de skills"),
        Agent::Opencode | Agent::Copilot | Agent::Cursor => None,
    }
}

/// Aplica a configuração MCP de `actions.mcp.config` no arquivo do agente com merge seguro.
/// Nunca sobrescreve entrada que não pertença ao JysNexus ou que tenha sido modificada.
pub fn apply_mcp_config(
    store: &Store,
    workspace_dir: &Path,
    tool: &Tool,
    agent: Agent,
) -> Result<ActivationStatus> {
    if let Some(msg) = mcp_unsupported_message(agent) {
        return Err(CoreError::ActivationNotAllowed(msg.to_string()));
    }
    let desired = mcp_config_object(tool).ok_or_else(|| {
        CoreError::ActivationNotAllowed(format!(
            "a ferramenta {} não declara actions.mcp.config como objeto JSON",
            tool.id
        ))
    })?;
    let workspace = workspace_root(workspace_dir);
    let (path, entry_key, segments) = mcp_config_location(&workspace, agent, tool)
        .ok_or_else(|| CoreError::ActivationNotAllowed("agente não suporta MCP".into()))?;
    enable_mcp(store, tool, agent, &path, &entry_key, &segments, desired)?;
    let ctx = build_context(&workspace, tool, agent, IntegrationKind::Mcp);
    status_from_context(store, &ctx, tool)
}

/// Remove a configuração MCP do agente somente se o ledger comprovar que é nossa.
pub fn remove_mcp_config(
    store: &Store,
    workspace_dir: &Path,
    tool: &Tool,
    agent: Agent,
) -> Result<ActivationStatus> {
    if let Some(msg) = mcp_unsupported_message(agent) {
        return Err(CoreError::ActivationNotAllowed(msg.to_string()));
    }
    let workspace = workspace_root(workspace_dir);
    let (path, entry_key, segments) = mcp_config_location(&workspace, agent, tool)
        .ok_or_else(|| CoreError::ActivationNotAllowed("agente não suporta MCP".into()))?;
    disable_mcp(store, tool, agent, &path, &entry_key, &segments)?;
    let ctx = build_context(&workspace, tool, agent, IntegrationKind::Mcp);
    status_from_context(store, &ctx, tool)
}

/// Instala a skill como link (symlink no Unix / junction no Windows) na pasta do agente.
/// Nunca sobrescreve caminho existente alheio e registra propriedade no ledger.
pub fn install_skill(
    store: &Store,
    workspace_dir: &Path,
    tool: &Tool,
    agent: Agent,
) -> Result<ActivationStatus> {
    if !tool_supports_skill(tool) {
        return Err(CoreError::ActivationNotAllowed(format!(
            "a ferramenta {} não é uma skill nem declara actions.skill",
            tool.id
        )));
    }
    let target_dir = skill_target_dir(tool).map_err(CoreError::ActivationNotAllowed)?;
    let desired_fp = fingerprint_path(&target_dir);
    let workspace = workspace_root(workspace_dir);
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
    let ctx = build_context(&workspace, tool, agent, IntegrationKind::Skill);
    status_from_context(store, &ctx, tool)
}

/// Copia recursivamente os arquivos de `tool.dir` para `target_dir/<id>`, ignorando `.git`.
///
/// Recusa com `IntegrationConflict` se o destino já existir, sem nunca sobrescrever nada alheio.
/// Retorna o caminho final criado.
pub fn copy_skill(tool: &Tool, target_dir: &Path) -> Result<String> {
    if !tool_supports_skill(tool) {
        return Err(CoreError::ActivationNotAllowed(format!(
            "a ferramenta {} não é uma skill nem declara actions.skill",
            tool.id
        )));
    }
    if !tool.dir.is_dir() {
        return Err(CoreError::ActivationNotAllowed(format!(
            "pasta da ferramenta {} não encontrada: {}",
            tool.id,
            tool.dir.display()
        )));
    }
    let dest = target_dir.join(&tool.id);
    if is_path_within(&dest, &tool.dir) {
        return Err(CoreError::InvalidArgs(format!(
            "o destino {} não pode ficar dentro da própria pasta da skill ({})",
            dest.display(),
            tool.dir.display()
        )));
    }
    if dest.exists() || fs::symlink_metadata(&dest).is_ok() {
        return Err(CoreError::IntegrationConflict(format!(
            "o destino {} já existe; nada foi sobrescrito",
            dest.display()
        )));
    }
    fs::create_dir_all(target_dir)?;
    if let Err(err) = copy_dir_recursive(&tool.dir, &dest) {
        let _ = fs::remove_dir_all(&dest);
        return Err(err);
    }
    Ok(dest.to_string_lossy().into_owned())
}

fn is_path_within(candidate: &Path, base: &Path) -> bool {
    let base_canon = dunce::canonicalize(base).unwrap_or_else(|_| base.to_path_buf());
    let mut existing = candidate;
    let mut suffix: Vec<std::ffi::OsString> = Vec::new();
    while !existing.exists() {
        let Some(name) = existing.file_name() else {
            break;
        };
        suffix.push(name.to_os_string());
        let Some(parent) = existing.parent() else {
            break;
        };
        existing = parent;
    }
    let mut resolved = dunce::canonicalize(existing).unwrap_or_else(|_| existing.to_path_buf());
    for part in suffix.into_iter().rev() {
        resolved.push(part);
    }
    resolved == base_canon || resolved.starts_with(&base_canon)
}

/// Remove o link/junction da skill somente se o ledger comprovar que foi criado pelo JysNexus.
pub fn remove_skill(
    store: &Store,
    workspace_dir: &Path,
    tool: &Tool,
    agent: Agent,
) -> Result<ActivationStatus> {
    let workspace = workspace_root(workspace_dir);
    let (link_path, target_path, rel_key) = skill_location(&workspace, agent, tool);
    disable_skill(store, tool, agent, &link_path, &target_path, &rel_key)?;
    let ctx = build_context(&workspace, tool, agent, IntegrationKind::Skill);
    status_from_context(store, &ctx, tool)
}

/// Remove uma integração órfã (ferramenta já removida do catálogo) usando o registro exato
/// do ledger SQLite, preservando todas as garantias de segurança (fingerprint e rollback).
pub fn remove_orphan_integration(
    store: &Store,
    tool_id: &str,
    agent: Agent,
    kind: IntegrationKind,
    target_path: &str,
) -> Result<()> {
    let Some(record) = store.get_integration_for_target(agent, kind, tool_id, target_path)? else {
        return Err(CoreError::IntegrationConflict(format!(
            "registro órfão não encontrado no ledger para {tool_id} em {target_path}"
        )));
    };
    let path = PathBuf::from(&record.target_path);

    match kind {
        IntegrationKind::Mcp => {
            let segments = mcp_segments_from_entry_key(agent, &record.entry_key).ok_or_else(|| {
                CoreError::IntegrationConflict(format!(
                    "chave de entrada MCP inválida no ledger: {:?}",
                    record.entry_key
                ))
            })?;
            let Some(file) = read_config_file(&path)? else {
                store.delete_integration_for_target(agent, kind, tool_id, &record.target_path)?;
                return Ok(());
            };
            let original_text = file.text.clone();
            let root = parse_root(&original_text)?;
            let Some(current_ast) = ast_get(&root, &segments) else {
                store.delete_integration_for_target(agent, kind, tool_id, &record.target_path)?;
                return Ok(());
            };
            let current = ast_to_json(current_ast)?;
            let current_fp = fingerprint_json(&current);
            if record.installed_fingerprint != current_fp {
                return Err(CoreError::IntegrationConflict(format!(
                    "a entrada {:?} em {} foi modificada após a instalação; nada foi alterado",
                    record.entry_key,
                    path.display()
                )));
            }
            let (edited, removed) = jsonc_remove(&original_text, &segments)?;
            if removed {
                write_config_file(&path, &edited, file.bom, file.unix_mode)?;
            }
            if let Err(err) =
                store.delete_integration_for_target(agent, kind, tool_id, &record.target_path)
            {
                if removed {
                    let _ = write_config_file(&path, &original_text, file.bom, file.unix_mode);
                }
                return Err(err);
            }
            Ok(())
        }
        IntegrationKind::Skill => match inspect_link(&path)? {
            LinkInspect::Missing => {
                store.delete_integration_for_target(agent, kind, tool_id, &record.target_path)?;
                Ok(())
            }
            LinkInspect::Link {
                target,
                fingerprint,
            } => {
                if record.installed_fingerprint != fingerprint {
                    return Err(CoreError::IntegrationConflict(format!(
                        "o link {} foi modificado após a instalação; nada foi alterado",
                        path.display()
                    )));
                }
                remove_dir_link(&path)?;
                if let Err(err) =
                    store.delete_integration_for_target(agent, kind, tool_id, &record.target_path)
                {
                    let _ = create_dir_link(&target, &path);
                    return Err(err);
                }
                Ok(())
            }
            LinkInspect::Other => Err(CoreError::IntegrationConflict(format!(
                "o caminho {} não é um link criado pelo JysNexus; nada foi alterado",
                path.display()
            ))),
        },
    }
}

fn mcp_segments_from_entry_key(agent: Agent, entry_key: &str) -> Option<Vec<String>> {
    match agent {
        Agent::Opencode => entry_key
            .strip_prefix("mcp.servers.")
            .filter(|name| !name.is_empty())
            .map(|name| vec!["mcp".to_string(), "servers".to_string(), name.to_string()]),
        Agent::Copilot | Agent::Cursor => entry_key
            .strip_prefix("mcpServers.")
            .filter(|name| !name.is_empty())
            .map(|name| vec!["mcpServers".to_string(), name.to_string()]),
        Agent::Claude | Agent::Agents => None,
    }
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == ".git" {
            continue;
        }
        let src_path = entry.path();
        let dst_path = dst.join(&name);
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else if file_type.is_file() {
            fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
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

fn mcp_server_name(tool: &Tool) -> String {
    tool.actions
        .mcp
        .as_ref()
        .and_then(|mcp| mcp.server_name.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| tool.id.clone())
}

fn mcp_config_object(tool: &Tool) -> Option<&Value> {
    tool.actions
        .mcp
        .as_ref()
        .and_then(|mcp| mcp.config.as_ref())
        .filter(|val| val.is_object())
}

fn mcp_snippet(tool: &Tool, agent: Agent) -> Option<String> {
    let config = mcp_config_object(tool)?;
    let name = mcp_server_name(tool);
    let wrapper = match agent {
        Agent::Opencode => serde_json::json!({
            "mcp": {
                "servers": {
                    name: config
                }
            }
        }),
        Agent::Copilot | Agent::Cursor => serde_json::json!({
            "mcpServers": {
                name: config
            }
        }),
        Agent::Claude | Agent::Agents => return None,
    };
    serde_json::to_string_pretty(&wrapper).ok()
}

fn tool_supports_skill(tool: &Tool) -> bool {
    tool.tool_type == ToolType::Skill || tool.actions.skill.is_some()
}

/// Devolve `Some((caminho do config, entry_key, segmentos até a entrada))`,
/// ou `None` para agentes que não gerenciam arquivo MCP próprio no workspace.
fn mcp_config_location(
    workspace: &Path,
    agent: Agent,
    tool: &Tool,
) -> Option<(PathBuf, String, Vec<String>)> {
    let name = mcp_server_name(tool);
    match agent {
        Agent::Opencode => {
            let path = opencode_config_path(workspace);
            let entry_key = format!("mcp.servers.{name}");
            let segments = vec!["mcp".to_string(), "servers".to_string(), name];
            Some((path, entry_key, segments))
        }
        Agent::Copilot => {
            let path = workspace.join(".mcp.json");
            let entry_key = format!("mcpServers.{name}");
            let segments = vec!["mcpServers".to_string(), name];
            Some((path, entry_key, segments))
        }
        Agent::Cursor => {
            let path = workspace.join(".cursor").join("mcp.json");
            let entry_key = format!("mcpServers.{name}");
            let segments = vec!["mcpServers".to_string(), name];
            Some((path, entry_key, segments))
        }
        Agent::Claude | Agent::Agents => None,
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
        Agent::Cursor => (
            format!(".cursor/skills/{}", tool.id),
            workspace.join(".cursor").join("skills").join(&tool.id),
        ),
        Agent::Claude => (
            format!(".claude/skills/{}", tool.id),
            workspace.join(".claude").join("skills").join(&tool.id),
        ),
        Agent::Agents => (
            format!(".agents/skills/{}", tool.id),
            workspace.join(".agents").join("skills").join(&tool.id),
        ),
    };
    let target_path = path_string(&link);
    (link, target_path, rel_key)
}

struct Context {
    agent: Agent,
    kind: IntegrationKind,
    target_path: Option<String>,
    entry_key: Option<String>,
    snippet: Option<String>,
    desired_mcp: Option<Value>,
    desired_skill_fp: Option<String>,
    link_path: Option<PathBuf>,
    config_segments: Vec<String>,
    available: bool,
    precondition_error: Option<String>,
    precondition_state: ActivationState,
}

fn build_context(workspace: &Path, tool: &Tool, agent: Agent, kind: IntegrationKind) -> Context {
    match kind {
        IntegrationKind::Mcp => {
            if let Some(unsupported_msg) = mcp_unsupported_message(agent) {
                return Context {
                    agent,
                    kind,
                    target_path: None,
                    entry_key: None,
                    snippet: None,
                    desired_mcp: None,
                    desired_skill_fp: None,
                    link_path: None,
                    config_segments: Vec::new(),
                    available: false,
                    precondition_error: Some(unsupported_msg.to_string()),
                    precondition_state: ActivationState::Inactive,
                };
            }
            let (path, entry_key, config_segments) = mcp_config_location(workspace, agent, tool)
                .expect("agente com suporte MCP deve ter localização");
            let mut ctx = Context {
                agent,
                kind,
                target_path: Some(path_string(&path)),
                entry_key: Some(entry_key),
                snippet: mcp_snippet(tool, agent),
                desired_mcp: None,
                desired_skill_fp: None,
                link_path: None,
                config_segments,
                available: false,
                precondition_error: None,
                precondition_state: ActivationState::Inactive,
            };
            match mcp_config_object(tool) {
                Some(config) => {
                    ctx.available = true;
                    ctx.desired_mcp = Some(config.clone());
                }
                None => {
                    ctx.precondition_error = Some(format!(
                        "a ferramenta {} não declara actions.mcp.config",
                        tool.id
                    ));
                }
            }
            ctx
        }
        IntegrationKind::Skill => {
            let (link_path, target_path, entry_key) = skill_location(workspace, agent, tool);
            let mut ctx = Context {
                agent,
                kind,
                target_path: Some(target_path),
                entry_key: Some(entry_key),
                snippet: None,
                desired_mcp: None,
                desired_skill_fp: None,
                link_path: Some(link_path),
                config_segments: Vec::new(),
                available: false,
                precondition_error: None,
                precondition_state: ActivationState::Inactive,
            };
            if !tool_supports_skill(tool) {
                ctx.precondition_error = Some(format!(
                    "a ferramenta {} não oferece skill",
                    tool.id
                ));
                return ctx;
            }
            match skill_target_dir(tool) {
                Ok(target_dir) => {
                    ctx.available = true;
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
    if !tool.dir.is_dir() {
        return Err(format!(
            "pasta da ferramenta {} não encontrada: {}",
            tool.id,
            tool.dir.display()
        ));
    }
    dunce::canonicalize(&tool.dir)
        .map_err(|err| format!("pasta da ferramenta {} inacessível: {err}", tool.id))
}

// ---------------------------------------------------------------------------
// Status (list_activations)
// ---------------------------------------------------------------------------

fn status_from_context(store: &Store, ctx: &Context, tool: &Tool) -> Result<ActivationStatus> {
    let mut status = ActivationStatus {
        agent: ctx.agent,
        kind: ctx.kind,
        state: ActivationState::Inactive,
        available: ctx.available,
        message: None,
        target_path: ctx.target_path.clone(),
        entry_key: ctx.entry_key.clone(),
        snippet: ctx.snippet.clone(),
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
    let (Some(target_path), Some(entry_key)) = (&ctx.target_path, &ctx.entry_key) else {
        return Ok(());
    };
    let path = PathBuf::from(target_path);
    let ledger =
        store.get_integration_for_target(ctx.agent, IntegrationKind::Mcp, &tool.id, target_path)?;
    let matching_ledger = ledger
        .as_ref()
        .filter(|rec| record_matches(rec, target_path, entry_key));

    let file = match read_config_file(&path) {
        Ok(Some(file)) => file,
        Ok(None) => {
            status.state = ActivationState::Inactive;
            if matching_ledger.is_some() {
                status.message = Some(
                    "configuração não existe mais; o ledger será limpo ao aplicar ou remover"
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
                "entrada ausente na configuração; o ledger será limpo ao aplicar ou remover".into(),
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
        status.message = Some("contexto MCP sem configuração".into());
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
                "entrada instalada pelo JysNexus está desatualizada em relação à ficha atual; aplique novamente para atualizar"
                    .into(),
            );
        }
        Some(_) => {
            status.state = ActivationState::Modified;
            status.message = Some(
                "entrada foi modificada após a instalação; remova ou resolva manualmente antes de aplicar"
                    .into(),
            );
        }
        None => {
            status.state = ActivationState::Conflict;
            status.message = Some(format!(
                "a entrada {:?} em {} já existe e não foi criada pelo JysNexus",
                entry_key,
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
    let (Some(target_path), Some(entry_key)) = (&ctx.target_path, &ctx.entry_key) else {
        return Ok(());
    };
    let ledger = store.get_integration_for_target(
        ctx.agent,
        IntegrationKind::Skill,
        &tool.id,
        target_path,
    )?;
    let matching_ledger = ledger
        .as_ref()
        .filter(|rec| record_matches(rec, target_path, entry_key));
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
                    Some("link ausente; o ledger será limpo ao instalar ou remover".into());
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
                            "link instalado pelo JysNexus aponta para destino diferente do atual; instale novamente para atualizar"
                                .into(),
                        );
                    }
                    Some(_) => {
                        status.state = ActivationState::Modified;
                        status.message = Some(
                            "link foi modificado após a instalação; resolva manualmente antes de remover"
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
    let ledger = store.get_integration_for_target(agent, IntegrationKind::Mcp, &tool.id, &target_path)?;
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
    let ledger = store.get_integration_for_target(agent, IntegrationKind::Mcp, &tool.id, &target_path)?;
    let ledger_matches = ledger
        .as_ref()
        .is_some_and(|rec| record_matches(rec, &target_path, entry_key));

    let Some(file) = read_config_file(path)? else {
        if ledger_matches {
            store.delete_integration_for_target(agent, IntegrationKind::Mcp, &tool.id, &target_path)?;
        }
        return Ok(());
    };
    let original_text = file.text.clone();
    let root = parse_root(&original_text)?;
    let Some(current_ast) = ast_get(&root, segments) else {
        if ledger_matches {
            store.delete_integration_for_target(agent, IntegrationKind::Mcp, &tool.id, &target_path)?;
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
    if let Err(err) =
        store.delete_integration_for_target(agent, IntegrationKind::Mcp, &tool.id, &target_path)
    {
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
    let ledger =
        store.get_integration_for_target(agent, IntegrationKind::Skill, &tool.id, target_path)?;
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
    let ledger =
        store.get_integration_for_target(agent, IntegrationKind::Skill, &tool.id, target_path)?;
    let matching = ledger
        .as_ref()
        .filter(|rec| record_matches(rec, target_path, rel_key));
    match inspect_link(link_path)? {
        LinkInspect::Missing => {
            if matching.is_some() {
                store.delete_integration_for_target(
                    agent,
                    IntegrationKind::Skill,
                    &tool.id,
                    target_path,
                )?;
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
            if let Err(err) = store.delete_integration_for_target(
                agent,
                IntegrationKind::Skill,
                &tool.id,
                target_path,
            ) {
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
    atomic_write_file(path, &bytes, unix_mode)
}
