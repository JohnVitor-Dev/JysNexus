//! Observação de `tools/` e de `.jysnexus/organization.json` com debounce.
//! Contrato: `docs/arquitetura.md` §4.3.

use crate::catalog::MAX_WATCHED_FOLDERS;
use crate::error::{CoreError, Result};
use notify::{EventKind, RecursiveMode, Watcher};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Handle do watcher. Parar ou descartar o handle encerra a thread de observação.
pub struct WatcherHandle {
    stopped: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl WatcherHandle {
    /// Cria um handle inativo (usado quando `tools_dir` ainda não existe).
    pub fn noop() -> Self {
        Self {
            stopped: Arc::new(AtomicBool::new(true)),
            thread: None,
        }
    }

    /// Encerra a observação e aguarda a thread terminar.
    pub fn stop(&mut self) {
        if self.stopped.swap(true, Ordering::AcqRel) {
            return;
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for WatcherHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Inicia a observação recursiva de `tools_dir` (se existir) com debounce e callback `on_change`.
///
/// Não falha caso `tools_dir` ainda não exista. O callback roda na thread do watcher,
/// após o debounce, e deve ser rápido.
pub fn spawn_watcher<F>(tools_dir: &Path, debounce: Duration, on_change: F) -> Result<WatcherHandle>
where
    F: Fn() + Send + 'static,
{
    spawn_multi_watcher(tools_dir, &[], debounce, on_change)
}

/// Inicia a observação de `tools_dir` (recursiva) e de até `MAX_WATCHED_FOLDERS` pastas
/// vigiadas (raiz + subpastas imediatas, sem recursão profunda), filtrando caminhos ruidosos.
pub fn spawn_multi_watcher<F>(
    tools_dir: &Path,
    watched_folders: &[PathBuf],
    debounce: Duration,
    on_change: F,
) -> Result<WatcherHandle>
where
    F: Fn() + Send + 'static,
{
    let tools_dir = tools_dir.to_path_buf();
    let parent = tools_dir
        .parent()
        .map(Path::to_path_buf)
        .filter(|path| path.is_dir());

    let watched_roots: Vec<PathBuf> = watched_folders
        .iter()
        .take(MAX_WATCHED_FOLDERS)
        .cloned()
        .collect();

    if parent.is_none() && !tools_dir.is_dir() && watched_roots.iter().all(|p| !p.is_dir()) {
        return Ok(WatcherHandle::noop());
    }
    if parent.is_none() && tools_dir.is_dir() {
        return Err(CoreError::Internal(format!(
            "diretório pai não disponível para observar: {}",
            tools_dir.display()
        )));
    }

    let (tx_for_notify, rx_for_notify) = mpsc::channel::<notify::Event>();
    let mut watcher = notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
        if let Ok(event) = result {
            let _ = tx_for_notify.send(event);
        }
    })
    .map_err(|err| CoreError::Internal(format!("não foi possível iniciar watcher: {err}")))?;

    if let Some(parent) = &parent {
        if let Err(err) = watcher.watch(parent, RecursiveMode::NonRecursive) {
            return Err(CoreError::Internal(format!(
                "não foi possível observar o diretório pai: {err}"
            )));
        }
    }
    if tools_dir.is_dir() {
        let _ = watcher.watch(&tools_dir, RecursiveMode::Recursive);
    }
    for root in &watched_roots {
        watch_shallow_root(&mut watcher, root);
    }

    let stopped = Arc::new(AtomicBool::new(false));
    let thread_stopped = stopped.clone();
    let thread_tools_dir = tools_dir;
    let thread = thread::spawn(move || {
        while !thread_stopped.load(Ordering::Acquire) {
            match rx_for_notify.recv_timeout(Duration::from_millis(20)) {
                Ok(event) => {
                    if event_is_relevant_multi(&event, &thread_tools_dir, &watched_roots) {
                        if thread_tools_dir.is_dir() {
                            let _ = watcher.watch(&thread_tools_dir, RecursiveMode::Recursive);
                        }
                        for root in &watched_roots {
                            watch_shallow_root(&mut watcher, root);
                        }
                        let quiet = debounce.max(Duration::from_millis(1));
                        std::thread::sleep(quiet);
                        while rx_for_notify.try_recv().is_ok() {}
                        if !thread_stopped.load(Ordering::Acquire) {
                            let _ = on_change();
                        }
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    });

    Ok(WatcherHandle {
        stopped,
        thread: Some(thread),
    })
}

fn watch_shallow_root(watcher: &mut notify::RecommendedWatcher, root: &Path) {
    if !root.is_dir() {
        return;
    }
    let _ = watcher.watch(root, RecursiveMode::NonRecursive);
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            if let Ok(ft) = entry.file_type() {
                if ft.is_dir() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if !is_noisy_component(&name) {
                        let _ = watcher.watch(&entry.path(), RecursiveMode::NonRecursive);
                    }
                }
            }
        }
    }
}

/// Observa `workspace_dir/<dir_name>/<file_name>` (criação/alteração/remoção) com debounce.
///
/// Usado pelo arquivo de organização (`.jysnexus/organization.json`). O callback roda na thread
/// do watcher e deve ser rápido.
pub fn spawn_file_watcher<F>(
    workspace_dir: &Path,
    dir_name: &str,
    file_name: &str,
    debounce: Duration,
    on_change: F,
) -> Result<WatcherHandle>
where
    F: Fn() + Send + 'static,
{
    let workspace_dir = workspace_dir.to_path_buf();
    if !workspace_dir.is_dir() {
        return Err(CoreError::Internal(format!(
            "diretório do workspace indisponível para observar: {}",
            workspace_dir.display()
        )));
    }
    let dir = workspace_dir.join(dir_name);
    let file = dir.join(file_name);
    let (tx, rx) = mpsc::channel::<notify::Event>();
    let mut watcher = notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
        if let Ok(event) = result {
            let _ = tx.send(event);
        }
    })
    .map_err(|err| CoreError::Internal(format!("não foi possível iniciar watcher: {err}")))?;
    watcher
        .watch(&workspace_dir, RecursiveMode::NonRecursive)
        .map_err(|err| {
            CoreError::Internal(format!("não foi possível observar o workspace: {err}"))
        })?;
    if dir.is_dir() {
        let _ = watcher.watch(&dir, RecursiveMode::NonRecursive);
    }

    let stopped = Arc::new(AtomicBool::new(false));
    let thread_stopped = stopped.clone();
    let thread = thread::spawn(move || {
        while !thread_stopped.load(Ordering::Acquire) {
            match rx.recv_timeout(Duration::from_millis(20)) {
                Ok(event) => {
                    if file_event_is_relevant(&event, &dir, &file) {
                        if dir.is_dir() {
                            let _ = watcher.watch(&dir, RecursiveMode::NonRecursive);
                        }
                        let quiet = debounce.max(Duration::from_millis(1));
                        std::thread::sleep(quiet);
                        while rx.try_recv().is_ok() {}
                        if !thread_stopped.load(Ordering::Acquire) {
                            let _ = on_change();
                        }
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    });

    Ok(WatcherHandle {
        stopped,
        thread: Some(thread),
    })
}

fn file_event_is_relevant(event: &notify::Event, dir: &Path, file: &Path) -> bool {
    if matches!(event.kind, EventKind::Access(_)) {
        return false;
    }
    if event.paths.is_empty() {
        return true;
    }
    event.paths.iter().any(|path| {
        let relevant = path == file || path == dir || path.starts_with(dir);
        if !relevant {
            return false;
        }
        !path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(".tmp") || name.ends_with('~'))
    })
}

fn is_noisy_component(name: &str) -> bool {
    matches!(
        name,
        ".git" | "node_modules" | "target" | "__pycache__"
    )
}

fn is_noisy_path(path: &Path) -> bool {
    if path.file_name().and_then(|n| n.to_str()).is_some_and(|name| {
        name.ends_with(".tmp") || name.contains(".tmp-") || name.ends_with('~')
    }) {
        return true;
    }
    for comp in path.components() {
        if let Component::Normal(s) = comp {
            if let Some(name) = s.to_str() {
                if is_noisy_component(name) {
                    return true;
                }
            }
        }
    }
    false
}

fn event_is_relevant_multi(
    event: &notify::Event,
    tools_dir: &Path,
    watched_roots: &[PathBuf],
) -> bool {
    if matches!(event.kind, EventKind::Access(_)) {
        return false;
    }
    if event.paths.is_empty() {
        return true;
    }
    for path in &event.paths {
        if is_noisy_path(path) {
            continue;
        }
        if path == tools_dir || path.starts_with(tools_dir) {
            return true;
        }
        if watched_roots.iter().any(|root| {
            (path.starts_with(root) && path != root)
                || (path == root && !matches!(event.kind, EventKind::Modify(_)))
        }) {
            return true;
        }
    }
    false
}
