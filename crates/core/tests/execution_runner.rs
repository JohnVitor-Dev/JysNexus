//! Testes de integração do RunManager (execução direta v2, logs, stop, limites).

use jysnexus_core::execution::{logs_for_run, RunManager};
use jysnexus_core::model::{
    ActionKind, CoreEvent, InstallAction, OpenAction, RunActionRequest, RunAction, RunLogEntry,
    RunRecord, RunStatus, Tool, ToolActions, ToolCard, ToolSource, ToolType,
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

fn make_tool_with_actions(dir: &Path, id: &str, actions: ToolActions) -> Tool {
    let card = ToolCard {
        schema_version: Some(2),
        id: id.to_string(),
        name: id.to_string(),
        tool_type: ToolType::Cli,
        description: Some("ferramenta de teste".to_string()),
        version: Some("0.1.0".to_string()),
        status: None,
        category: Some("testes".to_string()),
        tags: None,
        users: None,
        link: None,
        notes: None,
        actions: Some(actions),
    };
    Tool::from_card(card, dir.to_path_buf(), ToolSource::External, true, vec![])
}

fn make_run_tool(dir: &Path, id: &str, argv: Vec<String>, cwd: Option<&str>) -> Tool {
    make_tool_with_actions(
        dir,
        id,
        ToolActions {
            run: Some(RunAction {
                label: None,
                command: argv,
                cwd: cwd.map(ToOwned::to_owned),
            }),
            ..Default::default()
        },
    )
}

fn python_script_tool(dir: &Path, id: &str, script: &str) -> Tool {
    make_run_tool(
        dir,
        id,
        vec![python().to_string(), "-c".to_string(), script.to_string()],
        None,
    )
}

fn req(tool_id: &str, action: ActionKind) -> RunActionRequest {
    RunActionRequest {
        tool_id: tool_id.to_string(),
        action,
        args_override: None,
    }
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
async fn execucao_direta_sem_hash_de_aprovacao() {
    let (tools, _data, store, manager, _events) = setup();
    let tool = python_script_tool(
        tools.path(),
        "ola",
        "print('ola-mundo'); import sys; sys.stdout.flush()",
    );

    let started = manager
        .start_action(&tool, req("ola", ActionKind::Run))
        .await
        .unwrap();
    assert_eq!(started.tool_id, "ola");
    assert_eq!(started.action, ActionKind::Run);
    assert_eq!(started.status, RunStatus::Running);
    assert!(manager.is_running("ola"));
    let finished = wait_terminal(&store, &started.id).await;
    assert_eq!(finished.status, RunStatus::Exited);
    assert_eq!(finished.exit_code, Some(0));
    assert!(finished.ended_at.is_some());
    assert!(!manager.is_running("ola"));

    let logs: Vec<RunLogEntry> = logs_for_run(&store, &started.id).unwrap();
    assert!(logs
        .iter()
        .any(|l| l.text.contains("ola-mundo") && l.stream == jysnexus_core::LogStream::Stdout));
    assert_eq!(
        store.latest_run_for_tool("ola").unwrap().unwrap().id,
        started.id
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn executa_acoes_open_e_install_e_recusa_acao_sem_comando() {
    let (tools, _data, store, manager, _events) = setup();
    let tool = make_tool_with_actions(
        tools.path(),
        "multi",
        ToolActions {
            open: Some(OpenAction {
                label: None,
                path: None,
                command: Some(vec![
                    python().into(),
                    "-c".into(),
                    "print('abriu')".into(),
                ]),
                cwd: None,
            }),
            install: Some(InstallAction {
                label: None,
                instructions: Some("Só texto".into()),
                command: Some(vec![
                    python().into(),
                    "-c".into(),
                    "print('instalou')".into(),
                ]),
                cwd: None,
            }),
            ..Default::default()
        },
    );

    let open_run = manager
        .start_action(&tool, req("multi", ActionKind::Open))
        .await
        .unwrap();
    assert_eq!(open_run.action, ActionKind::Open);
    assert_eq!(wait_terminal(&store, &open_run.id).await.status, RunStatus::Exited);

    let install_run = manager
        .start_action(&tool, req("multi", ActionKind::Install))
        .await
        .unwrap();
    assert_eq!(install_run.action, ActionKind::Install);
    assert_eq!(
        wait_terminal(&store, &install_run.id).await.status,
        RunStatus::Exited
    );

    let err = manager
        .start_action(&tool, req("multi", ActionKind::Run))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "invalid_args");

    let empty = make_tool_with_actions(tools.path(), "vazia", ToolActions::default());
    for kind in [ActionKind::Open, ActionKind::Run, ActionKind::Install] {
        let err = manager.start_action(&empty, req("vazia", kind)).await.unwrap_err();
        assert_eq!(err.code(), "invalid_args");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn eventos_run_log_e_run_status() {
    let (tools, _data, _store, manager, events) = setup();
    let tool = python_script_tool(
        tools.path(),
        "eventos",
        "print('linha-evento'); import sys; sys.stdout.flush()",
    );
    let mut rx = events.subscribe();

    let started = manager
        .start_action(&tool, req("eventos", ActionKind::Run))
        .await
        .unwrap();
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
    let started = manager
        .start_action(&tool, req("erro", ActionKind::Run))
        .await
        .unwrap();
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
    for pair in logs.windows(2) {
        assert!(pair[0].seq < pair[1].seq);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn comando_inexistente_e_cwd_inexistente() {
    let (tools, _data, _store, manager, _events) = setup();

    let missing = make_run_tool(
        tools.path(),
        "falta",
        vec!["jys-programa-que-nao-existe-999".to_string()],
        None,
    );
    let err = manager
        .start_action(&missing, req("falta", ActionKind::Run))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "program_not_found");

    let tool_cwd = make_run_tool(
        tools.path(),
        "cwd-ruim",
        vec![python().into(), "-c".into(), "print(1)".into()],
        Some("subpasta-que-nao-existe"),
    );
    let err = manager
        .start_action(&tool_cwd, req("cwd-ruim", ActionKind::Run))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "cwd_invalid");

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
    let tool = make_run_tool(tools.path(), "literal", argv, None);
    let started = manager
        .start_action(&tool, req("literal", ActionKind::Run))
        .await
        .unwrap();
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

    let first = manager
        .start_action(&tool, req("dorme", ActionKind::Run))
        .await
        .unwrap();
    assert!(manager.is_running("dorme"));
    let err = manager
        .start_action(&tool, req("dorme", ActionKind::Run))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "already_running");
    let stopped = manager.stop(&first.id).await.unwrap();
    assert_eq!(stopped.status, RunStatus::Stopped);
    assert!(stopped.ended_at.is_some());
    assert!(!manager.is_running("dorme"));

    let mut active_ids = Vec::new();
    for i in 0..8 {
        let id = format!("global-{i}");
        let t = python_script_tool(tools.path(), &id, sleep_script);
        let run = manager
            .start_action(&t, req(&id, ActionKind::Run))
            .await
            .unwrap();
        active_ids.push((id, run.id));
    }
    let ninth = python_script_tool(tools.path(), "global-8", sleep_script);
    let err = manager
        .start_action(&ninth, req("global-8", ActionKind::Run))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "too_many_runs");
    assert!(matches!(err, CoreError::TooManyRuns(8)));

    manager.shutdown().await;
    for (tool_id, run_id) in &active_ids {
        assert!(!manager.is_running(tool_id));
        let rec = store.get_run(run_id).unwrap().unwrap();
        assert_eq!(rec.status, RunStatus::Stopped);
        assert!(rec.ended_at.is_some());
    }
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
    let started = manager
        .start_action(&tool, req("arvore", ActionKind::Run))
        .await
        .unwrap();
    let line = wait_for_log(&store, &started.id, "CHILD_PID=").await;
    let pid: u32 = line
        .split("CHILD_PID=")
        .nth(1)
        .and_then(|rest| rest.trim().parse().ok())
        .expect("pid do filho no log");
    assert!(process_alive(pid), "filho {pid} deveria estar vivo antes do stop");

    let stopped = tokio::time::timeout(Duration::from_secs(20), manager.stop(&started.id))
        .await
        .expect("stop não pode travar")
        .unwrap();
    assert_eq!(stopped.status, RunStatus::Stopped);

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
    let started = manager
        .start_action(&tool, req("muita-saida", ActionKind::Run))
        .await
        .unwrap();
    let finished = wait_terminal(&store, &started.id).await;
    assert_eq!(finished.status, RunStatus::Exited);

    let logs = logs_for_run(&store, &started.id).unwrap();
    assert_eq!(logs.len(), 20_001);
    assert_eq!(logs[0].text, "L00001");
    assert_eq!(logs[19_999].text, "L20000");
    let last = logs.last().unwrap();
    assert_eq!(last.stream, jysnexus_core::LogStream::System);
    assert!(last.text.contains("saída truncada"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn args_override_preserva_executavel_e_cwd_e_valida_limites() {
    let (tools, _data, store, manager, _events) = setup();
    let sub = tools.path().join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    let tool = make_run_tool(
        tools.path(),
        "override",
        vec![
            python().into(),
            "-c".into(),
            "print('original')".into(),
        ],
        Some("sub"),
    );

    // Override customizado mantém python como argv[0] e sub como cwd.
    let started = manager
        .start_action(
            &tool,
            RunActionRequest {
                tool_id: "override".into(),
                action: ActionKind::Run,
                args_override: Some(vec![
                    "-c".into(),
                    "import os; print('custom:' + os.path.basename(os.getcwd()))".into(),
                ]),
            },
        )
        .await
        .unwrap();
    let finished = wait_terminal(&store, &started.id).await;
    assert_eq!(finished.status, RunStatus::Exited);
    let logs = logs_for_run(&store, &started.id).unwrap();
    assert!(logs.iter().any(|l| l.text == "custom:sub"));

    // Some(vec![]) executa apenas argv[0] (ex.: `python -V` ou `python` sem args; aqui validamos resolução com script de 0 args).
    let version_tool = make_run_tool(
        tools.path(),
        "zero-args",
        vec![python().into(), "-V".into()],
        None,
    );
    let resolved = jysnexus_core::execution::resolve_action_command_with_override(
        &version_tool,
        ActionKind::Run,
        Some(&[]),
    )
    .unwrap();
    assert!(resolved.args.is_empty());

    // Mais de 63 argumentos extras (>64 tokens no comando completo) falha com InvalidArgs.
    let too_many: Vec<String> = (0..64).map(|i| format!("arg-{i}")).collect();
    let err = manager
        .start_action(
            &tool,
            RunActionRequest {
                tool_id: "override".into(),
                action: ActionKind::Run,
                args_override: Some(too_many),
            },
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "invalid_args");

    // Token vazio é rejeitado.
    let err = manager
        .start_action(
            &tool,
            RunActionRequest {
                tool_id: "override".into(),
                action: ActionKind::Run,
                args_override: Some(vec!["".into()]),
            },
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "invalid_args");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reinicio_imediato_apos_estado_terminal_no_sqlite_sem_already_running() {
    let (tools, _data, store, manager, _events) = setup();
    let tool = python_script_tool(tools.path(), "fast-sqlite", "pass");

    for iteration in 0..20 {
        let started = manager
            .start_action(&tool, req("fast-sqlite", ActionKind::Run))
            .await
            .unwrap_or_else(|err| {
                panic!("iteração {iteration} falhou ao reiniciar após estado terminal: {err:?}")
            });
        let finished = wait_terminal(&store, &started.id).await;
        assert_eq!(finished.status, RunStatus::Exited);
        assert!(
            !manager.is_running("fast-sqlite"),
            "is_running continuou true após estado terminal na iteração {iteration}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reinicio_imediato_apos_evento_run_status_terminal_sem_already_running() {
    let (tools, _data, _store, manager, events) = setup();
    let tool = python_script_tool(tools.path(), "fast-event", "pass");
    let mut rx = events.subscribe();

    for iteration in 0..20 {
        let started = manager
            .start_action(&tool, req("fast-event", ActionKind::Run))
            .await
            .unwrap_or_else(|err| {
                panic!("iteração {iteration} falhou ao reiniciar após RunStatus terminal: {err:?}")
            });

        let deadline = Instant::now() + Duration::from_secs(20);
        let mut saw_terminal = false;
        while Instant::now() < deadline {
            match tokio::time::timeout(Duration::from_millis(500), rx.recv()).await {
                Ok(Ok(CoreEvent::RunStatus { run }))
                    if run.id == started.id && run.status.is_terminal() =>
                {
                    assert_eq!(run.status, RunStatus::Exited);
                    saw_terminal = true;
                    break;
                }
                Ok(Ok(_)) | Ok(Err(broadcast::error::RecvError::Lagged(_))) | Err(_) => continue,
                Ok(Err(broadcast::error::RecvError::Closed)) => break,
            }
        }
        assert!(
            saw_terminal,
            "timeout aguardando CoreEvent::RunStatus terminal na iteração {iteration}"
        );
        assert!(
            !manager.is_running("fast-event"),
            "is_running continuou true após RunStatus terminal na iteração {iteration}"
        );
    }
}
