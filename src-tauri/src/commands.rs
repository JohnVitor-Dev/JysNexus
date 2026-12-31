//! Comandos Tauri finos que expõem o contrato de `app/src/lib/api.ts`.

use crate::state::AppState;
use jysnexus_core::error::CoreError;
use jysnexus_core::model::{
    ActivationStatus, AddToolInput, Agent, FolderInspection, RecentTool, RunActionRequest,
    RunLogEntry, RunRecord, Tool, ToolCard, ToolDoc, ToolSnapshot,
};
use jysnexus_core::organization::{
    CollectionInput, OrganizationView, SearchHit, ToolOrgPatch, ToolPageInput, PREF_EDITOR_ARGV,
    PREF_TERMINAL_ARGV,
};
use std::collections::BTreeMap;
use std::path::Path;
use tauri::State;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

fn internal(task: &str, err: impl std::fmt::Display) -> CoreError {
    CoreError::Internal(format!("{task} falhou: {err}"))
}

#[tauri::command]
pub fn ping() -> &'static str {
    "pong"
}

// ---------------------------------------------------------------------------
// Catálogo
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn list_tools(state: State<'_, AppState>) -> Result<ToolSnapshot, CoreError> {
    let core = state.core().await?;
    core.list_tools().await
}

#[tauri::command]
pub async fn rescan_tools(state: State<'_, AppState>) -> Result<ToolSnapshot, CoreError> {
    let core = state.core().await?;
    core.rescan().await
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
pub async fn pick_folder(app: tauri::AppHandle) -> Result<Option<String>, CoreError> {
    tokio::task::spawn_blocking(move || {
        app.dialog()
            .file()
            .blocking_pick_folder()
            .map(|path| path.to_string())
    })
    .await
    .map_err(|err| internal("pick_folder", err))
}

#[tauri::command]
pub async fn inspect_folder(
    path: String,
    state: State<'_, AppState>,
) -> Result<FolderInspection, CoreError> {
    let core = state.core().await?;
    core.inspect_folder(Path::new(&path)).await
}

#[tauri::command]
pub async fn add_tool(
    input: AddToolInput,
    state: State<'_, AppState>,
) -> Result<Tool, CoreError> {
    let core = state.core().await?;
    core.add_tool(input).await
}

#[tauri::command]
pub async fn update_tool_card(
    tool_id: String,
    card: ToolCard,
    state: State<'_, AppState>,
) -> Result<Tool, CoreError> {
    let core = state.core().await?;
    core.update_tool_card(&tool_id, card).await
}

#[tauri::command]
pub async fn remove_tool(
    tool_id: String,
    state: State<'_, AppState>,
) -> Result<(), CoreError> {
    let core = state.core().await?;
    let _ = core.remove_tool(&tool_id).await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Ações e execução
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn open_tool_action(
    tool_id: String,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<(), CoreError> {
    let core = state.core().await?;
    let target =
        tokio::task::spawn_blocking(move || core.resolve_open_target(&tool_id))
            .await
            .map_err(|err| internal("open_tool_action", err))??;

    if target.starts_with("http://") || target.starts_with("https://") {
        app.opener()
            .open_url(target, None::<&str>)
            .map_err(|err| internal("open_tool_action", err))
    } else {
        app.opener()
            .open_path(target, None::<&str>)
            .map_err(|err| internal("open_tool_action", err))
    }
}

#[tauri::command]
pub async fn run_tool_action(
    request: RunActionRequest,
    state: State<'_, AppState>,
) -> Result<RunRecord, CoreError> {
    let core = state.core().await?;
    core.run_tool_action(request).await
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

// ---------------------------------------------------------------------------
// Integrações MCP e Skill
// ---------------------------------------------------------------------------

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
pub async fn apply_mcp_config(
    tool_id: String,
    agent: Agent,
    state: State<'_, AppState>,
) -> Result<ActivationStatus, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.apply_mcp_config(&tool_id, agent))
        .await
        .map_err(|err| internal("apply_mcp_config", err))?
}

#[tauri::command]
pub async fn remove_mcp_config(
    tool_id: String,
    agent: Agent,
    state: State<'_, AppState>,
) -> Result<ActivationStatus, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.remove_mcp_config(&tool_id, agent))
        .await
        .map_err(|err| internal("remove_mcp_config", err))?
}

#[tauri::command]
pub async fn install_skill(
    tool_id: String,
    agent: Agent,
    state: State<'_, AppState>,
) -> Result<ActivationStatus, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.install_skill(&tool_id, agent))
        .await
        .map_err(|err| internal("install_skill", err))?
}

#[tauri::command]
pub async fn copy_skill(
    tool_id: String,
    target_dir: String,
    state: State<'_, AppState>,
) -> Result<String, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.copy_skill(&tool_id, Path::new(&target_dir)))
        .await
        .map_err(|err| internal("copy_skill", err))?
}

#[tauri::command]
pub async fn remove_skill(
    tool_id: String,
    agent: Agent,
    state: State<'_, AppState>,
) -> Result<ActivationStatus, CoreError> {
    let core = state.core().await?;
    tokio::task::spawn_blocking(move || core.remove_skill(&tool_id, agent))
        .await
        .map_err(|err| internal("remove_skill", err))?
}

// ---------------------------------------------------------------------------
// Organização, busca, atalhos e preferências
// ---------------------------------------------------------------------------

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
    let _ = core.list_tools().await?;
    let dir = tokio::task::spawn_blocking(move || core.resolve_tool_dir(&tool_id))
        .await
        .map_err(|err| internal("open_tool_folder", err))??;
    app.opener()
        .open_path(dir.to_string_lossy().into_owned(), None::<&str>)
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
