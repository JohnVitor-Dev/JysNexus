//! Execução simples de ações (`open`, `run`, `install`) e gerenciamento de processos.
//! Contrato: `docs/arquitetura.md` §5.

use crate::error::{CoreError, Result};
use crate::model::{
    ActionKind, CoreEvent, LogStream, ResolvedCommand, RunActionRequest, RunLogEntry, RunRecord,
    RunStatus, Tool,
};
use crate::paths;
use crate::state::Store;
use command_group::{AsyncCommandGroup, AsyncGroupChild};
use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, BufReader};
use tokio::sync::{broadcast, mpsc, oneshot, watch};
use uuid::Uuid;

/// Limite de execuções simultâneas (de ferramentas diferentes).
pub const MAX_ACTIVE_RUNS: usize = 8;

/// Limite de bytes lidos por linha de stdout/stderr antes de quebrar (proteção contra OOM).
const MAX_LINE_BYTES: usize = 64 * 1024;
/// Limite de linhas de saída persistidas por execução (além do aviso de truncamento).
const MAX_PERSISTED_LINES: usize = 20_000;
/// Tamanho do lote de escrita de logs.
const LOG_BATCH_SIZE: usize = 100;
/// Intervalo máximo entre escritas de log.
const LOG_FLUSH_INTERVAL: Duration = Duration::from_millis(100);
/// Aviso de sistema gravado quando a persistência é truncada.
const TRUNCATION_NOTICE: &str = "… saída truncada …";
/// Tempo de espera gracioso antes de forçar a árvore de processos no stop.
const GRACEFUL_STOP_TIMEOUT: Duration = Duration::from_secs(2);

/// Resolve o comando declarado por uma ação (`open`, `run` ou `install`).
///
/// Sem shell implícito: `argv[0]` é resolvido via `paths::resolve_command`.
pub fn resolve_action_command(tool: &Tool, action: ActionKind) -> Result<ResolvedCommand> {
    resolve_action_command_with_override(tool, action, None)
}

/// Resolve o comando declarado por uma ação, aplicando opcionalmente `args_override`
/// mantendo `argv[0]` (executável) e `cwd` originais da ficha.
pub fn resolve_action_command_with_override(
    tool: &Tool,
    action: ActionKind,
    args_override: Option<&[String]>,
) -> Result<ResolvedCommand> {
    let (argv, cwd) = match action {
        ActionKind::Open => {
            let open = tool.actions.open.as_ref().ok_or_else(|| {
                CoreError::InvalidArgs(format!(
                    "a ferramenta {} não declara ação \"open\"",
                    tool.id
                ))
            })?;
            let command = open.command.as_deref().ok_or_else(|| {
                CoreError::InvalidArgs(format!(
                    "a ação \"open\" da ferramenta {} não declara comando (command)",
                    tool.id
                ))
            })?;
            (command, open.cwd.as_deref())
        }
        ActionKind::Run => {
            let run = tool.actions.run.as_ref().ok_or_else(|| {
                CoreError::InvalidArgs(format!(
                    "a ferramenta {} não declara ação \"run\"",
                    tool.id
                ))
            })?;
            (run.command.as_slice(), run.cwd.as_deref())
        }
        ActionKind::Install => {
            let install = tool.actions.install.as_ref().ok_or_else(|| {
                CoreError::InvalidArgs(format!(
                    "a ferramenta {} não declara ação \"install\"",
                    tool.id
                ))
            })?;
            let command = install.command.as_deref().ok_or_else(|| {
                CoreError::InvalidArgs(format!(
                    "a ação \"install\" da ferramenta {} não declara comando (command)",
                    tool.id
                ))
            })?;
            (command, install.cwd.as_deref())
        }
    };

    if argv.is_empty() {
        return Err(CoreError::InvalidArgs(format!(
            "a ação {:?} da ferramenta {} possui comando vazio",
            action.as_str(),
            tool.id
        )));
    }

    let final_argv: Vec<String> = match args_override {
        Some(override_args) => {
            let mut combined = Vec::with_capacity(1 + override_args.len());
            combined.push(argv[0].clone());
            combined.extend(override_args.iter().cloned());
            combined
        }
        None => argv.to_vec(),
    };
    crate::manifest::validate_argv(&final_argv)?;

    resolve_argv_for_tool(&tool.dir, &final_argv, cwd)
}

