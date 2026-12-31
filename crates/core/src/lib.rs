//! # jysnexus-core
//!
//! Núcleo do JysNexus, sem qualquer dependência de Tauri. A casca desktop (`src-tauri`) e um
//! futuro servidor web consomem esta fachada. Contratos: `docs/arquitetura.md` e `docs/jys-json.md`.

pub mod discovery;
pub mod error;
pub mod execution;
pub mod integrations;
pub mod manifest;
pub mod model;
pub mod paths;
pub mod scaffold;
pub mod state;
pub mod watcher;

pub use error::{CoreError, Result};
pub use model::*;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;
use tokio::sync::broadcast;

/// Debounce padrão do watcher de `tools/`.
pub const WATCH_DEBOUNCE: Duration = Duration::from_millis(250);

/// Fachada principal do core. Barata de compartilhar (`Arc<Core>`), segura para uso concorrente.
pub struct Core {
    config: CoreConfig,
    store: Arc<state::Store>,
    events: broadcast::Sender<CoreEvent>,
    snapshot: RwLock<ToolSnapshot>,
    runs: execution::RunManager,
    watcher: Mutex<Option<watcher::WatcherHandle>>,
    watcher_task: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

impl Core {
    /// Abre o estado local, inicia o watcher e prepara o gerenciador de execuções.
    ///
    /// Não faz a varredura inicial de forma síncrona: `list_tools()` faz a primeira varredura
    /// sob demanda (fora da thread da UI na casca Tauri).
    pub async fn open(config: CoreConfig) -> Result<Arc<Self>> {
        std::fs::create_dir_all(&config.data_dir)?;
        std::fs::create_dir_all(&config.tools_dir)?;

        let store = Arc::new(state::Store::open(&config.data_dir.join("jysnexus.db"))?);
        let _ = store.mark_orphan_runs_interrupted()?;
        let _ = store.prune(state::DEFAULT_MAX_RUNS, state::DEFAULT_MAX_AGE_DAYS)?;

        let (events, _) = broadcast::channel(2048);
        let runs = execution::RunManager::new(store.clone(), events.clone())?;

        let core = Arc::new(Self {
            snapshot: RwLock::new(ToolSnapshot::empty(config.tools_dir.clone())),
            config,
            store,
            events,
            runs,
            watcher: Mutex::new(None),
            watcher_task: Mutex::new(None),
        });

        // Watcher -> canal -> task que revarre e publica ToolsChanged.
        let (change_tx, mut change_rx) = tokio::sync::mpsc::unbounded_channel::<()>();
        match watcher::spawn_watcher(&core.config.tools_dir, WATCH_DEBOUNCE, move || {
            let _ = change_tx.send(());
        }) {
            Ok(handle) => {
                *core.watcher.lock().unwrap_or_else(|e| e.into_inner()) = Some(handle);
            }
            Err(err) => {
                // O app continua funcionando; o botão "Reescanear" permanece disponível.
                eprintln!("[jysnexus] watcher indisponível: {err}");
            }
        }

        let weak = Arc::downgrade(&core);
        let task = tokio::spawn(async move {
            while change_rx.recv().await.is_some() {
                let Some(core) = weak.upgrade() else {
                    break;
                };
                if let Err(err) = core.rescan_internal(true).await {
                    eprintln!("[jysnexus] erro ao reescanear ferramentas: {err}");
                }
            }
        });
        *core.watcher_task.lock().unwrap_or_else(|e| e.into_inner()) = Some(task);

        Ok(core)
    }

    pub fn config(&self) -> &CoreConfig {
        &self.config
    }

    pub fn store(&self) -> &Arc<state::Store> {
        &self.store
    }

    /// Assina os eventos do core (mudanças no catálogo, logs e status de execução).
    pub fn subscribe(&self) -> broadcast::Receiver<CoreEvent> {
        self.events.subscribe()
    }

    /// Snapshot atual; se ainda não houve varredura, faz a primeira.
    pub async fn list_tools(&self) -> Result<ToolSnapshot> {
        {
            let guard = self.snapshot.read().unwrap_or_else(|e| e.into_inner());
            if !guard.scanned_at.is_empty() {
                return Ok(guard.clone());
            }
        }
        self.rescan_internal(false).await
    }

    /// Força uma nova varredura e devolve o snapshot atualizado.
    pub async fn rescan(&self) -> Result<ToolSnapshot> {
        self.rescan_internal(true).await
    }

