//! Execução de ferramentas, resolução de `argv[0]` e gerenciamento de processos (T2).
//! Contrato: `docs/arquitetura.md` §5.

use crate::error::{CoreError, Result};
use crate::model::{
    ApprovalRequest, CoreEvent, LogStream, ResolvedCommand, RunLogEntry, RunRecord, RunRequest,
    RunStatus, StartRunOutcome, TargetOs, Tool,
};
use crate::paths;
use crate::state::Store;
use command_group::{AsyncCommandGroup, AsyncGroupChild};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::sync::{broadcast, mpsc, oneshot, watch};
use uuid::Uuid;

/// Limite de execuções simultâneas (de ferramentas diferentes).
pub const MAX_ACTIVE_RUNS: usize = 8;

/// Capacidade do ring buffer em memória por execução.
const RING_BUFFER_LINES: usize = 10_000;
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

// ---------------------------------------------------------------------------
// Resolução de cwd e argv[0] (docs/arquitetura.md §5.1.1)
// ---------------------------------------------------------------------------

/// Resolve `commands.<so>.cwd` (ou `"."`) contra `tool_dir`, exigindo diretório existente dentro dela.
pub fn resolve_cwd(tool_dir: &Path, cwd: &str) -> Result<PathBuf> {
    if !paths::is_valid_relative_path(cwd, true) {
        return Err(CoreError::CwdInvalid(format!(
            "caminho relativo de cwd inválido: {cwd:?}"
        )));
    }
    let tool_canon = dunce::canonicalize(tool_dir)
        .map_err(|err| CoreError::CwdInvalid(format!("pasta da ferramenta inacessível: {err}")))?;
    let candidate = if cwd == "." {
        tool_canon.clone()
    } else {
        let mut path = tool_canon.clone();
        for segment in cwd.split('/') {
            path.push(segment);
        }
        path
    };
    let resolved = dunce::canonicalize(&candidate)
        .map_err(|err| CoreError::CwdInvalid(format!("cwd {cwd:?} inacessível: {err}")))?;
    if !resolved.starts_with(&tool_canon) {
        return Err(CoreError::CwdInvalid(format!(
            "cwd {cwd:?} escapa da pasta da ferramenta"
        )));
    }
    if !resolved.is_dir() {
        return Err(CoreError::CwdInvalid(format!(
            "cwd {cwd:?} não é um diretório"
        )));
    }
    Ok(resolved)
}

/// Resolve `raw_argv[0]` e `cwd` conforme `docs/arquitetura.md` §5.1.1 para o SO atual.
///
/// - nome simples: somente via `PATH`;
/// - relativo (contém separador ou começa com `./`, `.\\`, `../`): relativo ao `cwd` resolvido,
///   confinado a `tool_dir`; Windows testa `.exe`/`.com`, Linux exige bit `x`;
/// - absoluto: usado como está, com verificação de executabilidade.
pub fn resolve_argv_for_tool(
    tool_dir: &Path,
    raw_argv: &[String],
    cwd: &str,
) -> Result<ResolvedCommand> {
    if raw_argv.is_empty() {
        return Err(CoreError::InvalidArgs("argv vazio".into()));
    }
    if raw_argv.iter().any(|token| token.contains('\0')) {
        return Err(CoreError::InvalidArgs(
            "argumento contém caractere NUL".into(),
        ));
    }
    let program = raw_argv[0].as_str();
    if program.is_empty() {
        return Err(CoreError::InvalidArgs("programa vazio".into()));
    }
    let cwd_abs = resolve_cwd(tool_dir, cwd)?;
    let tool_canon = dunce::canonicalize(tool_dir)
        .map_err(|err| CoreError::CwdInvalid(format!("pasta da ferramenta inacessível: {err}")))?;

    let resolved_program = if Path::new(program).is_absolute() {
        resolve_absolute(program)?
    } else if is_simple_name(program) {
        resolve_simple_name(program)?
    } else {
        resolve_relative(&tool_canon, &cwd_abs, program)?
    };

    Ok(ResolvedCommand {
        program: path_to_string(resolved_program),
        args: raw_argv[1..].to_vec(),
        cwd: path_to_string(cwd_abs),
    })
}

