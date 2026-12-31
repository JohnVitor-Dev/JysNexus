//! Comandos Tauri finos que expõem o contrato de `app/src/lib/api.ts`.

use crate::paths::AppPaths;
use crate::protocol::{app_url, Platform};
use crate::state::AppState;
use jysnexus_core::error::CoreError;
use jysnexus_core::model::{
    ActivationStatus, Agent, IntegrationKind, RunLogEntry, RunRecord, RunRequest, ScaffoldResult,
    ScaffoldSpec, StartRunOutcome, ToolDoc, ToolSnapshot,
};
use jysnexus_core::paths::safe_join_within;
use std::collections::BTreeMap;
use tauri::State;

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
