//! Testes de integração do RunManager (execução, aprovação, logs, stop, limites).

use jysnexus_core::execution::{logs_for_run, RunManager};
use jysnexus_core::model::{
    Commands, CoreEvent, Interfaces, Manifest, OsCommands, Permission, RunRecord, RunRequest,
    RunStatus, StartRunOutcome, Tool, UserType,
};
use jysnexus_core::state::Store;
use jysnexus_core::CoreError;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::broadcast;

fn python() -> &'static str {
    if cfg!(windows) {
        "python"
    } else {
        "python3"
    }
}

fn make_tool_with_cwd(
    dir: &Path,
    id: &str,
    argv: Vec<String>,
    cwd: &str,
    fingerprint: &str,
) -> Tool {
    let os_commands = OsCommands {
        run: Some(argv),
        mcp: None,
        cwd: Some(cwd.to_string()),
    };
    let commands = Commands {
        windows: Some(os_commands.clone()),
        linux: Some(os_commands),
    };
    let interfaces = Interfaces::default();
    let manifest = Manifest {
        schema_version: 1,
        id: id.to_string(),
        name: id.to_string(),
        description: "ferramenta de teste".to_string(),
        version: "0.1.0".to_string(),
        category: "testes".to_string(),
        users: vec![UserType::Human],
        requirements: vec![],
        commands: commands.clone(),
        permissions: vec![Permission::FilesystemRead],
        interfaces: interfaces.clone(),
    };
    Tool {
        id: id.to_string(),
        name: id.to_string(),
        description: "ferramenta de teste".to_string(),
        version: "0.1.0".to_string(),
        category: "testes".to_string(),
        users: vec![UserType::Human],
        requirements: vec![],
        commands,
        permissions: vec![Permission::FilesystemRead],
        interfaces,
        manifest,
        dir: dir.to_path_buf(),
        fingerprint: fingerprint.to_string(),
        warnings: vec![],
    }
}

fn make_tool(dir: &Path, id: &str, argv: Vec<String>, fingerprint: &str) -> Tool {
    make_tool_with_cwd(dir, id, argv, ".", fingerprint)
}

fn python_script_tool(dir: &Path, id: &str, script: &str) -> Tool {
    make_tool(
        dir,
        id,
        vec![python().to_string(), "-c".to_string(), script.to_string()],
        "fp-1",
    )
}