/// Resolve o comando do SO atual para a ferramenta (`for_mcp = true` usa `mcp` ou, se ausente, `run`).
pub fn resolve_tool_command(tool: &Tool, for_mcp: bool) -> Result<ResolvedCommand> {
    let os = TargetOs::current().ok_or_else(|| {
        CoreError::UnsupportedOs("sistema operacional não suportado nativamente".into())
    })?;
    let os_commands = tool.commands.for_os(os).ok_or_else(|| {
        CoreError::UnsupportedOs(format!(
            "ferramenta {} sem comando para {}",
            tool.id,
            os.key()
        ))
    })?;
    let argv = if for_mcp {
        os_commands.mcp_or_run()
    } else {
        os_commands.run_command()
    }
    .ok_or_else(|| {
        CoreError::UnsupportedOs(format!(
            "ferramenta {} sem comando {} para {}",
            tool.id,
            if for_mcp { "MCP" } else { "run" },
            os.key()
        ))
    })?;
    resolve_argv_for_tool(&tool.dir, argv, os_commands.cwd_or_dot())
}

fn is_simple_name(program: &str) -> bool {
    if program == "." || program == ".." {
        return false;
    }
    !program.contains('/') && !program.contains('\\')
}

fn path_to_string(path: impl AsRef<Path>) -> String {
    path.as_ref().to_string_lossy().into_owned()
}

fn normalize_lexical(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => out.push(prefix.as_os_str()),
            Component::RootDir => out.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(part) => out.push(part),
        }
    }
    out
}

#[cfg(windows)]
fn has_extension_ci(program: &str, ext: &str) -> bool {
    program.to_ascii_lowercase().ends_with(ext)
}

#[cfg(windows)]
fn append_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}

#[cfg(windows)]
fn native_pathexts() -> Vec<String> {
    let mut exts: Vec<String> = Vec::new();
    if let Some(raw) = std::env::var_os("PATHEXT") {
        if let Some(raw) = raw.to_str() {
            for part in raw.split(';') {
                let ext = part.trim().to_ascii_lowercase();
                if (ext == ".exe" || ext == ".com") && !exts.contains(&ext) {
                    exts.push(ext);
                }
            }
        }
    }
    if exts.is_empty() {
        exts.push(".exe".into());
        exts.push(".com".into());
    }
    exts
}

#[cfg(windows)]
fn path_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            if !dir.as_os_str().is_empty() {
                dirs.push(dir);
            }
        }
    }
    dirs
}

#[cfg(windows)]
fn absolutize(path: PathBuf) -> PathBuf {
    if let Ok(canon) = dunce::canonicalize(&path) {
        return canon;
    }
    if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(&path))
            .unwrap_or(path)
    }
}

#[cfg(windows)]
fn resolve_simple_name(name: &str) -> Result<PathBuf> {
    let exts = native_pathexts();
    let lower = name.to_ascii_lowercase();
    let candidates: Vec<String> = if lower.ends_with(".exe") || lower.ends_with(".com") {
        vec![name.to_string()]
    } else {
        exts.iter().map(|ext| format!("{name}{ext}")).collect()
    };
    let dirs = path_search_dirs();
    for dir in &dirs {
        for cand_name in &candidates {
            let cand = dir.join(cand_name);
            if std::fs::metadata(&cand)
                .map(|meta| meta.is_file())
                .unwrap_or(false)
            {
                return Ok(absolutize(cand));
            }
        }
    }

    // Extensões não nativas (.bat/.cmd/.ps1 etc.) ou arquivo sem extensão existente:
    // rejeita explicitamente em vez de tentar via shell.
    let mut disallowed = vec![name.to_string()];
    if !lower.contains('.') {
        disallowed.push(format!("{name}.bat"));
        disallowed.push(format!("{name}.cmd"));
        disallowed.push(format!("{name}.ps1"));
    }
    for dir in &dirs {
        for cand_name in &disallowed {
            if std::fs::metadata(dir.join(cand_name))
                .map(|meta| meta.is_file())
                .unwrap_or(false)
            {
                return Err(CoreError::ProgramNotExecutable(name.to_string()));
            }
        }
    }
    Err(CoreError::ProgramNotFound(name.to_string()))
}

