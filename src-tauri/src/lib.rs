//! Casca Tauri 2 do JysNexus: estado gerenciado, comandos finos, eventos e protocolo `jys-app`.

pub mod commands;
pub mod paths;
pub mod protocol;
pub mod state;

use jysnexus_core::model::{CoreConfig, CoreEvent};
use jysnexus_core::Core;
use protocol::{Platform, ResponseParts};
use state::AppState;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{Emitter, Manager};
use tokio::sync::broadcast::error::RecvError;

fn response_from_parts(parts: ResponseParts) -> tauri::http::Response<Vec<u8>> {
    let mut builder = tauri::http::Response::builder().status(parts.status);
    for (name, value) in &parts.headers {
        builder = builder.header(name.as_str(), value.as_str());
    }
    match builder.body(parts.body) {
        Ok(response) => response,
        Err(_) => tauri::http::Response::builder()
            .status(500)
            .header("content-type", "text/plain; charset=utf-8")
            .body(b"Internal Server Error".to_vec())
            .unwrap_or_else(|_| tauri::http::Response::new(Vec::new())),
    }
}

fn handle_protocol_request(
    ctx: tauri::UriSchemeContext<'_, tauri::Wry>,
    request: tauri::http::Request<Vec<u8>>,
) -> tauri::http::Response<Vec<u8>> {
    let app = ctx.app_handle();
    let Some(state) = app.try_state::<AppState>() else {
        return response_from_parts(ResponseParts {
            status: 404,
            headers: vec![("content-type".into(), "text/plain; charset=utf-8".into())],
            body: b"Not Found".to_vec(),
        });
    };
    let state = state.inner().clone();
    let tools_dir = state.tools_dir();
    let permissions_for = |tool_id: &str| -> Option<Vec<jysnexus_core::model::Permission>> {
        if let Some(perms) = state.permissions_for(tool_id) {
            return Some(perms);
        }
        protocol::read_permissions_from_disk(&tools_dir, tool_id)
    };
    let uri = request.uri();
    let parts = protocol::serve_app_request(
        &tools_dir,
        &permissions_for,
        Platform::current(),
        request.method().as_str(),
        uri.host(),
        uri.path(),
    );
    response_from_parts(parts)
}

async fn forward_events(app: tauri::AppHandle, state: AppState, core: Arc<Core>) {
    let mut receiver = core.subscribe();
    loop {
        match receiver.recv().await {
            Ok(CoreEvent::ToolsChanged { snapshot }) => {
                state.update_permissions(&snapshot);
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
                        state.update_permissions(&snapshot);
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
        .plugin(tauri_plugin_opener::init())
        .register_uri_scheme_protocol("jys-app", handle_protocol_request)
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("jysnexus"));
            let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .map(|path| path.to_path_buf());
            let resolved =
                paths::resolve_app_paths(&data_dir, cfg!(debug_assertions), repo_root.as_deref());
            let _ = std::fs::create_dir_all(&resolved.data_dir);
            let _ = std::fs::create_dir_all(&resolved.tools_dir);

            let state = AppState::new(resolved);
            app.manage(state.clone());
            let handle = app.handle().clone();

            // A janela não espera a abertura do core nem a varredura.
            tauri::async_runtime::spawn(async move {
                let config = CoreConfig {
                    workspace_dir: state.paths().workspace_dir.clone(),
                    tools_dir: state.paths().tools_dir.clone(),
                    data_dir: state.paths().data_dir.clone(),
                };
                match Core::open(config).await {
                    Ok(core) => {
                        state.set_core(core.clone());
                        tauri::async_runtime::spawn(forward_events(
                            handle.clone(),
                            state.clone(),
                            core.clone(),
                        ));
                        match core.list_tools().await {
                            Ok(snapshot) => {
                                state.update_permissions(&snapshot);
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
            commands::start_run,
            commands::confirm_and_start_run,
            commands::stop_run,
            commands::get_run_logs,
            commands::get_latest_run,
            commands::list_activations,
            commands::set_activation,
            commands::scaffold_tool,
            commands::get_preferences,
            commands::set_preference,
            commands::get_app_url,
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