async fn wait_terminal(store: &Store, run_id: &str) -> RunRecord {
    let deadline = Instant::now() + Duration::from_secs(40);
    loop {
        if let Some(record) = store.get_run(run_id).unwrap() {
            if record.status.is_terminal() {
                return record;
            }
        }
        assert!(
            Instant::now() < deadline,
            "timeout aguardando execução {run_id} terminar"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

async fn wait_for_log(store: &Store, run_id: &str, needle: &str) -> String {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if let Ok(logs) = store.get_run_logs(run_id) {
            for entry in logs {
                if entry.text.contains(needle) {
                    return entry.text;
                }
            }
        }
        assert!(
            Instant::now() < deadline,
            "timeout aguardando log contendo {needle:?} em {run_id}"
        );
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
}

fn setup() -> (
    tempfile::TempDir,
    tempfile::TempDir,
    Arc<Store>,
    RunManager,
    broadcast::Sender<CoreEvent>,
) {
    let tool_tmp = tempfile::tempdir().unwrap();
    let data_tmp = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&data_tmp.path().join("jysnexus.db")).unwrap());
    let (events, _) = broadcast::channel(4096);
    let manager = RunManager::new(store.clone(), events.clone()).unwrap();
    (tool_tmp, data_tmp, store, manager, events)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn aprovacao_obrigatoria_e_execucao_bem_sucedida() {
    let (tools, _data, store, manager, _events) = setup();
    let tool = python_script_tool(
        tools.path(),
        "ola",
        "print('ola-mundo'); import sys; sys.stdout.flush()",
    );

    let outcome = manager.start(&tool, RunRequest::default()).await.unwrap();
    let approval = match outcome {
        StartRunOutcome::ApprovalRequired { approval } => approval,
        other => panic!("esperava ApprovalRequired, veio {other:?}"),
    };
    assert_eq!(approval.tool_id, "ola");
    assert_eq!(approval.fingerprint, "fp-1");
    assert_eq!(approval.permissions, vec![Permission::FilesystemRead]);
    assert!(Path::new(&approval.command.program).is_absolute());
    assert!(approval.command.program.to_lowercase().contains("python"));
    assert!(Path::new(&approval.command.cwd).is_absolute());
    assert_eq!(
        approval.command.cwd,
        dunce::canonicalize(tools.path()).unwrap().to_string_lossy()
    );
    // Nada iniciado nem registrado antes da aprovação.
    assert_eq!(store.latest_run_for_tool("ola").unwrap(), None);
    assert!(!store.is_approved("ola", "fp-1").unwrap());
    assert!(!manager.is_running("ola"));

    let started = manager
        .confirm_and_start(&tool, RunRequest::default())
        .await
        .unwrap();
    assert_eq!(started.tool_id, "ola");
    assert_eq!(started.status, RunStatus::Running);
    assert!(store.is_approved("ola", "fp-1").unwrap());
    assert!(manager.is_running("ola"));
    let finished = wait_terminal(&store, &started.id).await;
    assert_eq!(finished.status, RunStatus::Exited);
    assert_eq!(finished.exit_code, Some(0));
    assert!(finished.ended_at.is_some());
    assert!(!manager.is_running("ola"));

    let logs = logs_for_run(&store, &started.id).unwrap();
    assert!(logs
        .iter()
        .any(|l| l.text.contains("ola-mundo") && l.stream == jysnexus_core::LogStream::Stdout));
    assert!(store.latest_run_for_tool("ola").unwrap().unwrap().id == started.id);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn eventos_run_log_e_run_status() {
    let (tools, _data, store, manager, events) = setup();
    let tool = python_script_tool(
        tools.path(),
        "eventos",
        "print('linha-evento'); import sys; sys.stdout.flush()",
    );
    store.approve("eventos", "fp-1").unwrap();
    let mut rx = events.subscribe();

    let started = match manager.start(&tool, RunRequest::default()).await.unwrap() {
        StartRunOutcome::Started { run } => run,
        other => panic!("esperava Started, veio {other:?}"),
    };
    let mut saw_log = false;
    let mut saw_running = false;
    let mut final_record = None;
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        let event = match tokio::time::timeout(Duration::from_millis(500), rx.recv()).await {
            Ok(Ok(event)) => event,
            Ok(Err(broadcast::error::RecvError::Lagged(_))) => continue,
            Ok(Err(broadcast::error::RecvError::Closed)) => break,
            Err(_) => continue,
        };
        match event {
            CoreEvent::RunLog { entry } => {
                if entry.run_id == started.id && entry.text.contains("linha-evento") {
                    saw_log = true;
                }
            }
            CoreEvent::RunStatus { run } => {
                if run.id != started.id {
                    continue;
                }
                if run.status == RunStatus::Running {
                    saw_running = true;
                }
                if run.status.is_terminal() {
                    final_record = Some(run);
                    break;
                }
            }
            CoreEvent::ToolsChanged { .. } | CoreEvent::OrganizationChanged { .. } => {}
        }
    }
    assert!(saw_running, "evento RunStatus running não observado");
    assert!(saw_log, "evento RunLog não observado");
    let final_record = final_record.expect("evento RunStatus final não observado");
    assert_eq!(final_record.status, RunStatus::Exited);
    assert_eq!(final_record.exit_code, Some(0));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stdout_stderr_ansi_e_exit_nao_zero() {
    let (tools, _data, store, manager, _events) = setup();
    let tool = python_script_tool(
        tools.path(),
        "erro",
        r#"import sys; print("\x1b[31mvermelho\x1b[0m"); print("erro-x", file=sys.stderr); sys.exit(3)"#,
    );
    store.approve("erro", "fp-1").unwrap();
    let started = match manager.start(&tool, RunRequest::default()).await.unwrap() {
        StartRunOutcome::Started { run } => run,
        other => panic!("esperava Started, veio {other:?}"),
    };
    let finished = wait_terminal(&store, &started.id).await;
    assert_eq!(finished.status, RunStatus::Failed);
    assert_eq!(finished.exit_code, Some(3));

    let logs = logs_for_run(&store, &started.id).unwrap();
    let stdout: Vec<&str> = logs
        .iter()
        .filter(|l| l.stream == jysnexus_core::LogStream::Stdout)
        .map(|l| l.text.as_str())
        .collect();
    let stderr: Vec<&str> = logs
        .iter()
        .filter(|l| l.stream == jysnexus_core::LogStream::Stderr)
        .map(|l| l.text.as_str())
        .collect();
    assert_eq!(stdout, vec!["vermelho"]);
    assert_eq!(stderr, vec!["erro-x"]);
    assert!(logs.iter().all(|l| !l.text.contains('\u{1b}')));
    // seq estritamente crescente.
    for pair in logs.windows(2) {
        assert!(pair[0].seq < pair[1].seq);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn comando_inexistente_cwd_invalido_e_so_sem_comando() {
    let (tools, _data, _store, manager, _events) = setup();

    let missing = make_tool(
        tools.path(),
        "falta",
        vec!["jys-programa-que-nao-existe-999".to_string()],
        "fp-1",
    );
    let err = manager
        .start(&missing, RunRequest::default())
        .await
        .unwrap_err();
    assert_eq!(err.code(), "program_not_found");

    let tool_cwd = make_tool_with_cwd(
        tools.path(),
        "cwd-ruim",
        vec![
            python().to_string(),
            "-c".to_string(),
            "print(1)".to_string(),
        ],
        "..",
        "fp-1",
    );
    let err = manager
        .start(&tool_cwd, RunRequest::default())
        .await
        .unwrap_err();
    assert_eq!(err.code(), "cwd_invalid");

    let mut sem_os = make_tool(
        tools.path(),
        "sem-os",
        vec![
            python().to_string(),
            "-c".to_string(),
            "print(1)".to_string(),
        ],
        "fp-1",
    );
    sem_os.commands = Commands::default();
    let err = manager
        .start(&sem_os, RunRequest::default())
        .await
        .unwrap_err();
    assert_eq!(err.code(), "unsupported_os");

    let err = manager.stop("run-inexistente").await.unwrap_err();
    assert_eq!(err.code(), "run_not_found");
    assert!(matches!(err, CoreError::RunNotFound(_)));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn argumentos_com_espacos_e_metacaracteres_sao_literais() {
    let (tools, _data, store, manager, _events) = setup();
    let script = r#"import sys; print("|".join(sys.argv[1:]))"#;
    let literal_args = vec![
        "a b".to_string(),
        "&&".to_string(),
        "|".to_string(),
        ";".to_string(),
        "$(echo pwned)".to_string(),
        "`echo pwned`".to_string(),
        "> arquivo.txt".to_string(),
        "%PATH%".to_string(),
    ];
    let mut argv = vec![python().to_string(), "-c".to_string(), script.to_string()];
    argv.extend(literal_args.clone());
    let tool = make_tool(tools.path(), "literal", argv, "fp-1");
    store.approve("literal", "fp-1").unwrap();
    let started = match manager.start(&tool, RunRequest::default()).await.unwrap() {
        StartRunOutcome::Started { run } => run,
        other => panic!("esperava Started, veio {other:?}"),
    };
    let finished = wait_terminal(&store, &started.id).await;
    assert_eq!(finished.status, RunStatus::Exited);
    assert_eq!(finished.exit_code, Some(0));

    let logs = logs_for_run(&store, &started.id).unwrap();
    let stdout: Vec<String> = logs
        .into_iter()
        .filter(|l| l.stream == jysnexus_core::LogStream::Stdout)
        .map(|l| l.text)
        .collect();
    assert_eq!(stdout, vec![literal_args.join("|")]);
    assert!(!tools.path().join("arquivo.txt").exists());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn uma_execucao_por_ferramenta_e_limite_global() {
    let (tools, _data, store, manager, _events) = setup();
    let sleep_script = "import time; time.sleep(60)";
    let tool = python_script_tool(tools.path(), "dorme", sleep_script);
    store.approve("dorme", "fp-1").unwrap();

    let first = match manager.start(&tool, RunRequest::default()).await.unwrap() {
        StartRunOutcome::Started { run } => run,
        other => panic!("esperava Started, veio {other:?}"),
    };
    assert!(manager.is_running("dorme"));
    let err = manager
        .start(&tool, RunRequest::default())
        .await
        .unwrap_err();
    assert_eq!(err.code(), "already_running");
    let stopped = manager.stop(&first.id).await.unwrap();
    assert_eq!(stopped.status, RunStatus::Stopped);
    assert!(stopped.ended_at.is_some());
    assert!(!manager.is_running("dorme"));

    // Pode reiniciar depois de parar.
    let second = match manager.start(&tool, RunRequest::default()).await.unwrap() {
        StartRunOutcome::Started { run } => run,
        other => panic!("esperava Started, veio {other:?}"),
    };
    manager.stop(&second.id).await.unwrap();

    // Limite global de 8 execuções ativas.
    let mut active_ids = Vec::new();
    for i in 0..8 {
        let id = format!("global-{i}");
        let t = python_script_tool(tools.path(), &id, sleep_script);
        store.approve(&id, "fp-1").unwrap();
        match manager.start(&t, RunRequest::default()).await.unwrap() {
            StartRunOutcome::Started { run } => active_ids.push((id, run.id)),
            other => panic!("esperava Started para {id}, veio {other:?}"),
        }
    }
    let ninth = python_script_tool(tools.path(), "global-8", sleep_script);
    store.approve("global-8", "fp-1").unwrap();
    let err = manager
        .start(&ninth, RunRequest::default())
        .await
        .unwrap_err();
    assert_eq!(err.code(), "too_many_runs");
    assert!(matches!(err, CoreError::TooManyRuns(8)));

    manager.shutdown().await;
    for (tool_id, run_id) in &active_ids {
        assert!(!manager.is_running(tool_id), "slots deveriam estar livres");
        let rec = store.get_run(run_id).unwrap().unwrap();
        assert_eq!(rec.status, RunStatus::Stopped);
        assert!(rec.ended_at.is_some());
    }
    assert!(!manager.is_running("global-8"));
}

#[cfg(windows)]
fn process_alive(pid: u32) -> bool {
    let filter = format!("PID eq {pid}");
    let output = std::process::Command::new("tasklist")
        .args(["/FI", &filter, "/NH", "/FO", "CSV"])
        .output()
        .expect("tasklist");
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout.contains(&format!("\"{pid}\""))
}

#[cfg(unix)]
fn process_alive(pid: u32) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_encerra_arvore_de_processos() {
    let (tools, _data, store, manager, _events) = setup();
    let script = r#"
import subprocess, sys, time
child = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(60)"])
print("CHILD_PID=%d" % child.pid, flush=True)
while True:
    time.sleep(1)
"#;
    let tool = python_script_tool(tools.path(), "arvore", script);
    store.approve("arvore", "fp-1").unwrap();
    let started = match manager.start(&tool, RunRequest::default()).await.unwrap() {
        StartRunOutcome::Started { run } => run,
        other => panic!("esperava Started, veio {other:?}"),
    };
    let line = wait_for_log(&store, &started.id, "CHILD_PID=").await;
    let pid: u32 = line
        .split("CHILD_PID=")
        .nth(1)
        .and_then(|rest| rest.trim().parse().ok())
        .expect("pid do filho no log");
    assert!(
        process_alive(pid),
        "filho {pid} deveria estar vivo antes do stop"
    );

    let stopped = tokio::time::timeout(Duration::from_secs(20), manager.stop(&started.id))
        .await
        .expect("stop não pode travar")
        .unwrap();
    assert_eq!(stopped.status, RunStatus::Stopped);
    assert!(stopped.ended_at.is_some());

    let deadline = Instant::now() + Duration::from_secs(8);
    while process_alive(pid) && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(!process_alive(pid), "filho {pid} continuou vivo após stop");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn logs_sao_truncados_em_vinte_mil_linhas() {
    let (tools, _data, store, manager, _events) = setup();
    let script = "for i in range(1, 20051):\n    print('L%05d' % i)";
    let tool = python_script_tool(tools.path(), "muita-saida", script);
    store.approve("muita-saida", "fp-1").unwrap();
    let started = match manager.start(&tool, RunRequest::default()).await.unwrap() {
        StartRunOutcome::Started { run } => run,
        other => panic!("esperava Started, veio {other:?}"),
    };
    let finished = wait_terminal(&store, &started.id).await;
    assert_eq!(finished.status, RunStatus::Exited);

    let logs = logs_for_run(&store, &started.id).unwrap();
    assert_eq!(logs.len(), 20_001);
    assert_eq!(logs[0].text, "L00001");
    assert_eq!(logs[19_999].text, "L20000");
    let last = logs.last().unwrap();
    assert_eq!(last.stream, jysnexus_core::LogStream::System);
    assert!(last.text.contains("saída truncada"));
    assert!(logs.iter().all(|l| !l.text.contains("L20001")));
    for pair in logs.windows(2) {
        assert!(pair[0].seq < pair[1].seq);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn falha_de_spawn_vira_run_failed_com_log_system() {
    let (tools, _data, store, manager, _events) = setup();
    #[cfg(windows)]
    let (program, content) = ("invalido.exe", "isto nao e um PE valido");
    #[cfg(unix)]
    let (program, content) = ("invalido", "#!/caminho/que/nao/existe\n");
    let path = tools.path().join(program);
    std::fs::write(&path, content).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let tool = make_tool(
        tools.path(),
        "spawn-ruim",
        vec![format!("./{program}")],
        "fp-1",
    );
    store.approve("spawn-ruim", "fp-1").unwrap();
    let started = match manager.start(&tool, RunRequest::default()).await.unwrap() {
        StartRunOutcome::Started { run } => run,
        other => panic!("esperava Started, veio {other:?}"),
    };
    let finished = wait_terminal(&store, &started.id).await;
    assert_eq!(finished.status, RunStatus::Failed);
    assert_eq!(finished.exit_code, None);
    let logs = logs_for_run(&store, &started.id).unwrap();
    assert!(logs.iter().any(|l| {
        l.stream == jysnexus_core::LogStream::System && l.text.contains("falha ao iniciar processo")
    }));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mudanca_de_fingerprint_exige_nova_aprovacao() {
    let (tools, _data, store, manager, _events) = setup();
    let tool1 = python_script_tool(tools.path(), "muda", "print('v1')");
    let mut tool2 = tool1.clone();
    tool2.fingerprint = "fp-2".to_string();

    match manager.start(&tool1, RunRequest::default()).await.unwrap() {
        StartRunOutcome::ApprovalRequired { approval } => assert_eq!(approval.fingerprint, "fp-1"),
        other => panic!("esperava ApprovalRequired, veio {other:?}"),
    }
    let first = manager
        .confirm_and_start(&tool1, RunRequest::default())
        .await
        .unwrap();
    wait_terminal(&store, &first.id).await;
    assert!(store.is_approved("muda", "fp-1").unwrap());

    match manager.start(&tool2, RunRequest::default()).await.unwrap() {
        StartRunOutcome::ApprovalRequired { approval } => assert_eq!(approval.fingerprint, "fp-2"),
        other => panic!("esperava ApprovalRequired para novo hash, veio {other:?}"),
    }
    assert!(!store.is_approved("muda", "fp-2").unwrap());
    assert_eq!(
        store.latest_run_for_tool("muda").unwrap().unwrap().id,
        first.id
    );

    let second = manager
        .confirm_and_start(&tool2, RunRequest::default())
        .await
        .unwrap();
    assert_ne!(second.id, first.id);
    let finished = wait_terminal(&store, &second.id).await;
    assert_eq!(finished.status, RunStatus::Exited);
    assert!(store.is_approved("muda", "fp-2").unwrap());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn banco_nao_fica_travado_durante_execucao() {
    let tools = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let db_path = data.path().join("jysnexus.db");
    let store = Arc::new(Store::open(&db_path).unwrap());
    let (events, _) = broadcast::channel(1024);
    let manager = RunManager::new(store.clone(), events).unwrap();
    let tool = python_script_tool(tools.path(), "dormindo", "import time; time.sleep(30)");
    store.approve("dormindo", "fp-1").unwrap();
    let started = match manager.start(&tool, RunRequest::default()).await.unwrap() {
        StartRunOutcome::Started { run } => run,
        other => panic!("esperava Started, veio {other:?}"),
    };
    assert_eq!(
        store.get_run(&started.id).unwrap().unwrap().status,
        RunStatus::Running
    );

    let begin = Instant::now();
    let other = rusqlite::Connection::open(&db_path).unwrap();
    other
        .execute(
            "INSERT OR REPLACE INTO preferences (key, value, updated_at) VALUES ('probe', 'ok', 'now')",
            [],
        )
        .unwrap();
    let value = store.get_preference("probe").unwrap().unwrap();
    assert_eq!(value, "ok");
    assert!(
        begin.elapsed() < Duration::from_secs(2),
        "banco não deve ficar travado durante a execução"
    );

    let stopped = manager.stop(&started.id).await.unwrap();
    assert_eq!(stopped.status, RunStatus::Stopped);
}

#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn spawn_real_de_executavel_relativo_no_windows() {
    let (tools, _data, store, manager, _events) = setup();
    let system_root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    let whoami = std::path::PathBuf::from(system_root).join("System32/whoami.exe");
    assert!(whoami.exists(), "whoami.exe deve existir em System32");

    let bin = tools.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::copy(&whoami, bin.join("app.exe")).unwrap();
    let tool = make_tool(
        tools.path(),
        "relativo-win",
        vec!["bin/app".to_string()],
        "fp-1",
    );
    store.approve("relativo-win", "fp-1").unwrap();
    let started = match manager.start(&tool, RunRequest::default()).await.unwrap() {
        StartRunOutcome::Started { run } => run,
        other => panic!("esperava Started, veio {other:?}"),
    };
    let finished = wait_terminal(&store, &started.id).await;
    assert_eq!(finished.status, RunStatus::Exited);
    assert_eq!(finished.exit_code, Some(0));
    let logs = logs_for_run(&store, &started.id).unwrap();
    assert!(
        logs.iter()
            .any(|l| l.stream == jysnexus_core::LogStream::Stdout && !l.text.is_empty()),
        "whoami deveria imprimir saída"
    );

    // cwd diferente de "." com caminho relativo ao cwd.
    let dist_bin = tools.path().join("dist/bin");
    std::fs::create_dir_all(&dist_bin).unwrap();
    std::fs::copy(&whoami, dist_bin.join("tool.exe")).unwrap();
    let tool2 = make_tool_with_cwd(
        tools.path(),
        "relativo-dist",
        vec!["bin/tool".to_string()],
        "dist",
        "fp-1",
    );
    store.approve("relativo-dist", "fp-1").unwrap();
    let started2 = match manager.start(&tool2, RunRequest::default()).await.unwrap() {
        StartRunOutcome::Started { run } => run,
        other => panic!("esperava Started, veio {other:?}"),
    };
    let finished2 = wait_terminal(&store, &started2.id).await;
    assert_eq!(finished2.status, RunStatus::Exited);
    assert_eq!(finished2.exit_code, Some(0));
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn spawn_real_de_script_relativo_no_unix() {
    use std::os::unix::fs::PermissionsExt;
    let (tools, _data, store, manager, _events) = setup();
    let bin = tools.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let script = bin.join("app");
    std::fs::write(&script, "#!/bin/sh\necho ola-relativo\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let tool = make_tool(
        tools.path(),
        "relativo-unix",
        vec!["bin/app".to_string()],
        "fp-1",
    );
    store.approve("relativo-unix", "fp-1").unwrap();
    let started = match manager.start(&tool, RunRequest::default()).await.unwrap() {
        StartRunOutcome::Started { run } => run,
        other => panic!("esperava Started, veio {other:?}"),
    };
    let finished = wait_terminal(&store, &started.id).await;
    assert_eq!(finished.status, RunStatus::Exited);
    let logs = logs_for_run(&store, &started.id).unwrap();
    assert!(logs.iter().any(|l| l.text.contains("ola-relativo")));
}
