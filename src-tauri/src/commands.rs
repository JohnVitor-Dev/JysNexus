//! Comandos Tauri finos que expõem o contrato de `app/src/lib/api.ts`.

use crate::state::AppState;
use jysnexus_core::error::CoreError;
use jysnexus_core::model::{
    ActivationStatus, AddToolInput, Agent, BackupImportMode, BackupImportResult, BackupSummary,
    BatchInspection, FolderInspection, InstallOfficialToolInput, IntegrationWorkspaceView,
    OfficialCatalogView, RecentTool, RemoveOrphanIntegrationInput, RunActionRequest, RunLogEntry,
    RunRecord, Tool, ToolActivationSummary, ToolCard, ToolDoc, ToolSnapshot,
};
use jysnexus_core::organization::{
    CollectionInput, OrganizationView, SearchHit, ToolOrgPatch, ToolPageInput,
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
    state.core().await?.list_tools().await
}

#[tauri::command]
pub async fn rescan_tools(state: State<'_, AppState>) -> Result<ToolSnapshot, CoreError> {
    state.core().await?.rescan().await
}

#[tauri::command]
pub async fn read_tool_doc(
    tool_id: String,
    state: State<'_, AppState>,
) -> Result<ToolDoc, CoreError> {
    state.core().await?.read_doc(&tool_id).await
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
    state.core().await?.inspect_folder(Path::new(&path)).await
}

#[tauri::command]
pub async fn add_tool(
    input: AddToolInput,
    state: State<'_, AppState>,
) -> Result<Tool, CoreError> {
    state.core().await?.add_tool(input).await
}

#[tauri::command]
pub async fn update_tool_card(
    tool_id: String,
    card: ToolCard,
    state: State<'_, AppState>,
) -> Result<Tool, CoreError> {
    state.core().await?.update_tool_card(&tool_id, card).await
}

#[tauri::command]
pub async fn remove_tool(tool_id: String, state: State<'_, AppState>) -> Result<(), CoreError> {
    let _ = state.core().await?.remove_tool(&tool_id).await?;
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
    let target = state.core().await?.resolve_open_target(&tool_id).await?;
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
    state.core().await?.run_tool_action(request).await
}

#[tauri::command]
pub async fn stop_run(run_id: String, state: State<'_, AppState>) -> Result<RunRecord, CoreError> {
    state.core().await?.stop_run(&run_id).await
}