/// Resolve `raw_argv` e `cwd` (opcional; padrão `tool_dir`) sem shell implícito.
pub fn resolve_argv_for_tool(
    tool_dir: &Path,
    raw_argv: &[String],
    cwd: Option<&str>,
) -> Result<ResolvedCommand> {
    paths::resolve_command(tool_dir, raw_argv, cwd)
}

// ---------------------------------------------------------------------------
// Gerenciamento de execuções
// ---------------------------------------------------------------------------

struct Inner {
    store: Arc<Store>,
    events: broadcast::Sender<CoreEvent>,
    active: Mutex<ActiveState>,
}

#[derive(Default)]
struct ActiveState {
    runs: HashMap<String, ActiveRun>,
    by_tool: HashMap<String, String>,
    finalizing: HashMap<String, watch::Receiver<Option<RunRecord>>>,
}

struct ActiveRun {
    tool_id: String,
    stop_tx: Option<oneshot::Sender<()>>,
    final_rx: watch::Receiver<Option<RunRecord>>,
}

/// Gerenciador assíncrono de execuções ativas.
pub struct RunManager {
    inner: Arc<Inner>,
}

impl RunManager {
    pub fn new(store: Arc<Store>, events: broadcast::Sender<CoreEvent>) -> Result<Self> {
        Ok(Self {
            inner: Arc::new(Inner {
                store,
                events,
                active: Mutex::new(ActiveState::default()),
            }),
        })
    }

    /// Inicia diretamente uma ação declarada pela ferramenta (após confirmação simples na UI).
    pub async fn start_action(&self, tool: &Tool, request: RunActionRequest) -> Result<RunRecord> {
        let command = resolve_action_command_with_override(
            tool,
            request.action,
            request.args_override.as_deref(),
        )?;
        self.launch(tool, request.action, command).await
    }

    async fn launch(
        &self,
        tool: &Tool,
        action: ActionKind,
        command: ResolvedCommand,
    ) -> Result<RunRecord> {
        let inner = self.inner.clone();
        let (record, stop_rx, final_tx) = {
            let mut guard = inner.active.lock().unwrap_or_else(|e| e.into_inner());
            if guard.by_tool.contains_key(&tool.id) {
                return Err(CoreError::AlreadyRunning(tool.id.clone()));
            }
            if guard.runs.len() >= MAX_ACTIVE_RUNS {
                return Err(CoreError::TooManyRuns(MAX_ACTIVE_RUNS));
            }
            let run_id = Uuid::new_v4().to_string();
            let record = RunRecord {
                id: run_id.clone(),
                tool_id: tool.id.clone(),
                action,
                command,
                status: RunStatus::Running,
                exit_code: None,
                started_at: crate::state::now_timestamp(),
                ended_at: None,
            };
            let (stop_tx, stop_rx) = oneshot::channel();
            let (final_tx, final_rx) = watch::channel::<Option<RunRecord>>(None);
            guard.runs.insert(
                run_id.clone(),
                ActiveRun {
                    tool_id: tool.id.clone(),
                    stop_tx: Some(stop_tx),
                    final_rx,
                },
            );
            guard.by_tool.insert(tool.id.clone(), run_id);
            (record, stop_rx, final_tx)
        };

        let store = inner.store.clone();
        let record_to_store = record.clone();
        let inserted = tokio::task::spawn_blocking(move || store.insert_run(&record_to_store))
            .await
            .map_err(join_error)
            .and_then(|result| result);
        if let Err(err) = inserted {
            release_active(&inner, &record.id);
            return Err(err);
        }

        let _ = inner.events.send(CoreEvent::RunStatus {
            run: record.clone(),
        });
        tokio::spawn(run_process(inner, record.clone(), stop_rx, final_tx));
        Ok(record)
    }

