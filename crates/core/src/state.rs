//! Estado local em SQLite (v3): preferências, histórico, logs, recentes e ledger de integrações.

use crate::error::{CoreError, Result};
use crate::model::{
    ActionKind, Agent, IntegrationKind, IntegrationRecord, LogStream, RecentTool, ResolvedCommand,
    RunLogEntry, RunRecord, RunStatus,
};
use chrono::{DateTime, Duration, SecondsFormat, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration as StdDuration;

/// Retenção padrão de histórico.
pub const DEFAULT_MAX_RUNS: usize = 200;
/// Retenção padrão em dias.
pub const DEFAULT_MAX_AGE_DAYS: i64 = 30;

pub const SCHEMA_VERSION: i64 = 4;
/// Quantidade máxima de ferramentas recentes mantidas.
pub const MAX_RECENT_TOOLS: usize = 12;

const SCHEMA_V1: &str = r#"
CREATE TABLE IF NOT EXISTS preferences (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS runs (
    id TEXT PRIMARY KEY,
    tool_id TEXT NOT NULL,
    tool_version TEXT NOT NULL DEFAULT '',
    argv_json TEXT NOT NULL,
    cwd TEXT NOT NULL,
    status TEXT NOT NULL,
    exit_code INTEGER,
    started_at TEXT NOT NULL,
    ended_at TEXT
);
CREATE INDEX IF NOT EXISTS idx_runs_started_at ON runs(started_at);
CREATE INDEX IF NOT EXISTS idx_runs_tool_started ON runs(tool_id, started_at);

CREATE TABLE IF NOT EXISTS run_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    seq INTEGER NOT NULL,
    stream TEXT NOT NULL,
    text TEXT NOT NULL,
    ts TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_run_logs_run_seq ON run_logs(run_id, seq);

CREATE TABLE IF NOT EXISTS integrations (
    agent TEXT NOT NULL,
    kind TEXT NOT NULL,
    tool_id TEXT NOT NULL,
    target_path TEXT NOT NULL,
    entry_key TEXT NOT NULL,
    installed_fingerprint TEXT NOT NULL,
    created_at TEXT NOT NULL,
    PRIMARY KEY (agent, kind, tool_id)
);
"#;

const SCHEMA_V2: &str = r#"
CREATE TABLE IF NOT EXISTS recent_tools (
    tool_id TEXT PRIMARY KEY,
    opened_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_recent_tools_opened_at ON recent_tools(opened_at);
"#;

const SCHEMA_V3: &str = r#"
DROP TABLE IF EXISTS tool_approvals;
"#;

const SCHEMA_V4: &str = r#"
CREATE TABLE IF NOT EXISTS integrations_v4 (
    agent TEXT NOT NULL,
    kind TEXT NOT NULL,
    tool_id TEXT NOT NULL,
    target_path TEXT NOT NULL,
    entry_key TEXT NOT NULL,
    installed_fingerprint TEXT NOT NULL,
    created_at TEXT NOT NULL,
    PRIMARY KEY (agent, kind, tool_id, target_path)
);
INSERT OR REPLACE INTO integrations_v4 (agent, kind, tool_id, target_path, entry_key, installed_fingerprint, created_at)
SELECT agent, kind, tool_id, target_path, entry_key, installed_fingerprint, created_at FROM integrations;
DROP TABLE integrations;
ALTER TABLE integrations_v4 RENAME TO integrations;
"#;

/// Timestamp UTC em RFC 3339 com milissegundos, usado em todo o estado local.
pub(crate) fn now_timestamp() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// Conexão SQLite do app.
pub struct Store {
    conn: Mutex<Connection>,
}

impl Store {
    /// Abre (ou cria) o banco, aplica PRAGMAs e migrações.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(path)?;
        Self::from_connection(conn)
    }

    /// Banco em memória para testes.
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        Self::from_connection(conn)
    }

    fn from_connection(mut conn: Connection) -> Result<Self> {
        conn.busy_timeout(StdDuration::from_millis(5000))?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA foreign_keys=ON;
             PRAGMA busy_timeout=5000;",
        )?;
        Self::migrate(&mut conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn migrate(conn: &mut Connection) -> Result<()> {
        let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version > SCHEMA_VERSION {
            return Err(CoreError::State(format!(
                "versão do banco não suportada: {version} (esperada até {SCHEMA_VERSION})"
            )));
        }
        if version < SCHEMA_VERSION {
            let tx = conn.transaction()?;
            if version < 1 {
                tx.execute_batch(SCHEMA_V1)?;
            }
            if version < 2 {
                tx.execute_batch(SCHEMA_V2)?;
            }
            if version < 3 {
                tx.execute_batch(SCHEMA_V3)?;
                if !table_has_column(&tx, "runs", "action")? {
                    tx.execute_batch(
                        "ALTER TABLE runs ADD COLUMN action TEXT NOT NULL DEFAULT 'run';",
                    )?;
                }
            }
            if version < 4 {
                tx.execute_batch(SCHEMA_V4)?;
            }
            tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
            tx.commit()?;
        }
        Ok(())
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    // --- Preferências ---

    pub fn get_preferences(&self) -> Result<BTreeMap<String, String>> {
        let conn = self.lock();
        let mut stmt = conn.prepare("SELECT key, value FROM preferences ORDER BY key ASC")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut out = BTreeMap::new();
        for row in rows {
            let (key, value) = row?;
            out.insert(key, value);
        }
        Ok(out)
    }

    pub fn get_preference(&self, key: &str) -> Result<Option<String>> {
        let conn = self.lock();
        let value = conn
            .query_row(
                "SELECT value FROM preferences WHERE key = ?1",
                params![key],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        Ok(value)
    }

    pub fn set_preference(&self, key: &str, value: &str) -> Result<()> {
        let conn = self.lock();
        conn.execute(
            "INSERT INTO preferences (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![key, value, now_timestamp()],
        )?;
        Ok(())
    }

    pub fn delete_preference(&self, key: &str) -> Result<()> {
        let conn = self.lock();
        conn.execute("DELETE FROM preferences WHERE key = ?1", params![key])?;
        Ok(())
    }

    // --- Recentes ---

    pub fn mark_recent_tool(&self, tool_id: &str) -> Result<()> {
        let conn = self.lock();
        let tx = conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO recent_tools (tool_id, opened_at) VALUES (?1, ?2)
             ON CONFLICT(tool_id) DO UPDATE SET opened_at = excluded.opened_at",
            params![tool_id, now_timestamp()],
        )?;
        tx.execute(
            "DELETE FROM recent_tools WHERE tool_id NOT IN (
                 SELECT tool_id FROM recent_tools ORDER BY opened_at DESC, tool_id DESC LIMIT ?1
             )",
            params![MAX_RECENT_TOOLS as i64],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn list_recent_tools(&self) -> Result<Vec<RecentTool>> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT tool_id, opened_at FROM recent_tools
             ORDER BY opened_at DESC, tool_id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![MAX_RECENT_TOOLS as i64], |row| {
            Ok(RecentTool {
                tool_id: row.get(0)?,
                opened_at: row.get(1)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    // --- Execuções e logs ---

    pub fn insert_run(&self, run: &RunRecord) -> Result<()> {
        let argv_json = serde_json::to_string(&run.command)?;
        let conn = self.lock();
        conn.execute(
            "INSERT INTO runs
             (id, tool_id, tool_version, action, argv_json, cwd, status, exit_code, started_at, ended_at)
             VALUES (?1, ?2, '', ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                run.id,
                run.tool_id,
                run.action.as_str(),
                argv_json,
                run.command.cwd,
                run.status.as_str(),
                run.exit_code,
                run.started_at,
                run.ended_at,
            ],
        )?;
        Ok(())
    }

    pub fn update_run(&self, run: &RunRecord) -> Result<()> {
        let argv_json = serde_json::to_string(&run.command)?;
        let conn = self.lock();
        conn.execute(
            "UPDATE runs SET
                tool_id = ?2,
                action = ?3,
                argv_json = ?4,
                cwd = ?5,
                status = ?6,
                exit_code = ?7,
                started_at = ?8,
                ended_at = ?9
             WHERE id = ?1",
            params![
                run.id,
                run.tool_id,
                run.action.as_str(),
                argv_json,
                run.command.cwd,
                run.status.as_str(),
                run.exit_code,
                run.started_at,
                run.ended_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_run(&self, run_id: &str) -> Result<Option<RunRecord>> {
        let conn = self.lock();
        let raw = conn
            .query_row(
                "SELECT id, tool_id, action, argv_json, cwd, status, exit_code, started_at, ended_at
                 FROM runs WHERE id = ?1",
                params![run_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, Option<i32>>(6)?,
                        row.get::<_, String>(7)?,
                        row.get::<_, Option<String>>(8)?,
                    ))
                },
            )
            .optional()?;
        match raw {
            Some(tuple) => Ok(Some(run_from_tuple(tuple)?)),
            None => Ok(None),
        }
    }

    pub fn latest_run_for_tool(&self, tool_id: &str) -> Result<Option<RunRecord>> {
        let conn = self.lock();
        let raw = conn
            .query_row(
                "SELECT id, tool_id, action, argv_json, cwd, status, exit_code, started_at, ended_at
                 FROM runs WHERE tool_id = ?1
                 ORDER BY started_at DESC, rowid DESC LIMIT 1",
                params![tool_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, Option<i32>>(6)?,
                        row.get::<_, String>(7)?,
                        row.get::<_, Option<String>>(8)?,
                    ))
                },
            )
            .optional()?;
        match raw {
            Some(tuple) => Ok(Some(run_from_tuple(tuple)?)),
            None => Ok(None),
        }
    }

    /// Lista as execuções mais recentes de uma ferramenta (máximo 50).
    pub fn list_runs_for_tool(&self, tool_id: &str, limit: usize) -> Result<Vec<RunRecord>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let capped = limit.min(50) as i64;
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT id, tool_id, action, argv_json, cwd, status, exit_code, started_at, ended_at
             FROM runs WHERE tool_id = ?1
             ORDER BY started_at DESC, rowid DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![tool_id, capped], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, Option<i32>>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, Option<String>>(8)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(run_from_tuple(row?)?);
        }
        Ok(out)
    }

    /// Marca como `interrupted` execuções que ficaram `running` de um processo anterior.
    pub fn mark_orphan_runs_interrupted(&self) -> Result<usize> {
        let conn = self.lock();
        let changed = conn.execute(
            "UPDATE runs
             SET status = 'interrupted', ended_at = COALESCE(ended_at, ?1)
             WHERE status = 'running'",
            params![now_timestamp()],
        )?;
        Ok(changed)
    }

    pub fn append_run_logs(&self, entries: &[RunLogEntry]) -> Result<()> {
        if entries.is_empty() {
            return Ok(());
        }
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO run_logs (run_id, seq, stream, text, ts)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )?;
            for entry in entries {
                stmt.execute(params![
                    entry.run_id,
                    entry.seq as i64,
                    entry.stream.as_str(),
                    entry.text,
                    entry.ts,
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn get_run_logs(&self, run_id: &str) -> Result<Vec<RunLogEntry>> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT run_id, seq, stream, text, ts
             FROM run_logs WHERE run_id = ?1
             ORDER BY seq ASC, id ASC",
        )?;
        let rows = stmt.query_map(params![run_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (run_id, seq, stream, text, ts) = row?;
            if seq < 0 {
                return Err(CoreError::State(format!(
                    "seq de log inválido no banco: {seq}"
                )));
            }
            let stream = LogStream::parse(&stream).ok_or_else(|| {
                CoreError::State(format!("stream de log inválido no banco: {stream}"))
            })?;
            out.push(RunLogEntry {
                run_id,
                seq: seq as u64,
                stream,
                text,
                ts,
            });
        }
        Ok(out)
    }

    /// Remove execuções terminais além de `max_runs` ou mais antigas que `max_age_days`.
    pub fn prune(&self, max_runs: usize, max_age_days: i64) -> Result<usize> {
        let mut conn = self.lock();
        let cutoff =
            Utc::now() - Duration::try_days(max_age_days.max(0)).unwrap_or_else(Duration::zero);

        let rows: Vec<(String, String)> = {
            let mut stmt = conn.prepare(
                "SELECT id, started_at FROM runs
                 WHERE status <> 'running'
                 ORDER BY started_at DESC, rowid DESC",
            )?;
            let mapped = stmt.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row?);
            }
            out
        };

        let mut to_delete = Vec::new();
        for (idx, (id, started_at)) in rows.into_iter().enumerate() {
            let beyond_limit = idx >= max_runs;
            let too_old = DateTime::parse_from_rfc3339(&started_at)
                .map(|dt| dt.with_timezone(&Utc) < cutoff)
                .unwrap_or(false);
            if beyond_limit || too_old {
                to_delete.push(id);
            }
        }
        if to_delete.is_empty() {
            return Ok(0);
        }

        let tx = conn.transaction()?;
        for id in &to_delete {
            tx.execute("DELETE FROM run_logs WHERE run_id = ?1", params![id])?;
            tx.execute("DELETE FROM runs WHERE id = ?1", params![id])?;
        }
        tx.commit()?;
        Ok(to_delete.len())
    }

    // --- Ledger de integrações ---

    pub fn get_integration(
        &self,
        agent: Agent,
        kind: IntegrationKind,
        tool_id: &str,
    ) -> Result<Option<IntegrationRecord>> {
        let conn = self.lock();
        let raw = conn
            .query_row(
                "SELECT agent, kind, tool_id, target_path, entry_key, installed_fingerprint, created_at
                 FROM integrations WHERE agent = ?1 AND kind = ?2 AND tool_id = ?3
                 ORDER BY created_at DESC LIMIT 1",
                params![agent.id(), kind.id(), tool_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, String>(6)?,
                    ))
                },
            )
            .optional()?;
        match raw {
            Some(tuple) => Ok(Some(integration_from_tuple(tuple)?)),
            None => Ok(None),
        }
    }

    /// Busca o registro exato no ledger considerando `target_path` (insensível a maiúsculas no Windows).
    pub fn get_integration_for_target(
        &self,
        agent: Agent,
        kind: IntegrationKind,
        tool_id: &str,
        target_path: &str,
    ) -> Result<Option<IntegrationRecord>> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT agent, kind, tool_id, target_path, entry_key, installed_fingerprint, created_at
             FROM integrations WHERE agent = ?1 AND kind = ?2 AND tool_id = ?3",
        )?;
        let rows = stmt.query_map(params![agent.id(), kind.id(), tool_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
            ))
        })?;
        for row in rows {
            let rec = integration_from_tuple(row?)?;
            let matched = if cfg!(windows) {
                rec.target_path.eq_ignore_ascii_case(target_path)
            } else {
                rec.target_path == target_path
            };
            if matched {
                return Ok(Some(rec));
            }
        }
        Ok(None)
    }

    pub fn list_integrations(&self) -> Result<Vec<IntegrationRecord>> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT agent, kind, tool_id, target_path, entry_key, installed_fingerprint, created_at
             FROM integrations ORDER BY agent ASC, kind ASC, tool_id ASC, target_path ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(integration_from_tuple(row?)?);
        }
        Ok(out)
    }

    pub fn upsert_integration(&self, record: &IntegrationRecord) -> Result<()> {
        let conn = self.lock();
        conn.execute(
            "INSERT INTO integrations
             (agent, kind, tool_id, target_path, entry_key, installed_fingerprint, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(agent, kind, tool_id, target_path) DO UPDATE SET
                entry_key = excluded.entry_key,
                installed_fingerprint = excluded.installed_fingerprint,
                created_at = excluded.created_at",
            params![
                record.agent.id(),
                record.kind.id(),
                record.tool_id,
                record.target_path,
                record.entry_key,
                record.installed_fingerprint,
                record.created_at,
            ],
        )?;
        Ok(())
    }

    pub fn delete_integration(
        &self,
        agent: Agent,
        kind: IntegrationKind,
        tool_id: &str,
    ) -> Result<()> {
        let conn = self.lock();
        conn.execute(
            "DELETE FROM integrations WHERE agent = ?1 AND kind = ?2 AND tool_id = ?3",
            params![agent.id(), kind.id(), tool_id],
        )?;
        Ok(())
    }

    pub fn delete_integration_for_target(
        &self,
        agent: Agent,
        kind: IntegrationKind,
        tool_id: &str,
        target_path: &str,
    ) -> Result<()> {
        let conn = self.lock();
        if cfg!(windows) {
            let mut stmt = conn.prepare(
                "SELECT target_path FROM integrations WHERE agent = ?1 AND kind = ?2 AND tool_id = ?3",
            )?;
            let paths: Vec<String> = stmt
                .query_map(params![agent.id(), kind.id(), tool_id], |row| row.get(0))?
                .filter_map(std::result::Result::ok)
                .filter(|p: &String| p.eq_ignore_ascii_case(target_path))
                .collect();
            drop(stmt);
            for exact in paths {
                conn.execute(
                    "DELETE FROM integrations WHERE agent = ?1 AND kind = ?2 AND tool_id = ?3 AND target_path = ?4",
                    params![agent.id(), kind.id(), tool_id, exact],
                )?;
            }
        } else {
            conn.execute(
                "DELETE FROM integrations WHERE agent = ?1 AND kind = ?2 AND tool_id = ?3 AND target_path = ?4",
                params![agent.id(), kind.id(), tool_id, target_path],
            )?;
        }
        Ok(())
    }
}