#[cfg(windows)]
fn require_absolute_file(path: &Path, program: &str) -> Result<PathBuf> {
    match std::fs::metadata(path) {
        Ok(meta) if meta.is_file() => Ok(path.to_path_buf()),
        Ok(_) => Err(CoreError::ProgramNotExecutable(program.to_string())),
        Err(_) => Err(CoreError::ProgramNotFound(program.to_string())),
    }
}

#[cfg(windows)]
fn resolve_absolute(program: &str) -> Result<PathBuf> {
    let raw = PathBuf::from(program);
    if has_extension_ci(program, ".exe") || has_extension_ci(program, ".com") {
        return require_absolute_file(&raw, program);
    }
    let mut found_not_exec = false;
    for ext in [".exe", ".com"] {
        let cand = append_suffix(&raw, ext);
        match std::fs::metadata(&cand) {
            Ok(meta) if meta.is_file() => return Ok(cand),
            Ok(_) => found_not_exec = true,
            Err(_) => {}
        }
    }
    match std::fs::metadata(&raw) {
        Ok(_) => Err(CoreError::ProgramNotExecutable(program.to_string())),
        Err(_) if found_not_exec => Err(CoreError::ProgramNotExecutable(program.to_string())),
        Err(_) => Err(CoreError::ProgramNotFound(program.to_string())),
    }
}

#[cfg(windows)]
fn resolve_relative(tool_canon: &Path, cwd_abs: &Path, program: &str) -> Result<PathBuf> {
    let raw = cwd_abs.join(program);
    let raw_norm = normalize_lexical(&raw);
    if !raw_norm.starts_with(tool_canon) {
        return Err(CoreError::ProgramEscapesTool(program.to_string()));
    }

    if has_extension_ci(program, ".exe") || has_extension_ci(program, ".com") {
        return match std::fs::metadata(&raw) {
            Ok(meta) => {
                let canon = dunce::canonicalize(&raw)
                    .map_err(|_| CoreError::ProgramNotFound(program.to_string()))?;
                if !canon.starts_with(tool_canon) {
                    return Err(CoreError::ProgramEscapesTool(program.to_string()));
                }
                if meta.is_file() {
                    Ok(canon)
                } else {
                    Err(CoreError::ProgramNotExecutable(program.to_string()))
                }
            }
            Err(_) => Err(CoreError::ProgramNotFound(program.to_string())),
        };
    }

    let mut found_but_not_exec = false;
    for ext in [".exe", ".com"] {
        let cand = append_suffix(&raw, ext);
        let cand_norm = normalize_lexical(&cand);
        if !cand_norm.starts_with(tool_canon) {
            return Err(CoreError::ProgramEscapesTool(program.to_string()));
        }
        match std::fs::metadata(&cand) {
            Ok(meta) => {
                let canon = dunce::canonicalize(&cand)
                    .map_err(|_| CoreError::ProgramNotFound(program.to_string()))?;
                if !canon.starts_with(tool_canon) {
                    return Err(CoreError::ProgramEscapesTool(program.to_string()));
                }
                if meta.is_file() {
                    return Ok(canon);
                }
                found_but_not_exec = true;
            }
            Err(_) => {}
        }
    }

    match std::fs::metadata(&raw) {
        Ok(_) => {
            let canon = dunce::canonicalize(&raw)
                .map_err(|_| CoreError::ProgramNotFound(program.to_string()))?;
            if !canon.starts_with(tool_canon) {
                return Err(CoreError::ProgramEscapesTool(program.to_string()));
            }
            // Existe, mas sem extensão nativa ou com extensão não executável direta.
            Err(CoreError::ProgramNotExecutable(program.to_string()))
        }
        Err(_) => {
            if found_but_not_exec {
                Err(CoreError::ProgramNotExecutable(program.to_string()))
            } else {
                Err(CoreError::ProgramNotFound(program.to_string()))
            }
        }
    }
}

#[cfg(unix)]
fn is_executable(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.is_file() && (meta.permissions().mode() & 0o111) != 0
}

#[cfg(unix)]
fn absolutize(path: PathBuf) -> PathBuf {
    if let Ok(canon) = dunce::canonicalize(&path) {
        return canon;
    }
    if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(&path))
            .unwrap_or(path)
    }
}

