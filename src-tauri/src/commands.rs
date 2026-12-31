//! Comandos Tauri finos que expõem o contrato de `app/src/lib/api.ts`.

use crate::paths::AppPaths;
use crate::protocol::{app_url, Platform};
use crate::state::AppState;
use jysnexus_core::error::CoreError;
use jysnexus_core::model::{
    ActivationStatus, Agent, IntegrationKind, RecentTool, RunLogEntry, RunRecord, RunRequest,
    ScaffoldResult, ScaffoldSpec, StartRunOutcome, ToolDoc, ToolSnapshot,
};
use jysnexus_core::organization::{
    CollectionInput, OrganizationView, SearchHit, ToolOrgPatch, ToolPageInput, PREF_EDITOR_ARGV,
    PREF_TERMINAL_ARGV,
};
use jysnexus_core::paths::safe_join_within;
use std::collections::BTreeMap;
use tauri::State;
use tauri_plugin_opener::OpenerExt;

fn internal(task: &str, err: impl std::fmt::Display) -> CoreError {
    CoreError::Internal(format!("{task} falhou: {err}"))
}

#[tauri::command]
pub fn ping() -> &'static str {
    "pong"
}

#[tauri::command]
pub async fn list_tools(state: State<'_, AppState>) -> Result<ToolSnapshot, CoreError> {
    let core = state.core().await?;
    let snapshot = core.list_tools().await?;
    state.update_permissions(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub async fn rescan_tools(state: State<'_, AppState>) -> Result<ToolSnapshot, CoreError> {
    let core = state.core().await?;
    let snapshot = core.rescan().await?;
    state.update_permissions(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub async fn read_tool_doc(
    tool_id: String,
    state: State<'_, AppState>,
) -> Result<ToolDoc, CoreError> {
    let core = state.core().await?;
    core.read_doc(&tool_id).await
}

#[tauri::command]
pub async fn start_run(
    request: RunRequest,
    state: State<'_, AppState>,
) -> Result<StartRunOutcome, CoreError> {
    let core = state.core().await?;
    core.start_run(request).await
}

#[tauri::command]
pub async fn confirm_and_start_run(
    request: RunRequest,
    state: State<'_, AppState>,
) -> Result<RunRecord, CoreError> {
    let core = state.core().await?;
    core.confirm_and_start_run(request).await
}

#[tauri::command]
pub async fn stop_run(run_id: String, state: State<'_, AppState>) -> Result<RunRecord, CoreError> {
    let core = state.core().await?;
    core.stop_run(&run_id).await
}

#[tauri::command]
pub async fn get_run_logs(
    run_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<RunLogEntry>, CoreError> {
    let core = state.core().await?;
    core.get_run_logs(&run_id).await
}

#[tauri::command]
pub async fn get_latest_run(
    tool_id: String,
    state: State<'_, AppState>,
) -> Result<Option<RunRecord>, CoreError> {
    let core = state.core().await?;
    core.get_latest_run(&tool_id).await
}

#[tauri::command]
pub async fn list_activations(
    tool_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<ActivationStatus>, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.list_activations(&tool_id))
        .await
        .map_err(|err| internal("list_activations", err))?
}

#[tauri::command]
pub async fn set_activation(
    tool_id: String,
    agent: Agent,
    kind: IntegrationKind,
    enabled: bool,
    state: State<'_, AppState>,
) -> Result<ActivationStatus, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.set_activation(&tool_id, agent, kind, enabled))
        .await
        .map_err(|err| internal("set_activation", err))?
}

#[tauri::command]
pub async fn scaffold_tool(
    spec: ScaffoldSpec,
    state: State<'_, AppState>,
) -> Result<ScaffoldResult, CoreError> {
    let core = state.core().await?;
    core.scaffold_tool(spec).await
}

#[tauri::command]
pub async fn get_preferences(
    state: State<'_, AppState>,
) -> Result<BTreeMap<String, String>, CoreError> {
    let core = state.core().await?;
    core.get_preferences().await
}

#[tauri::command]
pub async fn set_preference(
    key: String,
    value: String,
    state: State<'_, AppState>,
) -> Result<(), CoreError> {
    if key.trim().is_empty() || key.chars().count() > 64 {
        return Err(CoreError::InvalidArgs(
            "chave de preferência inválida (1 a 64 caracteres)".to_string(),
        ));
    }
    let core = state.core().await?;
    core.set_preference(&key, &value).await
}

pub fn validate_app_entry(
    paths: &AppPaths,
    tool_id: &str,
    entry: &str,
    platform: Platform,
) -> Result<String, CoreError> {
    let tool_dir = paths.tools_dir.join(tool_id);
    if !tool_dir.is_dir() {
        return Err(CoreError::ToolNotFound(tool_id.to_string()));
    }
    let resolved = safe_join_within(&tool_dir, entry, false)?;
    if !resolved.is_file() {
        return Err(CoreError::InvalidArgs(format!(
            "entrada da tela não encontrada: {entry:?}"
        )));
    }
    app_url(platform, tool_id, entry)
}

#[tauri::command]
pub async fn get_app_url(tool_id: String, state: State<'_, AppState>) -> Result<String, CoreError> {
    let core = state.core().await?;
    let snapshot = core.list_tools().await?;
    let tool = snapshot
        .tools
        .iter()
        .find(|tool| tool.id == tool_id)
        .ok_or_else(|| CoreError::ToolNotFound(tool_id.clone()))?;
    let app = tool.interfaces.app.as_ref().ok_or_else(|| {
        CoreError::InvalidArgs(format!("a ferramenta {tool_id} não tem interface app"))
    })?;
    validate_app_entry(state.paths(), &tool_id, &app.entry, Platform::current())
}

// ---------------------------------------------------------------------------
// Organização do catálogo (Fase 4)
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn get_organization(state: State<'_, AppState>) -> Result<OrganizationView, CoreError> {
    let core = state.core().await?;
    // Garante que a primeira varredura terminou antes de classificar ferramentas vs. órfãos.
    let _ = core.list_tools().await?;
    tokio::task::spawn_blocking(move || core.organization())
        .await
        .map_err(|err| internal("get_organization", err))
}

#[tauri::command]
pub async fn update_tool_meta(
    tool_id: String,
    patch: ToolOrgPatch,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.update_tool_meta(&tool_id, &patch))
        .await
        .map_err(|err| internal("update_tool_meta", err))?
}

#[tauri::command]
pub async fn update_tool_page(
    tool_id: String,
    page: ToolPageInput,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.update_tool_page(&tool_id, &page))
        .await
        .map_err(|err| internal("update_tool_page", err))?
}

