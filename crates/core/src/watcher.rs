//! Observação de `tools/` com debounce (T1). Contrato: `docs/arquitetura.md` §4.2.

use crate::error::{CoreError, Result};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Handle do watcher. Parar ou descartar o handle encerra a thread de observação.
pub struct WatcherHandle {
    watcher: Option<RecommendedWatcher>,
    stopped: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl WatcherHandle {
    /// Encerra a observação e aguarda a thread terminar.
    pub fn stop(&mut self) {
        if self.stopped.swap(true, Ordering::AcqRel) {
            return;
        }
        if let Some(watcher) = self.watcher.take() {
            drop(watcher);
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

/// Inicia a observação recursiva de `tools_dir` com debounce e callback `on_change`.
///
/// O callback roda na thread do watcher, após o debounce, e deve ser rápido (ex.: enviar
/// um sinal para um canal). O handle precisa continuar vivo enquanto a observação existir.
pub fn spawn_watcher<F>(tools_dir: &Path, debounce: Duration, on_change: F) -> Result<WatcherHandle>
where
    F: Fn() + Send + 'static,
{
    let tools_dir = tools_dir.to_path_buf();
    let parent = tools_dir
        .parent()
        .map(Path::to_path_buf)
        .filter(|path| path.is_dir())
        .ok_or_else(|| {
            CoreError::Internal(format!(
                "diretório pai não disponível para observar: {}",
                tools_dir.display()
            ))
        })?;

    let (tx_for_notify, rx_for_notify) = mpsc::channel::<notify::Event>();
    let mut watcher = notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
        if let Ok(event) = result {
            let _ = tx_for_notify.send(event);
        }
    })
    .map_err(|err| CoreError::Internal(format!("não foi possível iniciar watcher: {err}")))?;

    if let Err(err) = watcher.watch(&parent, RecursiveMode::NonRecursive) {
        return Err(CoreError::Internal(format!(
            "não foi possível observar o diretório pai: {err}"
        )));
    }
    if tools_dir.is_dir() {
        if let Err(err) = watcher.watch(&tools_dir, RecursiveMode::Recursive) {
            return Err(CoreError::Internal(format!(
                "não foi possível observar tools/: {err}"
            )));
        }
    }

    let stopped = Arc::new(AtomicBool::new(false));
    let thread_stopped = stopped.clone();
    let thread_tools_dir = tools_dir.clone();
    let thread = thread::spawn(move || {
        while !thread_stopped.load(Ordering::Acquire) {
            match rx_for_notify.recv_timeout(Duration::from_millis(20)) {
                Ok(event) => {
                    if event_is_relevant(&event, &thread_tools_dir) {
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
        watcher: Some(watcher),
        stopped,
        thread: Some(thread),
    })
}

fn event_is_relevant(event: &notify::Event, tools_dir: &Path) -> bool {
    if matches!(event.kind, EventKind::Access(_)) {
        return false;
    }
    if event.paths.is_empty() {
        return true;
    }
    for path in &event.paths {
        if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(".tmp") || name.ends_with("~"))
        {
            continue;
        }
        if path == tools_dir
            || path.starts_with(tools_dir)
            || tools_dir
                .parent()
                .is_some_and(|tools_parent| path.parent() == Some(tools_parent))
        {
            return true;
        }
    }
    false
}