#[cfg(unix)]
fn resolve_simple_name(name: &str) -> Result<PathBuf> {
    let mut found_not_exec = false;
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            if dir.as_os_str().is_empty() {
                continue;
            }
            let cand = dir.join(name);
            match std::fs::metadata(&cand) {
                Ok(meta) if meta.is_file() => {
                    if is_executable(&meta) {
                        return Ok(absolutize(cand));
                    }
                    found_not_exec = true;
                }
                Ok(_) => {}
                Err(_) => {}
            }
        }
    }
    if found_not_exec {
        Err(CoreError::ProgramNotExecutable(name.to_string()))
    } else {
        Err(CoreError::ProgramNotFound(name.to_string()))
    }
}

#[cfg(unix)]
fn resolve_absolute(program: &str) -> Result<PathBuf> {
    let path = PathBuf::from(program);
    match std::fs::metadata(&path) {
        Ok(meta) if is_executable(&meta) => Ok(path),
        Ok(_) => Err(CoreError::ProgramNotExecutable(program.to_string())),
        Err(_) => Err(CoreError::ProgramNotFound(program.to_string())),
    }
}

#[cfg(unix)]
fn resolve_relative(tool_canon: &Path, cwd_abs: &Path, program: &str) -> Result<PathBuf> {
    let raw = cwd_abs.join(program);
    let raw_norm = normalize_lexical(&raw);
    if !raw_norm.starts_with(tool_canon) {
        return Err(CoreError::ProgramEscapesTool(program.to_string()));
    }
    match std::fs::metadata(&raw) {
        Ok(meta) => {
            let canon = dunce::canonicalize(&raw)
                .map_err(|_| CoreError::ProgramNotFound(program.to_string()))?;
            if !canon.starts_with(tool_canon) {
                return Err(CoreError::ProgramEscapesTool(program.to_string()));
            }
            if !meta.is_file() || !is_executable(&meta) {
                return Err(CoreError::ProgramNotExecutable(program.to_string()));
            }
            Ok(canon)
        }
        Err(_) => Err(CoreError::ProgramNotFound(program.to_string())),
    }
}

#[cfg(not(any(windows, unix)))]
fn resolve_simple_name(_name: &str) -> Result<PathBuf> {
    Err(CoreError::UnsupportedOs(
        "resolução de programa não suportada neste SO".into(),
    ))
}

#[cfg(not(any(windows, unix)))]
fn resolve_absolute(_program: &str) -> Result<PathBuf> {
    Err(CoreError::UnsupportedOs(
        "resolução de programa não suportada neste SO".into(),
    ))
}

#[cfg(not(any(windows, unix)))]
fn resolve_relative(_tool_canon: &Path, _cwd_abs: &Path, _program: &str) -> Result<PathBuf> {
    Err(CoreError::UnsupportedOs(
        "resolução de programa não suportada neste SO".into(),
    ))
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
}

struct ActiveRun {
    tool_id: String,
    stop_tx: Option<oneshot::Sender<()>>,
    final_rx: watch::Receiver<Option<RunRecord>>,
}

