//! Estado local em SQLite (T2): preferências, aprovações, histórico, logs e ledger de integrações.

use crate::error::{CoreError, Result};
use crate::model::{
    Agent, IntegrationKind, IntegrationRecord, RunLogEntry, RunRecord,
};
use std::collections::BTreeMap;
use std::path::Path;

/// Retenção padrão de histórico.
pub const DEFAULT_MAX_RUNS: usize = 200;
/// Retenção padrão em dias.
pub const DEFAULT_MAX_AGE_DAYS: i64 = 30;

/// Conexão SQLite do app. T2 substitui a representação interna mantendo esta API pública.
pub struct Store {
    _private: (),
}

impl Store {
    /// Abre (ou cria) o banco, aplica PRAGMAs e migrações.
    pub fn open(_path: &Path) -> Result<Self> {
        Err(CoreError::Internal("state::Store::open não implementado (T2)".into()))
    }

    /// Banco em memória para testes.
    pub fn open_in_memory() -> Result<Self> {
        Err(CoreError::Internal("state::Store::open_in_memory não implementado (T2)".into()))
    }

    // --- Preferências ---

    pub fn get_preferences(&self) -> Result<BTreeMap<String, String>> {
        Err(CoreError::Internal("state::get_preferences não implementado (T2)".into()))
    }

    pub fn get_preference(&self, _key: &str) -> Result<Option<String>> {
        Err(CoreError::Internal("state::get_preference não implementado (T2)".into()))
    }

    pub fn set_preference(&self, _key: &str, _value: &str) -> Result<()> {
        Err(CoreError::Internal("state::set_preference não implementado (T2)".into()))
    }

    // --- Aprovações ---

    pub fn is_approved(&self, _tool_id: &str, _fingerprint: &str) -> Result<bool> {
        Err(CoreError::Internal("state::is_approved não implementado (T2)".into()))
    }

    pub fn approve(&self, _tool_id: &str, _fingerprint: &str) -> Result<()> {
        Err(CoreError::Internal("state::approve não implementado (T2)".into()))
    }

    // --- Execuções e logs ---

    pub fn insert_run(&self, _run: &RunRecord) -> Result<()> {
        Err(CoreError::Internal("state::insert_run não implementado (T2)".into()))
    }

    pub fn update_run(&self, _run: &RunRecord) -> Result<()> {
        Err(CoreError::Internal("state::update_run não implementado (T2)".into()))
    }

    pub fn get_run(&self, _run_id: &str) -> Result<Option<RunRecord>> {
        Err(CoreError::Internal("state::get_run não implementado (T2)".into()))
    }

    pub fn latest_run_for_tool(&self, _tool_id: &str) -> Result<Option<RunRecord>> {
        Err(CoreError::Internal("state::latest_run_for_tool não implementado (T2)".into()))
    }

    /// Marca como `interrupted` execuções que ficaram `running` de um processo anterior.
    pub fn mark_orphan_runs_interrupted(&self) -> Result<usize> {
        Err(CoreError::Internal("state::mark_orphan_runs_interrupted não implementado (T2)".into()))
    }

    pub fn append_run_logs(&self, _entries: &[RunLogEntry]) -> Result<()> {
        Err(CoreError::Internal("state::append_run_logs não implementado (T2)".into()))
    }

    pub fn get_run_logs(&self, _run_id: &str) -> Result<Vec<RunLogEntry>> {
        Err(CoreError::Internal("state::get_run_logs não implementado (T2)".into()))
    }

    /// Remove execuções terminais além de `max_runs` ou mais antigas que `max_age_days`.
    pub fn prune(&self, _max_runs: usize, _max_age_days: i64) -> Result<usize> {
        Err(CoreError::Internal("state::prune não implementado (T2)".into()))
    }

    // --- Ledger de integrações (usado por T3) ---

    pub fn get_integration(
        &self,
        _agent: Agent,
        _kind: IntegrationKind,
        _tool_id: &str,
    ) -> Result<Option<IntegrationRecord>> {
        Err(CoreError::Internal("state::get_integration não implementado (T2)".into()))
    }

    pub fn list_integrations(&self) -> Result<Vec<IntegrationRecord>> {
        Err(CoreError::Internal("state::list_integrations não implementado (T2)".into()))
    }

    pub fn upsert_integration(&self, _record: &IntegrationRecord) -> Result<()> {
        Err(CoreError::Internal("state::upsert_integration não implementado (T2)".into()))
    }

    pub fn delete_integration(&self, _agent: Agent, _kind: IntegrationKind, _tool_id: &str) -> Result<()> {
        Err(CoreError::Internal("state::delete_integration não implementado (T2)".into()))
    }
}
