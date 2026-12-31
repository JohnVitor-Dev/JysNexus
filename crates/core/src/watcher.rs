//! Observação de `tools/` com debounce (T1). Contrato: `docs/arquitetura.md` §4.2.

use crate::error::{CoreError, Result};
use std::path::Path;
use std::time::Duration;

/// Handle do watcher. Parar ou descartar o handle encerra a thread de observação.
pub struct WatcherHandle {
    _private: (),
}

impl WatcherHandle {
    /// Encerra a observação e aguarda a thread terminar.
    pub fn stop(&mut self) {
        // T1 substitui o corpo.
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
pub fn spawn_watcher<F>(_tools_dir: &Path, _debounce: Duration, _on_change: F) -> Result<WatcherHandle>
where
    F: Fn() + Send + 'static,
{
    Err(CoreError::Internal("watcher::spawn_watcher não implementado (T1)".into()))
}
