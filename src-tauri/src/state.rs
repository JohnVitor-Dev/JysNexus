//! Estado gerenciado da casca Tauri: paths, `Core` aberto em background e snapshot de permissões.

use crate::paths::AppPaths;
use jysnexus_core::error::CoreError;
use jysnexus_core::model::{Permission, ToolSnapshot};
use jysnexus_core::Core;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use tokio::sync::Notify;

struct Inner {
    paths: AppPaths,
    core: RwLock<Option<Arc<Core>>>,
    open_error: RwLock<Option<String>>,
    ready: Notify,
    permissions: RwLock<BTreeMap<String, Vec<Permission>>>,
    shutdown_done: AtomicBool,
}

/// Handle clonável compartilhado entre comandos, eventos, protocolo e encerramento.
#[derive(Clone)]
pub struct AppState {
    inner: Arc<Inner>,
}

impl AppState {
    pub fn new(paths: AppPaths) -> Self {
        Self {
            inner: Arc::new(Inner {
                paths,
                core: RwLock::new(None),
                open_error: RwLock::new(None),
                ready: Notify::new(),
                permissions: RwLock::new(BTreeMap::new()),
                shutdown_done: AtomicBool::new(false),
            }),
        }
    }

    pub fn paths(&self) -> &AppPaths {
        &self.inner.paths
    }

    pub fn tools_dir(&self) -> std::path::PathBuf {
        self.inner.paths.tools_dir.clone()
    }

    /// Marca o core como pronto e acorda comandos que aguardavam a abertura.
    pub fn set_core(&self, core: Arc<Core>) {
        *self.inner.core.write().unwrap_or_else(|e| e.into_inner()) = Some(core);
        self.inner.ready.notify_waiters();
    }

    /// Registra falha na abertura do core; comandos passam a devolver erro claro.
    pub fn set_error(&self, message: String) {
        *self
            .inner
            .open_error
            .write()
            .unwrap_or_else(|e| e.into_inner()) = Some(message);
        self.inner.ready.notify_waiters();
    }

    pub fn core_if_ready(&self) -> Option<Arc<Core>> {
        self.inner
            .core
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Aguarda a conclusão de `Core::open` sem bloquear a thread da UI.
    pub async fn core(&self) -> Result<Arc<Core>, CoreError> {
        loop {
            let notified = self.inner.ready.notified();
            if let Some(core) = self.core_if_ready() {
                return Ok(core);
            }
            if let Some(err) = self
                .inner
                .open_error
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .clone()
            {
                return Err(CoreError::State(format!(
                    "não foi possível inicializar o núcleo: {err}"
                )));
            }
            notified.await;
        }
    }

    pub fn update_permissions(&self, snapshot: &ToolSnapshot) {
        let map: BTreeMap<String, Vec<Permission>> = snapshot
            .tools
            .iter()
            .map(|tool| (tool.id.clone(), tool.permissions.clone()))
            .collect();
        *self
            .inner
            .permissions
            .write()
            .unwrap_or_else(|e| e.into_inner()) = map;
    }

    pub fn permissions_for(&self, tool_id: &str) -> Option<Vec<Permission>> {
        self.inner
            .permissions
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(tool_id)
            .cloned()
    }

    /// Encerra execuções/watcher uma única vez (idempotente).
    pub async fn shutdown(&self) {
        if self.inner.shutdown_done.swap(true, Ordering::SeqCst) {
            return;
        }
        if let Some(core) = self.core_if_ready() {
            core.shutdown().await;
        }
    }
}