#[tauri::command]
pub async fn get_run_logs(
    run_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<RunLogEntry>, CoreError> {
    state.core().await?.get_run_logs(&run_id).await
}

#[tauri::command]
pub async fn get_latest_run(
    tool_id: String,
    state: State<'_, AppState>,
) -> Result<Option<RunRecord>, CoreError> {
    state.core().await?.get_latest_run(&tool_id).await
}

// ---------------------------------------------------------------------------
// Integrações MCP e Skill
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn list_activations(
    tool_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<ActivationStatus>, CoreError> {
    state.core().await?.list_activations(&tool_id).await
}

#[tauri::command]
pub async fn apply_mcp_config(
    tool_id: String,
    agent: Agent,
    state: State<'_, AppState>,
) -> Result<ActivationStatus, CoreError> {
    state.core().await?.apply_mcp_config(&tool_id, agent).await
}

#[tauri::command]
pub async fn remove_mcp_config(
    tool_id: String,
    agent: Agent,
    state: State<'_, AppState>,
) -> Result<ActivationStatus, CoreError> {
    state.core().await?.remove_mcp_config(&tool_id, agent).await
}

#[tauri::command]
pub async fn install_skill(
    tool_id: String,
    agent: Agent,
    state: State<'_, AppState>,
) -> Result<ActivationStatus, CoreError> {
    state.core().await?.install_skill(&tool_id, agent).await
}

#[tauri::command]
pub async fn copy_skill(
    tool_id: String,
    target_dir: String,
    state: State<'_, AppState>,
) -> Result<String, CoreError> {
    state
        .core()
        .await?
        .copy_skill(&tool_id, Path::new(&target_dir))
        .await
}

#[tauri::command]
pub async fn remove_skill(
    tool_id: String,
    agent: Agent,
    state: State<'_, AppState>,
) -> Result<ActivationStatus, CoreError> {
    state.core().await?.remove_skill(&tool_id, agent).await
}

// ---------------------------------------------------------------------------
// Organização, busca, atalhos e preferências
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn get_preferences(
    state: State<'_, AppState>,
) -> Result<BTreeMap<String, String>, CoreError> {
    state.core().await?.get_preferences().await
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
    state.core().await?.set_preference(&key, &value).await
}

#[tauri::command]
pub async fn get_organization(state: State<'_, AppState>) -> Result<OrganizationView, CoreError> {
    state.core().await?.organization().await
}

#[tauri::command]
pub async fn update_tool_meta(
    tool_id: String,
    patch: ToolOrgPatch,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    state.core().await?.update_tool_meta(&tool_id, patch).await
}

#[tauri::command]
pub async fn update_tool_page(
    tool_id: String,
    page: ToolPageInput,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    state.core().await?.update_tool_page(&tool_id, page).await
}

#[tauri::command]
pub async fn set_tool_relations(
    tool_id: String,
    uses: Vec<String>,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    state.core().await?.set_tool_relations(&tool_id, uses).await
}

#[tauri::command]
pub async fn create_collection(
    input: CollectionInput,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    state.core().await?.create_collection(input).await
}

#[tauri::command]
pub async fn update_collection(
    collection_id: String,
    input: CollectionInput,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    state
        .core()
        .await?
        .update_collection(&collection_id, input)
        .await
}

#[tauri::command]
pub async fn delete_collection(
    collection_id: String,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    state.core().await?.delete_collection(&collection_id).await
}

#[tauri::command]
pub async fn relink_orphan(
    old_id: String,
    new_id: String,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    state.core().await?.relink_orphan(&old_id, &new_id).await
}

#[tauri::command]
pub async fn delete_orphan(
    orphan_id: String,
    state: State<'_, AppState>,
) -> Result<OrganizationView, CoreError> {
    state.core().await?.delete_orphan(&orphan_id).await
}

#[tauri::command]
pub async fn get_recent_tools(state: State<'_, AppState>) -> Result<Vec<RecentTool>, CoreError> {
    state.core().await?.recent_tools().await
}

#[tauri::command]
pub async fn mark_tool_opened(
    tool_id: String,
    state: State<'_, AppState>,
) -> Result<(), CoreError> {
    state.core().await?.mark_tool_opened(&tool_id).await
}

#[tauri::command]
pub async fn search_catalog(
    query: String,
    include_archived: bool,
    state: State<'_, AppState>,
) -> Result<Vec<SearchHit>, CoreError> {
    state
        .core()
        .await?
        .search_catalog(query, include_archived)
        .await
}

#[tauri::command]
pub async fn open_tool_folder(
    tool_id: String,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<(), CoreError> {
    let dir = state.core().await?.resolve_tool_dir(&tool_id).await?;
    app.opener()
        .open_path(dir.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|err| CoreError::Internal(format!("não foi possível abrir a pasta: {err}")))
}

#[tauri::command]
pub async fn open_tool_editor(
    tool_id: String,
    state: State<'_, AppState>,
) -> Result<(), CoreError> {
    let _ = state.core().await?.open_tool_editor(&tool_id).await?;
    Ok(())
}

#[tauri::command]
pub async fn open_tool_terminal(
    tool_id: String,
    state: State<'_, AppState>,
) -> Result<(), CoreError> {
    let _ = state.core().await?.open_tool_terminal(&tool_id).await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Catálogo oficial, pastas vigiadas, lote e diagnóstico (v0.2.0)
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn list_official_catalog(
    state: State<'_, AppState>,
) -> Result<OfficialCatalogView, CoreError> {
    state.core().await?.list_official_catalog().await
}

#[tauri::command]
pub async fn install_official_tool(
    input: InstallOfficialToolInput,
    state: State<'_, AppState>,
) -> Result<Tool, CoreError> {
    state.core().await?.install_official_tool(input).await
}

#[tauri::command]
pub async fn update_official_tool(
    tool_id: String,
    state: State<'_, AppState>,
) -> Result<Tool, CoreError> {
    state.core().await?.update_official_tool(&tool_id).await
}

#[tauri::command]
pub async fn get_integration_workspace(
    state: State<'_, AppState>,
) -> Result<IntegrationWorkspaceView, CoreError> {
    state.core().await?.integration_workspace().await
}

#[tauri::command]
pub async fn set_integration_workspace(
    path: Option<String>,
    state: State<'_, AppState>,
) -> Result<IntegrationWorkspaceView, CoreError> {
    let target = path
        .map(|raw| raw.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(std::path::PathBuf::from);
    state.core().await?.set_integration_workspace(target).await
}

#[tauri::command]
pub async fn remove_orphan_integration(
    input: RemoveOrphanIntegrationInput,
    state: State<'_, AppState>,
) -> Result<(), CoreError> {
    state.core().await?.remove_orphan_integration(input).await
}

#[tauri::command]
pub async fn pick_executable_file(app: tauri::AppHandle) -> Result<Option<String>, CoreError> {
    tokio::task::spawn_blocking(move || {
        #[cfg(windows)]
        let dialog = app
            .dialog()
            .file()
            .add_filter("Executáveis", &["exe", "com"]);
        #[cfg(not(windows))]
        let dialog = app.dialog().file();
        dialog.blocking_pick_file().map(|path| path.to_string())
    })
    .await
    .map_err(|err| internal("pick_executable_file", err))
}

#[tauri::command]
pub async fn list_all_activations(
    state: State<'_, AppState>,
) -> Result<Vec<ToolActivationSummary>, CoreError> {
    state.core().await?.list_all_activations().await
}

#[tauri::command]
pub async fn list_tool_runs(
    tool_id: String,
    limit: Option<usize>,
    state: State<'_, AppState>,
) -> Result<Vec<RunRecord>, CoreError> {
    state.core().await?.list_tool_runs(&tool_id, limit).await
}

#[tauri::command]
pub async fn list_watched_folders(state: State<'_, AppState>) -> Result<Vec<String>, CoreError> {
    let folders = state.core().await?.list_watched_folders().await?;
    Ok(folders
        .into_iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect())
}

#[tauri::command]
pub async fn add_watched_folder(
    path: String,
    state: State<'_, AppState>,
) -> Result<Vec<String>, CoreError> {
    let folders = state
        .core()
        .await?
        .add_watched_folder(Path::new(&path))
        .await?;
    Ok(folders
        .into_iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect())
}

#[tauri::command]
pub async fn remove_watched_folder(
    path: String,
    state: State<'_, AppState>,
) -> Result<Vec<String>, CoreError> {
    let folders = state
        .core()
        .await?
        .remove_watched_folder(Path::new(&path))
        .await?;
    Ok(folders
        .into_iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect())
}

#[tauri::command]
pub async fn inspect_batch_folder(
    path: String,
    state: State<'_, AppState>,
) -> Result<BatchInspection, CoreError> {
    state
        .core()
        .await?
        .inspect_batch_folder(Path::new(&path))
        .await
}

#[tauri::command]
pub async fn add_tools_batch(
    inputs: Vec<AddToolInput>,
    state: State<'_, AppState>,
) -> Result<Vec<Tool>, CoreError> {
    state.core().await?.add_tools_batch(inputs).await
}

#[tauri::command]
pub async fn relocate_tool(
    tool_id: String,
    new_path: String,
    state: State<'_, AppState>,
) -> Result<Tool, CoreError> {
    state
        .core()
        .await?
        .relocate_tool(&tool_id, Path::new(&new_path))
        .await
}

#[tauri::command]
pub async fn open_path_folder(
    path: String,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<(), CoreError> {
    let dir = state.core().await?.resolve_issue_folder(&path)?;
    app.opener()
        .open_path(dir.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|err| CoreError::Internal(format!("não foi possível abrir a pasta: {err}")))
}

// ---------------------------------------------------------------------------
// Arquivos nativos e backup/portabilidade (v0.2.0)
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn pick_save_file(
    default_name: Option<String>,
    app: tauri::AppHandle,
) -> Result<Option<String>, CoreError> {
    tokio::task::spawn_blocking(move || {
        let mut dialog = app
            .dialog()
            .file()
            .add_filter("Backup JysNexus", &["json"]);
        if let Some(name) = default_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            dialog = dialog.set_file_name(name);
        }
        dialog.blocking_save_file().map(|path| path.to_string())
    })
    .await
    .map_err(|err| internal("pick_save_file", err))
}

#[tauri::command]
pub async fn pick_open_file(app: tauri::AppHandle) -> Result<Option<String>, CoreError> {
    tokio::task::spawn_blocking(move || {
        app.dialog()
            .file()
            .add_filter("Backup JysNexus", &["json"])
            .blocking_pick_file()
            .map(|path| path.to_string())
    })
    .await
    .map_err(|err| internal("pick_open_file", err))
}

#[tauri::command]
pub async fn export_backup(
    path: String,
    state: State<'_, AppState>,
) -> Result<BackupSummary, CoreError> {
    state.core().await?.export_backup(Path::new(&path)).await
}

#[tauri::command]
pub async fn inspect_backup(
    path: String,
    state: State<'_, AppState>,
) -> Result<BackupSummary, CoreError> {
    state.core().await?.inspect_backup(Path::new(&path)).await
}

#[tauri::command]
pub async fn import_backup(
    path: String,
    mode: BackupImportMode,
    state: State<'_, AppState>,
) -> Result<BackupImportResult, CoreError> {
    state
        .core()
        .await?
        .import_backup(Path::new(&path), mode)
        .await
}