#[tauri::command]
pub async fn set_tool_relations(
    tool_id: String,
    uses: Vec<String>,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.set_tool_relations(&tool_id, &uses))
        .await
        .map_err(|err| internal("set_tool_relations", err))?
}

#[tauri::command]
pub async fn create_collection(
    input: CollectionInput,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.create_collection(&input))
        .await
        .map_err(|err| internal("create_collection", err))?
}

#[tauri::command]
pub async fn update_collection(
    collection_id: String,
    input: CollectionInput,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.update_collection(&collection_id, &input))
        .await
        .map_err(|err| internal("update_collection", err))?
}

#[tauri::command]
pub async fn delete_collection(
    collection_id: String,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.delete_collection(&collection_id))
        .await
        .map_err(|err| internal("delete_collection", err))?
}

#[tauri::command]
pub async fn relink_orphan(
    old_id: String,
    new_id: String,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.relink_orphan(&old_id, &new_id))
        .await
        .map_err(|err| internal("relink_orphan", err))?
}

#[tauri::command]
pub async fn delete_orphan(
    orphan_id: String,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.delete_orphan(&orphan_id))
        .await
        .map_err(|err| internal("delete_orphan", err))?
}

#[tauri::command]
pub async fn get_recent_tools(state: State<'_, AppState>) -> Result<Vec<RecentTool>, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.recent_tools())
        .await
        .map_err(|err| internal("get_recent_tools", err))?
}

#[tauri::command]
pub async fn mark_tool_opened(
    tool_id: String,
    state: State<'_, AppState>,
) -> Result<(), CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.mark_tool_opened(&tool_id))
        .await
        .map_err(|err| internal("mark_tool_opened", err))?
}

#[tauri::command]
pub async fn search_catalog(
    query: String,
    include_archived: bool,
    state: State<'_, AppState>,
) -> Result<Vec<SearchHit>, CoreError> {
    let core = state.core().await?;
    core.search_catalog(query, include_archived).await
}

async fn spawn_shortcut(
    state: &AppState,
    tool_id: String,
    preference_key: &'static str,
) -> Result<(), CoreError> {
    let core = state.core().await?;
    let resolved =
        tokio::task::spawn_blocking(move || core.resolve_shortcut(&tool_id, preference_key))
            .await
            .map_err(|err| internal("atalho", err))??;
    let mut command = std::process::Command::new(&resolved.program);
    command.args(&resolved.args).current_dir(&resolved.cwd);
    command
        .spawn()
        .map_err(|err| CoreError::Internal(format!("não foi possível abrir o atalho: {err}")))?;
    Ok(())
}

#[tauri::command]
pub async fn open_tool_folder(
    tool_id: String,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<(), CoreError> {
    let core = state.core().await?;
    let snapshot = core.list_tools().await?;
    let tool = snapshot
        .tools
        .iter()
        .find(|tool| tool.id == tool_id)
        .ok_or_else(|| CoreError::ToolNotFound(tool_id.clone()))?;
    let dir = tool.dir.to_string_lossy().to_string();
    app.opener()
        .open_path(dir, None::<&str>)
        .map_err(|err| CoreError::Internal(format!("não foi possível abrir a pasta: {err}")))
}

#[tauri::command]
pub async fn open_tool_editor(
    tool_id: String,
    state: State<'_, AppState>,
) -> Result<(), CoreError> {
    spawn_shortcut(&state, tool_id, PREF_EDITOR_ARGV).await
}

#[tauri::command]
pub async fn open_tool_terminal(
    tool_id: String,
    state: State<'_, AppState>,
) -> Result<(), CoreError> {
    spawn_shortcut(&state, tool_id, PREF_TERMINAL_ARGV).await
}
