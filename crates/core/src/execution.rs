//! Execução de ferramentas, resolução de `argv[0]` e gerenciamento de processos (T2).
//! Contrato: `docs/arquitetura.md` §5.

use crate::error::{CoreError, Result};
use crate::model::{
    CoreEvent, ResolvedCommand, RunLogEntry, RunRecord, RunRequest, StartRunOutcome, Tool,
};
use crate::state::Store;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::broadcast;

/// Limite de execuções simultâneas (de ferramentas diferentes).
pub const MAX_ACTIVE_RUNS: usize = 8;

/// Resolve `commands.<so>.cwd` (ou `"."`) contra `tool_dir`, exigindo diretório existente dentro dela.
pub fn resolve_cwd(_tool_dir: &Path, _cwd: &str) -> Result<PathBuf> {
    unimplemented!("T2: resolve_cwd")
}

/// Resolve `raw_argv[0]` e `cwd` conforme `docs/arquitetura.md` §5.1.1 para o SO atual.
///
/// - nome simples: somente via `PATH`;
/// - relativo (contém separador ou começa com `./`, `.\\`, `../`): relativo ao `cwd` resolvido,
///   confinado a `tool_dir`; Windows testa `.exe`/`.com`, Linux exige bit `x`;
/// - absoluto: usado como está, com verificação de executabilidade.
pub fn resolve_argv_for_tool(_tool_dir: &Path, _raw_argv: &[String], _cwd: &str) -> Result<ResolvedCommand> {
    unimplemented!("T2: resolve_argv_for_tool")
}

/// Resolve o comando do SO atual para a ferramenta (`for_mcp = true` usa `mcp` ou, se ausente, `run`).
pub fn resolve_tool_command(_tool: &Tool, _for_mcp: bool) -> Result<ResolvedCommand> {
    unimplemented!("T2: resolve_tool_command")
}

/// Gerenciador de execuções ativas. T2 substitui a representação interna mantendo esta API pública.
pub struct RunManager {
    _private: (),
}

impl RunManager {
    pub fn new(_store: Arc<Store>, _events: broadcast::Sender<CoreEvent>) -> Result<Self> {
        Err(CoreError::Internal("execution::RunManager::new não implementado (T2)".into()))
    }

    /// Inicia a execução ou retorna `ApprovalRequired` sem iniciar nada.
    ///
    /// Valida argumentos CLI (`manifest::build_cli_args`), interface e comando; verifica aprovação
    /// pelo `tool.fingerprint`; monta o `ResolvedCommand` (programa absoluto + args).
    pub async fn start(&self, _tool: &Tool, _request: RunRequest) -> Result<StartRunOutcome> {
        Err(CoreError::Internal("execution::start não implementado (T2)".into()))
    }

    /// Grava a aprovação para o fingerprint atual e inicia a execução.
    pub async fn confirm_and_start(&self, _tool: &Tool, _request: RunRequest) -> Result<RunRecord> {
        Err(CoreError::Internal("execution::confirm_and_start não implementado (T2)".into()))
    }

    /// Para a árvore de processos (gracioso e depois forçado) e retorna o registro final.
    pub async fn stop(&self, _run_id: &str) -> Result<RunRecord> {
        Err(CoreError::Internal("execution::stop não implementado (T2)".into()))
    }

    pub fn is_running(&self, _tool_id: &str) -> bool {
        false
    }

    /// Encerra todas as execuções ativas (usado no fechamento do app).
    pub async fn shutdown(&self) {}
}

/// Logs persistidos de uma execução (usado pela fachada).
pub fn logs_for_run(store: &Store, run_id: &str) -> Result<Vec<RunLogEntry>> {
    store.get_run_logs(run_id)
}