fn table_has_column(conn: &Connection, table: &str, column: &str) -> Result<bool> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
    for row in rows {
        if row? == column {
            return Ok(true);
        }
    }
    Ok(false)
}

type RunTuple = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<i32>,
    String,
    Option<String>,
);

fn run_from_tuple(tuple: RunTuple) -> Result<RunRecord> {
    let (id, tool_id, action_str, argv_json, cwd, status_str, exit_code, started_at, ended_at) =
        tuple;
    let action = ActionKind::parse(&action_str).unwrap_or(ActionKind::Run);
    let status = RunStatus::parse(&status_str).ok_or_else(|| {
        CoreError::State(format!(
            "status de execução inválido no banco: {status_str}"
        ))
    })?;
    let command: ResolvedCommand = match serde_json::from_str(&argv_json) {
        Ok(command) => command,
        Err(_) => {
            let argv: Vec<String> = serde_json::from_str(&argv_json)?;
            let Some((program, args)) = argv.split_first() else {
                return Err(CoreError::State("argv vazio no banco".into()));
            };
            ResolvedCommand {
                program: program.clone(),
                args: args.to_vec(),
                cwd: cwd.clone(),
            }
        }
    };
    Ok(RunRecord {
        id,
        tool_id,
        action,
        command,
        status,
        exit_code,
        started_at,
        ended_at,
    })
}