    async fn rescan_internal(&self, broadcast_if_changed: bool) -> Result<ToolSnapshot> {
        let tools_dir = self.config.tools_dir.clone();
        let fresh = tokio::task::spawn_blocking(move || discovery::scan_tools(&tools_dir))
            .await
            .map_err(|err| CoreError::Internal(format!("varredura falhou: {err}")))?;

        let previous = {
            let mut guard = self.snapshot.write().unwrap_or_else(|e| e.into_inner());
            let previous = guard.clone();
            *guard = fresh.clone();
            previous
        };

        let changed = previous.scanned_at.is_empty()
            || discovery::snapshot_fingerprint(&previous) != discovery::snapshot_fingerprint(&fresh);
        if broadcast_if_changed && !previous.scanned_at.is_empty() && changed {
            let _ = self.events.send(CoreEvent::ToolsChanged {
                snapshot: fresh.clone(),
            });
        }
        Ok(fresh)
    }

    fn require_tool(&self, tool_id: &str) -> Result<Tool> {
        let guard = self.snapshot.read().unwrap_or_else(|e| e.into_inner());
        guard
            .tools
            .iter()
            .find(|tool| tool.id == tool_id)
            .cloned()
            .ok_or_else(|| CoreError::ToolNotFound(tool_id.to_string()))
    }

    /// Lê a documentação Markdown da ferramenta.
    pub async fn read_doc(&self, tool_id: &str) -> Result<ToolDoc> {
        self.require_tool(tool_id)?;
        discovery::load_tool_doc(&self.config.tools_dir, tool_id)
    }

    /// Inicia uma execução ou retorna `ApprovalRequired`.
    pub async fn start_run(&self, request: RunRequest) -> Result<StartRunOutcome> {
        let tool = self.require_tool(&request.tool_id)?;
        self.runs.start(&tool, request).await
    }

    /// Confirma a primeira execução (ou a renovação após mudança de manifesto) e inicia.
    pub async fn confirm_and_start_run(&self, request: RunRequest) -> Result<RunRecord> {
        let tool = self.require_tool(&request.tool_id)?;
        self.runs.confirm_and_start(&tool, request).await
    }

    pub async fn stop_run(&self, run_id: &str) -> Result<RunRecord> {
        self.runs.stop(run_id).await
    }

    pub async fn get_run_logs(&self, run_id: &str) -> Result<Vec<RunLogEntry>> {
        if self.store.get_run(run_id)?.is_none() {
            return Err(CoreError::RunNotFound(run_id.to_string()));
        }
        self.store.get_run_logs(run_id)
    }

    pub async fn get_latest_run(&self, tool_id: &str) -> Result<Option<RunRecord>> {
        self.store.latest_run_for_tool(tool_id)
    }

    pub fn list_activations(&self, tool_id: &str) -> Result<Vec<ActivationStatus>> {
        let tool = self.require_tool(tool_id)?;
        integrations::list_activations(&self.store, &self.config.workspace_dir, &tool)
    }

    pub fn set_activation(
        &self,
        tool_id: &str,
        agent: Agent,
        kind: IntegrationKind,
        enabled: bool,
    ) -> Result<ActivationStatus> {
        let tool = self.require_tool(tool_id)?;
        integrations::set_activation(
            &self.store,
            &self.config.workspace_dir,
            &tool,
            agent,
            kind,
            enabled,
        )
    }

    /// Cria uma nova ferramenta a partir de um template e atualiza o catálogo.
    pub async fn scaffold_tool(&self, spec: ScaffoldSpec) -> Result<ScaffoldResult> {
        let tools_dir = self.config.tools_dir.clone();
        let result = tokio::task::spawn_blocking(move || scaffold::scaffold_tool(&tools_dir, &spec))
            .await
            .map_err(|err| CoreError::Internal(format!("scaffold falhou: {err}")))??;
        let snapshot = self.rescan_internal(false).await?;
        let _ = self.events.send(CoreEvent::ToolsChanged { snapshot });
        Ok(result)
    }

    pub async fn get_preferences(&self) -> Result<BTreeMap<String, String>> {
        self.store.get_preferences()
    }

    pub async fn set_preference(&self, key: &str, value: &str) -> Result<()> {
        self.store.set_preference(key, value)
    }

    /// Encerra execuções ativas e o watcher. Deve ser chamado antes de fechar o app.
    pub async fn shutdown(&self) {
        self.runs.shutdown().await;
        if let Some(mut handle) = self
            .watcher
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            handle.stop();
        }
        if let Some(task) = self
            .watcher_task
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            task.abort();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_dos_templates_sao_estaveis() {
        let ids: Vec<_> = ScaffoldTemplate::ALL.iter().map(|t| t.id()).collect();
        assert_eq!(ids, vec!["cli-python", "mcp-python", "skill", "app-html"]);
    }

    #[test]
    fn erro_serializa_codigo_e_mensagem() {
        let err = CoreError::ProgramNotFound("bin/app".into());
        let value = serde_json::to_value(&err).unwrap();
        assert_eq!(value["code"], "program_not_found");
        assert!(value["message"].as_str().unwrap().contains("bin/app"));
    }
}