/// Gerenciador de execuções ativas. T2 substitui a representação interna mantendo esta API pública.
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

    /// Inicia a execução ou retorna `ApprovalRequired` sem iniciar nada.
    ///
    /// Valida argumentos CLI (`manifest::build_cli_args`), interface e comando; verifica aprovação
    /// pelo `tool.fingerprint`; monta o `ResolvedCommand` (programa absoluto + args).
    pub async fn start(&self, tool: &Tool, request: RunRequest) -> Result<StartRunOutcome> {
        let command = prepare_command(tool, &request)?;
        let store = self.inner.store.clone();
        let tool_id = tool.id.clone();
        let fingerprint = tool.fingerprint.clone();
        let approved =
            tokio::task::spawn_blocking(move || store.is_approved(&tool_id, &fingerprint))
                .await
                .map_err(join_error)??;
        if !approved {
            return Ok(StartRunOutcome::ApprovalRequired {
                approval: approval_request(tool, &command),
            });
        }
        let record = self.launch(tool, command).await?;
        Ok(StartRunOutcome::Started { run: record })
    }

    /// Grava a aprovação para o fingerprint atual e inicia a execução.
    pub async fn confirm_and_start(&self, tool: &Tool, request: RunRequest) -> Result<RunRecord> {
        let command = prepare_command(tool, &request)?;
        let store = self.inner.store.clone();
        let tool_id = tool.id.clone();
        let fingerprint = tool.fingerprint.clone();
        tokio::task::spawn_blocking(move || store.approve(&tool_id, &fingerprint))
            .await
            .map_err(join_error)??;
        self.launch(tool, command).await
    }

    async fn launch(&self, tool: &Tool, command: ResolvedCommand) -> Result<RunRecord> {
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
                tool_version: tool.version.clone(),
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
            guard
                .runs
                .get_mut(run_id)
                .map(|active| (active.stop_tx.take(), active.final_rx.clone()))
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
            // Se a tarefa sumiu sem registro final, tenta limpar e cair no banco.
            let mut guard = self.inner.active.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(active) = guard.runs.remove(run_id) {
                if guard
                    .by_tool
                    .get(&active.tool_id)
                    .is_some_and(|id| id == run_id)
                {
                    guard.by_tool.remove(&active.tool_id);
                }
            }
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
                if guard.runs.is_empty() {
                    break;
                }
                let mut waits = Vec::with_capacity(guard.runs.len());
                for (run_id, active) in guard.runs.iter_mut() {
                    if let Some(tx) = active.stop_tx.take() {
                        let _ = tx.send(());
                    }
                    waits.push((run_id.clone(), active.final_rx.clone()));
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

fn prepare_command(tool: &Tool, request: &RunRequest) -> Result<ResolvedCommand> {
    let extra_args = match tool.interfaces.cli.as_ref() {
        Some(cli) => crate::manifest::build_cli_args(cli, &request.args)?,
        None => Vec::new(),
    };
    let mut command = resolve_tool_command(tool, false)?;
    command.args.extend(extra_args);
    Ok(command)
}

fn approval_request(tool: &Tool, command: &ResolvedCommand) -> ApprovalRequest {
    ApprovalRequest {
        tool_id: tool.id.clone(),
        tool_name: tool.name.clone(),
        tool_version: tool.version.clone(),
        fingerprint: tool.fingerprint.clone(),
        command: command.clone(),
        permissions: tool.permissions.clone(),
        interfaces: tool.interfaces.kinds(),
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
        match reader.read_until(b'\n', &mut buf).await {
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

fn push_ring_and_event(
    ring: &mut VecDeque<RunLogEntry>,
    events: &broadcast::Sender<CoreEvent>,
    entry: &RunLogEntry,
) {
    ring.push_back(entry.clone());
    if ring.len() > RING_BUFFER_LINES {
        ring.pop_front();
    }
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
    let _ = tokio::task::spawn_blocking(move || store.append_run_logs(&batch)).await;
}

async fn log_pump(
    store: Arc<Store>,
    events: broadcast::Sender<CoreEvent>,
    run_id: String,
    mut rx: mpsc::Receiver<LineMsg>,
) {
    let mut ring: VecDeque<RunLogEntry> = VecDeque::new();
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
                            push_ring_and_event(&mut ring, &events, &entry);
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
                            push_ring_and_event(&mut ring, &events, &notice);
                            pending.push(notice);
                        } else {
                            // Após truncar, a saída continua visível ao vivo (eventos/ring),
                            // mas não é mais persistida.
                            let entry = make_entry(&run_id, &mut next_seq, stream, text);
                            push_ring_and_event(&mut ring, &events, &entry);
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
    drop(ring);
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

    let store = inner.store.clone();
    let record = run.clone();
    let _ = tokio::task::spawn_blocking(move || store.update_run(&record)).await;
    let _ = inner.events.send(CoreEvent::RunStatus { run: run.clone() });
    release_active(inner, &run.id);
    let _ = final_tx.send(Some(run));
}

/// Logs persistidos de uma execução (usado pela fachada).
pub fn logs_for_run(store: &Store, run_id: &str) -> Result<Vec<RunLogEntry>> {
    store.get_run_logs(run_id)
}
