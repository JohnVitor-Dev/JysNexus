//! Testes de integração do Store SQLite v3 (arquivo real, retenção, órfãos, logs, ledger).

use chrono::{Duration, SecondsFormat, Utc};
use jysnexus_core::model::{
    ActionKind, Agent, IntegrationKind, IntegrationRecord, LogStream, ResolvedCommand, RunLogEntry,
    RunRecord, RunStatus,
};
use jysnexus_core::state::{Store, DEFAULT_MAX_AGE_DAYS, DEFAULT_MAX_RUNS, SCHEMA_VERSION};

fn record(id: &str, tool_id: &str, started_at: &str) -> RunRecord {
    RunRecord {
        id: id.to_string(),
        tool_id: tool_id.to_string(),
        action: ActionKind::Run,
        command: ResolvedCommand {
            program: "C:\\Python\\python.exe".to_string(),
            args: vec!["main.py".to_string()],
            cwd: "C:\\tools\\exemplo".to_string(),
        },
        status: RunStatus::Running,
        exit_code: None,
        started_at: started_at.to_string(),
        ended_at: None,
    }
}

#[test]
fn constantes_de_retencao_e_versao() {
    assert_eq!(DEFAULT_MAX_RUNS, 200);
    assert_eq!(DEFAULT_MAX_AGE_DAYS, 30);
    assert_eq!(SCHEMA_VERSION, 4);
}

#[test]
fn arquivo_persiste_apos_reabrir_e_migra_uma_vez() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dados").join("jysnexus.db");
    {
        let store = Store::open(&path).unwrap();
        store.set_preference("sidebar", "recolhida").unwrap();
        let mut run = record("r1", "exemplo-cli", "2026-01-01T00:00:00.000Z");
        run.action = ActionKind::Install;
        store.insert_run(&run).unwrap();
        store
            .append_run_logs(&[
                RunLogEntry {
                    run_id: "r1".into(),
                    seq: 0,
                    stream: LogStream::Stdout,
                    text: "inicio".into(),
                    ts: "t0".into(),
                },
                RunLogEntry {
                    run_id: "r1".into(),
                    seq: 1,
                    stream: LogStream::System,
                    text: "fim".into(),
                    ts: "t1".into(),
                },
            ])
            .unwrap();
        run.status = RunStatus::Exited;
        run.exit_code = Some(0);
        run.ended_at = Some("2026-01-01T00:00:01.000Z".into());
        store.update_run(&run).unwrap();
    }
    {
        let store = Store::open(&path).unwrap();
        assert_eq!(
            store.get_preference("sidebar").unwrap().as_deref(),
            Some("recolhida")
        );
        let run = store.get_run("r1").unwrap().unwrap();
        assert_eq!(run.action, ActionKind::Install);
        assert_eq!(run.status, RunStatus::Exited);
        assert_eq!(run.exit_code, Some(0));
        assert_eq!(run.ended_at.as_deref(), Some("2026-01-01T00:00:01.000Z"));
        let logs = store.get_run_logs("r1").unwrap();
        assert_eq!(logs.len(), 2);
        assert_eq!(logs[1].text, "fim");
        assert_eq!(
            store
                .latest_run_for_tool("exemplo-cli")
                .unwrap()
                .unwrap()
                .id,
            "r1"
        );
    }
    let store = Store::open(&path).unwrap();
    assert_eq!(store.get_preferences().unwrap().len(), 1);
}

