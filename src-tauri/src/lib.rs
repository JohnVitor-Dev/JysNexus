//! Casca Tauri 2 do JysNexus: estado gerenciado, comandos finos e eventos.

pub mod commands;
pub mod paths;
pub mod state;
pub mod updater;

use jysnexus_core::model::{CoreConfig, CoreEvent};
use jysnexus_core::Core;
use state::AppState;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{Emitter, Manager};
use tokio::sync::broadcast::error::RecvError;

async fn forward_events(app: tauri::AppHandle, core: Arc<Core>) {
    let mut receiver = core.subscribe();
    loop {
        match receiver.recv().await {
            Ok(CoreEvent::ToolsChanged { snapshot }) => {
                let _ = app.emit("workspace://changed", &snapshot);
            }
            Ok(CoreEvent::RunLog { entry }) => {
                let _ = app.emit("run://log", &entry);
            }
            Ok(CoreEvent::RunStatus { run }) => {
                let _ = app.emit("run://status", &run);
            }
            Ok(CoreEvent::OrganizationChanged { organization }) => {
                let _ = app.emit("organization://changed", &organization);
            }
            Err(RecvError::Lagged(skipped)) => {
                eprintln!("[jysnexus] eventos descartados por lentidão: {skipped}");
                match core.list_tools().await {
                    Ok(snapshot) => {
                        let _ = app.emit("workspace://changed", &snapshot);
                    }
                    Err(err) => eprintln!("[jysnexus] falha ao reobter snapshot: {err}"),
                }
            }
            Err(RecvError::Closed) => break,
        }
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("jysnexus"));
            let resource_dir = app.path().resource_dir().ok();
            let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .map(|path| path.to_path_buf());
            let state = AppState::new();
            app.manage(state.clone());
            app.manage(updater::UpdaterState::new());
            let handle = app.handle().clone();

            // A janela não espera resolução de paths (SQLite), abertura do core nem varredura.
            tauri::async_runtime::spawn(async move {
                let resolved = match tokio::task::spawn_blocking(move || {
                    let resolved = paths::resolve_app_paths(
                        &data_dir,
                        cfg!(debug_assertions),
                        repo_root.as_deref(),
                    );
                    let _ = std::fs::create_dir_all(&resolved.data_dir);
                    let official_tools_dir = paths::resolve_official_tools_dir(
                        resource_dir.as_deref(),
                        &resolved.workspace_dir,
                    );
                    (resolved, official_tools_dir)
                })
                .await
                {
                    Ok(result) => result,
                    Err(err) => {
                        eprintln!("[jysnexus] falha ao resolver caminhos do app: {err}");
                        state.set_error(err.to_string());
                        return;
                    }
                };
                let (resolved, official_tools_dir) = resolved;
                let config = CoreConfig {
                    workspace_dir: resolved.workspace_dir,
                    tools_dir: resolved.tools_dir,
                    data_dir: resolved.data_dir,
                    official_tools_dir,
                };
                match Core::open(config).await {
                    Ok(core) => {
                        state.set_core(core.clone());
                        tauri::async_runtime::spawn(forward_events(handle.clone(), core.clone()));
                        match core.list_tools().await {
                            Ok(snapshot) => {
                                let _ = handle.emit("workspace://changed", &snapshot);
                            }
                            Err(err) => eprintln!("[jysnexus] varredura inicial falhou: {err}"),
                        }
                    }
                    Err(err) => {
                        eprintln!("[jysnexus] falha ao abrir o núcleo: {err}");
                        state.set_error(err.to_string());
                    }
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::ping,
            commands::list_tools,
            commands::rescan_tools,
            commands::read_tool_doc,
            commands::pick_folder,
            commands::inspect_folder,
            commands::add_tool,
            commands::update_tool_card,
            commands::remove_tool,
            commands::open_tool_action,
            commands::run_tool_action,
            commands::stop_run,
            commands::get_run_logs,
            commands::get_latest_run,
            commands::list_activations,
            commands::apply_mcp_config,
            commands::remove_mcp_config,
            commands::install_skill,
            commands::copy_skill,
            commands::remove_skill,
            commands::get_preferences,
            commands::set_preference,
            commands::get_organization,
            commands::update_tool_meta,
            commands::update_tool_page,
            commands::set_tool_relations,
            commands::create_collection,
            commands::update_collection,
            commands::delete_collection,
            commands::relink_orphan,
            commands::delete_orphan,
            commands::get_recent_tools,
            commands::mark_tool_opened,
            commands::search_catalog,
            commands::open_tool_folder,
            commands::open_tool_editor,
            commands::open_tool_terminal,
            commands::list_official_catalog,
            commands::install_official_tool,
            commands::update_official_tool,
            commands::get_integration_workspace,
            commands::set_integration_workspace,
            commands::remove_orphan_integration,
            commands::pick_executable_file,
            commands::list_all_activations,
            commands::list_tool_runs,
            commands::list_watched_folders,
            commands::add_watched_folder,
            commands::remove_watched_folder,
            commands::inspect_batch_folder,
            commands::add_tools_batch,
            commands::relocate_tool,
            commands::open_path_folder,
            commands::pick_save_file,
            commands::pick_open_file,
            commands::export_backup,
            commands::inspect_backup,
            commands::import_backup,
            updater::get_app_version,
            updater::check_for_update,
            updater::install_update,
        ])
        .build(tauri::generate_context!())
        .expect("erro ao executar o JysNexus")
        .run(|app_handle, event| {
            if matches!(
                event,
                tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit
            ) {
                if let Some(state) = app_handle.try_state::<AppState>() {
                    let state = state.inner().clone();
                    tauri::async_runtime::block_on(state.shutdown());
                }
            }
        });
}
