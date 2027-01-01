//! Atualização automática do aplicativo via `tauri-plugin-updater`.
//!
//! Mantém o `Update` pendente em estado gerenciado para que a instalação execute exatamente
//! a versão inspecionada e confirmada pelo usuário, emitindo progresso via `updater://progress`.

use crate::state::AppState;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_updater::{Update, UpdaterExt};
use tokio::sync::Mutex;

const PROGRESS_EMIT_INTERVAL: Duration = Duration::from_millis(80);

/// Metadados de uma atualização disponível exibidos na UI.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub current_version: String,
    pub date: Option<String>,
    pub body: Option<String>,
}

/// Evento incremental de progresso durante download e instalação.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgress {
    pub phase: &'static str,
    pub downloaded: u64,
    pub total: Option<u64>,
}

/// Estado gerenciado com a atualização pendente e trava contra instalações concorrentes.
#[derive(Clone, Default)]
pub struct UpdaterState {
    pending: Arc<Mutex<Option<Update>>>,
    installing: Arc<AtomicBool>,
}

impl UpdaterState {
    pub fn new() -> Self {
        Self::default()
    }
}

fn to_info(update: &Update) -> UpdateInfo {
    UpdateInfo {
        version: update.version.clone(),
        current_version: update.current_version.clone(),
        date: update.date.map(|dt| dt.to_string()),
        body: update.body.clone(),
    }
}

/// Retorna a versão atual empacotada do aplicativo.
#[tauri::command]
pub fn get_app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

/// Verifica se existe uma versão mais recente publicada nas releases.
#[tauri::command]
pub async fn check_for_update(
    app: AppHandle,
    updater_state: State<'_, UpdaterState>,
) -> Result<Option<UpdateInfo>, String> {
    let updater = app
        .updater()
        .map_err(|err| format!("Atualizador indisponível: {err}"))?;
    let maybe_update = updater
        .check()
        .await
        .map_err(|err| format!("Não foi possível verificar atualizações: {err}"))?;

    let info = maybe_update.as_ref().map(to_info);
    *updater_state.pending.lock().await = maybe_update;
    Ok(info)
}

/// Baixa, valida a assinatura, instala a atualização pendente e reinicia o aplicativo.
#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    app_state: State<'_, AppState>,
    updater_state: State<'_, UpdaterState>,
) -> Result<(), String> {
    if updater_state.installing.swap(true, Ordering::SeqCst) {
        return Err("Uma atualização já está em andamento.".to_string());
    }

    let result = install_inner(&app, &app_state, &updater_state).await;
    if result.is_err() {
        updater_state.installing.store(false, Ordering::SeqCst);
    }
    result
}

async fn install_inner(
    app: &AppHandle,
    app_state: &AppState,
    updater_state: &UpdaterState,
) -> Result<(), String> {
    let update = {
        let mut guard = updater_state.pending.lock().await;
        guard.take()
    };

    let update = match update {
        Some(update) => update,
        None => app
            .updater()
            .map_err(|err| format!("Atualizador indisponível: {err}"))?
            .check()
            .await
            .map_err(|err| format!("Não foi possível verificar atualizações: {err}"))?
            .ok_or_else(|| "Nenhuma atualização disponível no momento.".to_string())?,
    };

    let _ = app.emit(
        "updater://progress",
        &UpdateProgress {
            phase: "downloading",
            downloaded: 0,
            total: None,
        },
    );

    let downloaded = Arc::new(AtomicU64::new(0));
    let last_emit = Arc::new(std::sync::Mutex::new(
        Instant::now()
            .checked_sub(PROGRESS_EMIT_INTERVAL)
            .unwrap_or_else(Instant::now),
    ));

    let app_for_chunk = app.clone();
    let downloaded_for_chunk = downloaded.clone();
    let last_emit_for_chunk = last_emit.clone();

    let app_for_finish = app.clone();
    let downloaded_for_finish = downloaded.clone();

    update
        .download_and_install(
            move |chunk_len, content_length| {
                let total_downloaded =
                    downloaded_for_chunk.fetch_add(chunk_len as u64, Ordering::Relaxed)
                        + chunk_len as u64;

                let is_complete = content_length.is_some_and(|total| total_downloaded >= total);
                let should_emit = if is_complete {
                    true
                } else if let Ok(mut guard) = last_emit_for_chunk.lock() {
                    if guard.elapsed() >= PROGRESS_EMIT_INTERVAL {
                        *guard = Instant::now();
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };

                if should_emit {
                    let _ = app_for_chunk.emit(
                        "updater://progress",
                        &UpdateProgress {
                            phase: "downloading",
                            downloaded: total_downloaded,
                            total: content_length,
                        },
                    );
                }
            },
            move || {
                let final_bytes = downloaded_for_finish.load(Ordering::Relaxed);
                let _ = app_for_finish.emit(
                    "updater://progress",
                    &UpdateProgress {
                        phase: "installing",
                        downloaded: final_bytes,
                        total: Some(final_bytes),
                    },
                );
            },
        )
        .await
        .map_err(|err| format!("Não foi possível instalar a atualização: {err}"))?;

    let final_bytes = downloaded.load(Ordering::Relaxed);
    let _ = app.emit(
        "updater://progress",
        &UpdateProgress {
            phase: "restarting",
            downloaded: final_bytes,
            total: Some(final_bytes),
        },
    );

    // Encerra SQLite, watcher e processos filhos com segurança antes de reiniciar.
    app_state.shutdown().await;
    app.restart();
}