#[test]
fn orfaos_e_prune_com_cascata_de_logs() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("db.sqlite")).unwrap();
    let now = Utc::now();
    let mut ids = Vec::new();
    for i in 0..5 {
        let started = (now - Duration::days(60 - i)).to_rfc3339_opts(SecondsFormat::Millis, true);
        let mut run = record(&format!("run-{i}"), "tool-a", &started);
        run.status = RunStatus::Exited;
        run.exit_code = Some(0);
        run.ended_at = Some(started.clone());
        store.insert_run(&run).unwrap();
        store
            .append_run_logs(&[RunLogEntry {
                run_id: run.id.clone(),
                seq: 0,
                stream: LogStream::Stdout,
                text: format!("saida {i}"),
                ts: started,
            }])
            .unwrap();
        ids.push(run.id);
    }

    let orphan = record(
        "orfao",
        "tool-b",
        &now.to_rfc3339_opts(SecondsFormat::Millis, true),
    );
    store.insert_run(&orphan).unwrap();
    assert_eq!(store.mark_orphan_runs_interrupted().unwrap(), 1);
    let orphan = store.get_run("orfao").unwrap().unwrap();
    assert_eq!(orphan.status, RunStatus::Interrupted);
    assert!(orphan.ended_at.is_some());

    let removed = store.prune(DEFAULT_MAX_RUNS, DEFAULT_MAX_AGE_DAYS).unwrap();
    assert_eq!(removed, 5);
    for id in &ids {
        assert!(store.get_run(id).unwrap().is_none(), "{id} deveria sumir");
        assert!(store.get_run_logs(id).unwrap().is_empty());
    }
    assert!(store.get_run("orfao").unwrap().is_some());

    let now = Utc::now();
    for i in 0..4 {
        let started = (now + Duration::minutes(i + 1)).to_rfc3339_opts(SecondsFormat::Millis, true);
        let mut run = record(&format!("novo-{i}"), "tool-a", &started);
        run.status = RunStatus::Failed;
        run.exit_code = Some(1);
        run.ended_at = Some(started.clone());
        store.insert_run(&run).unwrap();
    }
    let removed = store.prune(2, DEFAULT_MAX_AGE_DAYS).unwrap();
    assert_eq!(removed, 3);
    assert!(store.get_run("novo-2").unwrap().is_some());
    assert!(store.get_run("novo-3").unwrap().is_some());
    assert!(store.get_run("novo-0").unwrap().is_none());
    assert!(store.get_run("orfao").unwrap().is_none());
}

#[test]
fn ledger_de_integracoes_no_arquivo() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db.sqlite");
    let rec = IntegrationRecord {
        agent: Agent::Copilot,
        kind: IntegrationKind::Skill,
        tool_id: "exemplo-skill".into(),
        target_path: "C:\\ws\\.github\\skills\\exemplo-skill".into(),
        entry_key: "exemplo-skill".into(),
        installed_fingerprint: "fp-ledger".into(),
        created_at: "2026-01-01T00:00:00.000Z".into(),
    };
    {
        let store = Store::open(&path).unwrap();
        store.upsert_integration(&rec).unwrap();
    }
    let store = Store::open(&path).unwrap();
    assert_eq!(
        store
            .get_integration(Agent::Copilot, IntegrationKind::Skill, "exemplo-skill")
            .unwrap(),
        Some(rec.clone())
    );
    assert_eq!(store.list_integrations().unwrap(), vec![rec.clone()]);
    store
        .delete_integration(Agent::Copilot, IntegrationKind::Skill, "exemplo-skill")
        .unwrap();
    assert!(store.list_integrations().unwrap().is_empty());

    // Todos os 5 agentes persistem e são lidos do ledger sem erro.
    for agent in Agent::ALL {
        let entry = IntegrationRecord {
            agent,
            kind: IntegrationKind::Skill,
            tool_id: format!("skill-{}", agent.id()),
            target_path: format!("C:\\ws\\{}", agent.id()),
            entry_key: agent.id().to_string(),
            installed_fingerprint: "fp".into(),
            created_at: "2026-01-01T00:00:00.000Z".into(),
        };
        store.upsert_integration(&entry).unwrap();
    }
    assert_eq!(store.list_integrations().unwrap().len(), 5);
}

#[test]
fn list_runs_for_tool_ordena_recentes_e_limita_em_cinquenta() {
    let store = Store::open_in_memory().unwrap();
    for i in 0..60 {
        let mut run = record(
            &format!("run-{i:02}"),
            "cli-hist",
            &format!("2026-01-01T00:{:02}:00.000Z", i % 60),
        );
        run.status = RunStatus::Exited;
        run.exit_code = Some(0);
        store.insert_run(&run).unwrap();
    }
    let other = record("other-1", "outra", "2026-01-02T00:00:00.000Z");
    store.insert_run(&other).unwrap();

    let runs = store.list_runs_for_tool("cli-hist", 100).unwrap();
    assert_eq!(runs.len(), 50);
    assert_eq!(runs[0].id, "run-59");
    assert!(runs.iter().all(|r| r.tool_id == "cli-hist"));

    let top5 = store.list_runs_for_tool("cli-hist", 5).unwrap();
    assert_eq!(top5.len(), 5);
    assert!(store.list_runs_for_tool("cli-hist", 0).unwrap().is_empty());
}