type IntegrationTuple = (String, String, String, String, String, String, String);

fn integration_from_tuple(tuple: IntegrationTuple) -> Result<IntegrationRecord> {
    let (agent, kind, tool_id, target_path, entry_key, installed_fingerprint, created_at) = tuple;
    let agent = parse_agent(&agent)?;
    let kind = parse_kind(&kind)?;
    Ok(IntegrationRecord {
        agent,
        kind,
        tool_id,
        target_path,
        entry_key,
        installed_fingerprint,
        created_at,
    })
}

fn parse_agent(value: &str) -> Result<Agent> {
    match value {
        "opencode" => Ok(Agent::Opencode),
        "copilot" => Ok(Agent::Copilot),
        "cursor" => Ok(Agent::Cursor),
        "claude" => Ok(Agent::Claude),
        "agents" => Ok(Agent::Agents),
        other => Err(CoreError::State(format!(
            "agente inválido no ledger: {other}"
        ))),
    }
}

fn parse_kind(value: &str) -> Result<IntegrationKind> {
    match value {
        "mcp" => Ok(IntegrationKind::Mcp),
        "skill" => Ok(IntegrationKind::Skill),
        other => Err(CoreError::State(format!(
            "tipo de integração inválido no ledger: {other}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_run(id: &str, tool_id: &str, started_at: &str) -> RunRecord {
        RunRecord {
            id: id.to_string(),
            tool_id: tool_id.to_string(),
            action: ActionKind::Run,
            command: ResolvedCommand {
                program: "C:\\Python\\python.exe".to_string(),
                args: vec!["main.py".to_string(), "--x".to_string()],
                cwd: "C:\\tools\\x".to_string(),
            },
            status: RunStatus::Running,
            exit_code: None,
            started_at: started_at.to_string(),
            ended_at: None,
        }
    }

    #[test]
    fn preferencias_vao_e_voltam() {
        let store = Store::open_in_memory().unwrap();
        assert!(store.get_preferences().unwrap().is_empty());
        assert_eq!(store.get_preference("sidebar").unwrap(), None);
        store.set_preference("sidebar", "collapsed").unwrap();
        store.set_preference("tema", "escuro").unwrap();
        store.set_preference("sidebar", "expanded").unwrap();
        assert_eq!(
            store.get_preference("sidebar").unwrap().as_deref(),
            Some("expanded")
        );
        let prefs = store.get_preferences().unwrap();
        assert_eq!(prefs.len(), 2);
        assert_eq!(prefs.get("tema").map(String::as_str), Some("escuro"));
    }

    #[test]
    fn pragmas_versao_3_e_remocao_de_tool_approvals() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub").join("jysnexus.db");
        let store = Store::open(&path).unwrap();
        assert!(path.exists());
        drop(store);
        let conn = Connection::open(&path).unwrap();
        let mode: String = conn
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .unwrap();
        assert_eq!(mode.to_ascii_lowercase(), "wal");
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        let tables: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN
                 ('preferences','runs','run_logs','integrations','recent_tools')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(tables, 5);
        let approvals: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='tool_approvals'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(approvals, 0);
    }

    #[test]
    fn migracao_v2_para_v3_remove_tool_approvals_e_preserva_runs() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("legacy_v2.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE preferences (key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at TEXT NOT NULL);
                 CREATE TABLE tool_approvals (tool_id TEXT NOT NULL, fingerprint TEXT NOT NULL, approved_at TEXT NOT NULL, PRIMARY KEY (tool_id, fingerprint));
                 CREATE TABLE runs (id TEXT PRIMARY KEY, tool_id TEXT NOT NULL, tool_version TEXT NOT NULL, argv_json TEXT NOT NULL, cwd TEXT NOT NULL, status TEXT NOT NULL, exit_code INTEGER, started_at TEXT NOT NULL, ended_at TEXT);
                 CREATE TABLE run_logs (id INTEGER PRIMARY KEY AUTOINCREMENT, run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE, seq INTEGER NOT NULL, stream TEXT NOT NULL, text TEXT NOT NULL, ts TEXT NOT NULL);
                 CREATE TABLE integrations (agent TEXT NOT NULL, kind TEXT NOT NULL, tool_id TEXT NOT NULL, target_path TEXT NOT NULL, entry_key TEXT NOT NULL, installed_fingerprint TEXT NOT NULL, created_at TEXT NOT NULL, PRIMARY KEY (agent, kind, tool_id));
                 CREATE TABLE recent_tools (tool_id TEXT PRIMARY KEY, opened_at TEXT NOT NULL);
                 INSERT INTO tool_approvals VALUES ('a', 'fp', '2026-01-01T00:00:00.000Z');
                 INSERT INTO runs VALUES ('old-1', 'a', '1.0.0', '{\"program\":\"python\",\"args\":[\"main.py\"],\"cwd\":\".\"}', '.', 'exited', 0, '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:01.000Z');
                 PRAGMA user_version = 2;",
            )
            .unwrap();
        }

        let store = Store::open(&path).unwrap();
        let old = store.get_run("old-1").unwrap().unwrap();
        assert_eq!(old.tool_id, "a");
        assert_eq!(old.action, ActionKind::Run);
        assert_eq!(old.status, RunStatus::Exited);
        drop(store);

        let conn = Connection::open(&path).unwrap();
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        let approvals: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='tool_approvals'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(approvals, 0);
    }

    #[test]
    fn historico_e_logs_ordenados_e_latest() {
        let store = Store::open_in_memory().unwrap();
        let mut r1 = sample_run("r1", "tool-a", "2026-01-01T00:00:00.000Z");
        r1.action = ActionKind::Install;
        store.insert_run(&r1).unwrap();
        let mut r2 = sample_run("r2", "tool-a", "2026-01-02T00:00:00.000Z");
        r2.action = ActionKind::Open;
        r2.status = RunStatus::Exited;
        r2.exit_code = Some(0);
        r2.ended_at = Some("2026-01-02T00:00:01.000Z".into());
        store.insert_run(&r2).unwrap();
        assert_eq!(
            store.latest_run_for_tool("tool-a").unwrap().unwrap().id,
            "r2"
        );
        assert_eq!(
            store.latest_run_for_tool("tool-a").unwrap().unwrap().action,
            ActionKind::Open
        );
        assert_eq!(store.latest_run_for_tool("nada").unwrap(), None);

        r2.status = RunStatus::Failed;
        r2.exit_code = Some(7);
        store.update_run(&r2).unwrap();
        let got = store.get_run("r2").unwrap().unwrap();
        assert_eq!(got.status, RunStatus::Failed);
        assert_eq!(got.exit_code, Some(7));
        assert_eq!(got.command, r2.command);

        store
            .append_run_logs(&[
                RunLogEntry {
                    run_id: "r1".into(),
                    seq: 2,
                    stream: LogStream::Stderr,
                    text: "terceiro".into(),
                    ts: "t".into(),
                },
                RunLogEntry {
                    run_id: "r1".into(),
                    seq: 0,
                    stream: LogStream::Stdout,
                    text: "primeiro".into(),
                    ts: "t".into(),
                },
                RunLogEntry {
                    run_id: "r1".into(),
                    seq: 1,
                    stream: LogStream::System,
                    text: "segundo".into(),
                    ts: "t".into(),
                },
            ])
            .unwrap();
        let logs = store.get_run_logs("r1").unwrap();
        let seqs: Vec<u64> = logs.iter().map(|l| l.seq).collect();
        assert_eq!(seqs, vec![0, 1, 2]);
        assert_eq!(logs[0].text, "primeiro");
        assert_eq!(logs[2].stream, LogStream::Stderr);
        r1.status = RunStatus::Exited;
        store.update_run(&r1).unwrap();
        let got = store.get_run("r1").unwrap().unwrap();
        assert_eq!(got.status, RunStatus::Exited);
        assert_eq!(got.action, ActionKind::Install);
    }

    #[test]
    fn orfaos_running_viram_interrupted() {
        let store = Store::open_in_memory().unwrap();
        let mut running = sample_run("r1", "a", "2026-01-01T00:00:00.000Z");
        store.insert_run(&running).unwrap();
        let mut done = sample_run("r2", "b", "2026-01-01T00:00:00.000Z");
        done.status = RunStatus::Exited;
        store.insert_run(&done).unwrap();
        let changed = store.mark_orphan_runs_interrupted().unwrap();
        assert_eq!(changed, 1);
        let r1 = store.get_run("r1").unwrap().unwrap();
        assert_eq!(r1.status, RunStatus::Interrupted);
        assert!(r1.ended_at.is_some());
        let r2 = store.get_run("r2").unwrap().unwrap();
        assert_eq!(r2.status, RunStatus::Exited);
        running.status = RunStatus::Failed;
        running.exit_code = Some(1);
        store.update_run(&running).unwrap();
        assert_eq!(store.mark_orphan_runs_interrupted().unwrap(), 0);
    }

    #[test]
    fn prune_remove_por_quantidade_e_por_idade_com_logs() {
        let store = Store::open_in_memory().unwrap();
        let now = Utc::now();
        for i in 0..5 {
            let mut r = sample_run(
                &format!("r{i}"),
                "t",
                &(now - Duration::days(5 + i)).to_rfc3339_opts(SecondsFormat::Millis, true),
            );
            r.status = RunStatus::Exited;
            r.exit_code = Some(0);
            r.ended_at = Some(r.started_at.clone());
            store.insert_run(&r).unwrap();
            store
                .append_run_logs(&[RunLogEntry {
                    run_id: r.id.clone(),
                    seq: 0,
                    stream: LogStream::Stdout,
                    text: format!("log {i}"),
                    ts: r.started_at.clone(),
                }])
                .unwrap();
        }
        let old_running = sample_run(
            "running",
            "t",
            &(now - Duration::days(100)).to_rfc3339_opts(SecondsFormat::Millis, true),
        );
        store.insert_run(&old_running).unwrap();

        let removed = store.prune(2, 365).unwrap();
        assert_eq!(removed, 3);
        assert!(store.get_run("r0").unwrap().is_some());
        assert!(store.get_run("r1").unwrap().is_some());
        assert!(store.get_run("r2").unwrap().is_none());
        assert!(store.get_run("r3").unwrap().is_none());
        assert!(store.get_run("r4").unwrap().is_none());
        assert!(store.get_run("running").unwrap().is_some());
        assert!(store.get_run_logs("r4").unwrap().is_empty());
        assert_eq!(store.get_run_logs("r0").unwrap().len(), 1);

        let removed_old = store.prune(10, 3).unwrap();
        assert_eq!(removed_old, 2);
        assert!(store.get_run("r0").unwrap().is_none());
        assert!(store.get_run("r1").unwrap().is_none());
        assert!(store.get_run("running").unwrap().is_some());
    }

    #[test]
    fn ledger_de_integracoes_crud() {
        let store = Store::open_in_memory().unwrap();
        let rec = IntegrationRecord {
            agent: Agent::Opencode,
            kind: IntegrationKind::Mcp,
            tool_id: "exemplo-cli".into(),
            target_path: "C:\\ws\\.opencode\\opencode.jsonc".into(),
            entry_key: "mcp.servers.jysnexus-exemplo-cli".into(),
            installed_fingerprint: "hash1".into(),
            created_at: "2026-01-01T00:00:00.000Z".into(),
        };
        store.upsert_integration(&rec).unwrap();
        let got = store
            .get_integration(Agent::Opencode, IntegrationKind::Mcp, "exemplo-cli")
            .unwrap()
            .unwrap();
        assert_eq!(got, rec);
        assert!(store
            .get_integration(Agent::Copilot, IntegrationKind::Mcp, "exemplo-cli")
            .unwrap()
            .is_none());

        let mut updated = rec.clone();
        updated.installed_fingerprint = "hash2".into();
        store.upsert_integration(&updated).unwrap();
        let got = store
            .get_integration(Agent::Opencode, IntegrationKind::Mcp, "exemplo-cli")
            .unwrap()
            .unwrap();
        assert_eq!(got.installed_fingerprint, "hash2");

        let other = IntegrationRecord {
            agent: Agent::Copilot,
            kind: IntegrationKind::Skill,
            tool_id: "x".into(),
            target_path: "C:\\ws\\.github\\skills\\x".into(),
            entry_key: "skill".into(),
            installed_fingerprint: "hashx".into(),
            created_at: "2026-01-01T00:00:00.000Z".into(),
        };
        store.upsert_integration(&other).unwrap();
        let list = store.list_integrations().unwrap();
        assert_eq!(list.len(), 2);
        assert!(list.contains(&updated));
        assert!(list.contains(&other));

        store
            .delete_integration(Agent::Opencode, IntegrationKind::Mcp, "exemplo-cli")
            .unwrap();
        assert!(store
            .get_integration(Agent::Opencode, IntegrationKind::Mcp, "exemplo-cli")
            .unwrap()
            .is_none());
        assert_eq!(store.list_integrations().unwrap().len(), 1);
        store
            .delete_integration(Agent::Opencode, IntegrationKind::Mcp, "exemplo-cli")
            .unwrap();
    }
}