    /// Para a árvore de processos (gracioso e depois forçado) e retorna o registro final.
    pub async fn stop(&self, run_id: &str) -> Result<RunRecord> {
        let active_info = {
            let mut guard = self.inner.active.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(active) = guard.runs.get_mut(run_id) {
                Some((active.stop_tx.take(), active.final_rx.clone()))
            } else {
                guard
                    .finalizing
                    .get(run_id)
                    .map(|final_rx| (None, final_rx.clone()))
            }
        };
        if let Some((stop_tx, mut final_rx)) = active_info {
            if let Some(tx) = stop_tx {
                let _ = tx.send(());
            }
            if let Ok(value) = final_rx.wait_for(|value| value.is_some()).await {
                if let Some(record) = (*value).clone() {
                    return Ok(record);
                }
            }
            release_active(&self.inner, run_id);
        }

        let store = self.inner.store.clone();
        let lookup_id = run_id.to_string();
        let existing = tokio::task::spawn_blocking(move || store.get_run(&lookup_id))
            .await
            .map_err(join_error)??;
        let Some(mut run) = existing else {
            return Err(CoreError::RunNotFound(run_id.to_string()));
        };
        if run.status == RunStatus::Running {
            run.status = RunStatus::Stopped;
            run.ended_at = Some(crate::state::now_timestamp());
            let store = self.inner.store.clone();
            let record = run.clone();
            tokio::task::spawn_blocking(move || store.update_run(&record))
                .await
                .map_err(join_error)??;
            let _ = self
                .inner
                .events
                .send(CoreEvent::RunStatus { run: run.clone() });
        }
        Ok(run)
    }

    pub fn is_running(&self, tool_id: &str) -> bool {
        let guard = self.inner.active.lock().unwrap_or_else(|e| e.into_inner());
        guard.by_tool.contains_key(tool_id)
    }

    /// Encerra todas as execuções ativas (usado no fechamento do app).
    pub async fn shutdown(&self) {
        loop {
            let waits: Vec<(String, watch::Receiver<Option<RunRecord>>)> = {
                let mut guard = self.inner.active.lock().unwrap_or_else(|e| e.into_inner());
                if guard.runs.is_empty() && guard.finalizing.is_empty() {
                    break;
                }
                let mut waits = Vec::with_capacity(guard.runs.len() + guard.finalizing.len());
                for (run_id, active) in guard.runs.iter_mut() {
                    if let Some(tx) = active.stop_tx.take() {
                        let _ = tx.send(());
                    }
                    waits.push((run_id.clone(), active.final_rx.clone()));
                }
                for (run_id, final_rx) in guard.finalizing.iter() {
                    waits.push((run_id.clone(), final_rx.clone()));
                }
                waits
            };
            for (run_id, mut rx) in waits {
                if rx.wait_for(|value| value.is_some()).await.is_err() {
                    release_active(&self.inner, &run_id);
                }
            }
        }
    }
}

fn release_active(inner: &Inner, run_id: &str) {
    let mut guard = inner.active.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(active) = guard.runs.remove(run_id) {
        if guard
            .by_tool
            .get(&active.tool_id)
            .is_some_and(|id| id == run_id)
        {
            guard.by_tool.remove(&active.tool_id);
        }
    }
    guard.finalizing.remove(run_id);
}

fn begin_finalize(inner: &Inner, run_id: &str) {
    let mut guard = inner.active.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(active) = guard.runs.remove(run_id) {
        if guard
            .by_tool
            .get(&active.tool_id)
            .is_some_and(|id| id == run_id)
        {
            guard.by_tool.remove(&active.tool_id);
        }
        guard.finalizing.insert(run_id.to_string(), active.final_rx);
    }
}

fn finish_finalize(inner: &Inner, run_id: &str) {
    let mut guard = inner.active.lock().unwrap_or_else(|e| e.into_inner());
    guard.finalizing.remove(run_id);
}

fn join_error(err: tokio::task::JoinError) -> CoreError {
    CoreError::Internal(format!("tarefa bloqueante falhou: {err}"))
}

type LineMsg = (LogStream, String);

