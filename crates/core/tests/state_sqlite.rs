//! Testes de integração do Store SQLite (arquivo real, retenção, órfãos, logs).

use chrono::{Duration, SecondsFormat, Utc};
use jysnexus_core::model::{
    Agent, IntegrationKind, IntegrationRecord, LogStream, ResolvedCommand, RunLogEntry, RunRecord,
    RunStatus,
};
use jysnexus_core::state::{Store, DEFAULT_MAX_AGE_DAYS, DEFAULT_MAX_RUNS};

fn record(id: &str, tool_id: &str, started_at: &str) -> RunRecord {
    RunRecord {
        id: id.to_string(),
        tool_id: tool_id.to_string(),
        tool_version: "0.1.0".to_string(),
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
fn constantes_de_retencao() {
    assert_eq!(DEFAULT_MAX_RUNS, 200);
    assert_eq!(DEFAULT_MAX_AGE_DAYS, 30);
}

#[test]
fn arquivo_persiste_apos_reabrir_e_migra_uma_vez() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dados").join("jysnexus.db");
    {
        let store = Store::open(&path).unwrap();
        store.set_preference("sidebar", "recolhida").unwrap();
        store.approve("exemplo-cli", "abc123").unwrap();
        let mut run = record("r1", "exemplo-cli", "2026-01-01T00:00:00.000Z");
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
        assert!(store.is_approved("exemplo-cli", "abc123").unwrap());
        let run = store.get_run("r1").unwrap().unwrap();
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
    // Reabrir de novo não tenta recriar tabelas nem perde dados.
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

    // Um run "running" de um processo morto.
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

    // Retenção de 30 dias remove os antigos (60..56 dias) e seus logs.
    let removed = store.prune(DEFAULT_MAX_RUNS, DEFAULT_MAX_AGE_DAYS).unwrap();
    assert_eq!(removed, 5);
    for id in &ids {
        assert!(store.get_run(id).unwrap().is_none(), "{id} deveria sumir");
        assert!(store.get_run_logs(id).unwrap().is_empty());
    }
    // O órfão terminal (interrupted) permanece porque é recente e está dentro do limite.
    assert!(store.get_run("orfao").unwrap().is_some());

    // Limite por quantidade com execuções recentes.
    let now = Utc::now();
    for i in 0..4 {
        // Mais recentes que o órfão, para ficarem entre os 2 mais novos.
        let started = (now + Duration::minutes(i + 1)).to_rfc3339_opts(SecondsFormat::Millis, true);
        let mut run = record(&format!("novo-{i}"), "tool-a", &started);
        run.status = RunStatus::Failed;
        run.exit_code = Some(1);
        run.ended_at = Some(started.clone());
        store.insert_run(&run).unwrap();
    }
    let removed = store.prune(2, DEFAULT_MAX_AGE_DAYS).unwrap();
    // "orfao" (tool-b) + 4 novos = 5 terminais; sobram os 2 mais recentes.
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
}