async fn run_process(
    inner: Arc<Inner>,
    run: RunRecord,
    stop_rx: oneshot::Receiver<()>,
    final_tx: watch::Sender<Option<RunRecord>>,
) {
    let run_id = run.id.clone();
    let (log_tx, log_rx) = mpsc::channel::<LineMsg>(2048);
    let pump = tokio::spawn(log_pump(
        inner.store.clone(),
        inner.events.clone(),
        run_id,
        log_rx,
    ));

    let mut command = tokio::process::Command::new(&run.command.program);
    command
        .args(&run.command.args)
        .current_dir(&run.command.cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let mut builder = command.group();
    builder.kill_on_drop(true);
    let mut child = match builder.spawn() {
        Ok(child) => child,
        Err(err) => {
            let _ = log_tx
                .send((
                    LogStream::System,
                    format!("falha ao iniciar processo: {err}"),
                ))
                .await;
            drop(log_tx);
            let _ = pump.await;
            finalize_run(&inner, run, RunStatus::Failed, None, &final_tx).await;
            return;
        }
    };

    let stdout = child.inner().stdout.take();
    let stderr = child.inner().stderr.take();
    let mut readers = Vec::new();
    if let Some(stdout) = stdout {
        readers.push(tokio::spawn(read_stream(
            stdout,
            LogStream::Stdout,
            log_tx.clone(),
        )));
    }
    if let Some(stderr) = stderr {
        readers.push(tokio::spawn(read_stream(
            stderr,
            LogStream::Stderr,
            log_tx.clone(),
        )));
    }

    let mut stop_rx = stop_rx;
    let (status, exit_code, wait_error) = tokio::select! {
        result = child.wait() => match result {
            Ok(status) => classify_status(status),
            Err(err) => (RunStatus::Failed, None, Some(err)),
        },
        _ = &mut stop_rx => {
            match child.try_wait() {
                Ok(Some(status)) => classify_status(status),
                _ => {
                    match terminate_tree(&mut child).await {
                        Ok(status) => (RunStatus::Stopped, status.code(), None),
                        Err(err) => (RunStatus::Stopped, None, Some(err)),
                    }
                }
            }
        }
    };

    if let Some(err) = wait_error {
        let _ = log_tx
            .send((
                LogStream::System,
                format!("falha ao aguardar processo: {err}"),
            ))
            .await;
    }
    drop(log_tx);
    for reader in readers {
        let _ = reader.await;
    }
    let _ = pump.await;

    finalize_run(&inner, run, status, exit_code, &final_tx).await;
}

fn classify_status(
    status: std::process::ExitStatus,
) -> (RunStatus, Option<i32>, Option<std::io::Error>) {
    let code = status.code();
    let run_status = if status.success() {
        RunStatus::Exited
    } else {
        RunStatus::Failed
    };
    (run_status, code, None)
}

async fn terminate_tree(child: &mut AsyncGroupChild) -> std::io::Result<std::process::ExitStatus> {
    #[cfg(unix)]
    {
        use command_group::{Signal, UnixChildExt};
        let _ = child.signal(Signal::SIGTERM);
        match tokio::time::timeout(GRACEFUL_STOP_TIMEOUT, child.wait()).await {
            Ok(result) => result,
            Err(_) => {
                let _ = child.start_kill();
                child.wait().await
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = GRACEFUL_STOP_TIMEOUT;
        let _ = child.start_kill();
        child.wait().await
    }
}

async fn read_stream<R: AsyncRead + Unpin>(
    reader: R,
    stream: LogStream,
    tx: mpsc::Sender<LineMsg>,
) {
    let mut reader = BufReader::new(reader);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        let mut limited = (&mut reader).take(MAX_LINE_BYTES as u64);
        match limited.read_until(b'\n', &mut buf).await {
            Ok(0) => break,
            Ok(_) => {
                let mut end = buf.len();
                if end > 0 && buf[end - 1] == b'\n' {
                    end -= 1;
                }
                if end > 0 && buf[end - 1] == b'\r' {
                    end -= 1;
                }
                let stripped = strip_ansi_escapes::strip(&buf[..end]);
                let text = String::from_utf8_lossy(&stripped).into_owned();
                if tx.send((stream, text)).await.is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}

fn make_entry(run_id: &str, next_seq: &mut u64, stream: LogStream, text: String) -> RunLogEntry {
    let seq = *next_seq;
    *next_seq += 1;
    RunLogEntry {
        run_id: run_id.to_string(),
        seq,
        stream,
        text,
        ts: crate::state::now_timestamp(),
    }
}

fn emit_log_event(events: &broadcast::Sender<CoreEvent>, entry: &RunLogEntry) {
    let _ = events.send(CoreEvent::RunLog {
        entry: entry.clone(),
    });
}

async fn flush_logs(store: &Arc<Store>, pending: &mut Vec<RunLogEntry>) {
    if pending.is_empty() {
        return;
    }
    let batch = std::mem::take(pending);
    let store = store.clone();
    match tokio::task::spawn_blocking(move || store.append_run_logs(&batch)).await {
        Ok(Ok(())) => {}
        Ok(Err(err)) => eprintln!("[jysnexus] falha ao persistir logs de execução: {err}"),
        Err(err) => eprintln!("[jysnexus] tarefa de persistência de logs falhou: {err}"),
    }
}

async fn log_pump(
    store: Arc<Store>,
    events: broadcast::Sender<CoreEvent>,
    run_id: String,
    mut rx: mpsc::Receiver<LineMsg>,
) {
    let mut pending: Vec<RunLogEntry> = Vec::new();
    let mut next_seq: u64 = 0;
    let mut persisted_output = 0usize;
    let mut truncated = false;
    let mut interval = tokio::time::interval(LOG_FLUSH_INTERVAL);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
        tokio::select! {
            biased;
            msg = rx.recv() => {
                match msg {
                    Some((stream, text)) => {
                        if !truncated && persisted_output < MAX_PERSISTED_LINES {
                            let entry = make_entry(&run_id, &mut next_seq, stream, text);
                            emit_log_event(&events, &entry);
                            pending.push(entry);
                            persisted_output += 1;
                        } else if !truncated {
                            truncated = true;
                            let notice = make_entry(
                                &run_id,
                                &mut next_seq,
                                LogStream::System,
                                TRUNCATION_NOTICE.to_string(),
                            );
                            emit_log_event(&events, &notice);
                            pending.push(notice);

                            let entry = make_entry(&run_id, &mut next_seq, stream, text);
                            emit_log_event(&events, &entry);
                        } else {
                            let entry = make_entry(&run_id, &mut next_seq, stream, text);
                            emit_log_event(&events, &entry);
                        }
                    }
                    None => break,
                }
            }
            _ = interval.tick() => {
                flush_logs(&store, &mut pending).await;
            }
        }
        if pending.len() >= LOG_BATCH_SIZE {
            flush_logs(&store, &mut pending).await;
        }
    }
    flush_logs(&store, &mut pending).await;
}

async fn finalize_run(
    inner: &Arc<Inner>,
    mut run: RunRecord,
    status: RunStatus,
    exit_code: Option<i32>,
    final_tx: &watch::Sender<Option<RunRecord>>,
) {
    run.status = status;
    run.exit_code = exit_code;
    run.ended_at = Some(crate::state::now_timestamp());

    // Libera o slot da ferramenta antes de atualizar o SQLite e emitir `RunStatus`
    // para que reinícios imediatos após observar estado terminal não recebam `AlreadyRunning`.
    begin_finalize(inner, &run.id);

    let store = inner.store.clone();
    let record = run.clone();
    match tokio::task::spawn_blocking(move || store.update_run(&record)).await {
        Ok(Ok(())) => {}
        Ok(Err(err)) => eprintln!("[jysnexus] falha ao atualizar status final da execução: {err}"),
        Err(err) => eprintln!("[jysnexus] tarefa de finalização da execução falhou: {err}"),
    }
    let _ = inner.events.send(CoreEvent::RunStatus { run: run.clone() });
    finish_finalize(inner, &run.id);
    let _ = final_tx.send(Some(run));
}

/// Logs persistidos de uma execução (usado pela fachada).
pub fn logs_for_run(store: &Store, run_id: &str) -> Result<Vec<RunLogEntry>> {
    store.get_run_logs(run_id)
}
