//! # jysnexus-core
//!
//! Núcleo do JysNexus, sem qualquer dependência de Tauri. A casca desktop (`src-tauri`) e um
//! futuro servidor web consomem esta fachada. Contratos: `docs/arquitetura.md` e `docs/jys-json.md`.

pub mod catalog;
pub mod discovery;
pub mod error;
pub mod execution;
pub mod integrations;
pub mod manifest;
pub mod model;
pub mod organization;
pub mod paths;
pub mod state;
pub mod watcher;

pub use error::{CoreError, Result};
pub use model::*;
pub use organization::*;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;
use tokio::sync::broadcast;

/// Debounce padrão do watcher de `tools/` e da organização.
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
    organization_watcher: Mutex<Option<watcher::WatcherHandle>>,
    organization_task: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

impl Core {
    /// Abre o estado local, inicia os watchers e prepara o gerenciador de execuções.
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
            organization_watcher: Mutex::new(None),
            organization_task: Mutex::new(None),
        });

        let (change_tx, mut change_rx) = tokio::sync::mpsc::unbounded_channel::<()>();
        match watcher::spawn_watcher(&core.config.tools_dir, WATCH_DEBOUNCE, move || {
            let _ = change_tx.send(());
        }) {
            Ok(handle) => {
                *core.watcher.lock().unwrap_or_else(|e| e.into_inner()) = Some(handle);
            }
            Err(err) => {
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

        let (org_tx, mut org_rx) = tokio::sync::mpsc::unbounded_channel::<()>();
        match watcher::spawn_file_watcher(
            &core.config.workspace_dir,
            ".jysnexus",
            "organization.json",
            WATCH_DEBOUNCE,
            move || {
                let _ = org_tx.send(());
            },
        ) {
            Ok(handle) => {
                *core
                    .organization_watcher
                    .lock()
                    .unwrap_or_else(|e| e.into_inner()) = Some(handle);
            }
            Err(err) => eprintln!("[jysnexus] watcher da organização indisponível: {err}"),
        }
        let weak_org = Arc::downgrade(&core);
        let org_task = tokio::spawn(async move {
            while org_rx.recv().await.is_some() {
                let Some(core) = weak_org.upgrade() else {
                    break;
                };
                let _ = core.list_tools().await;
                core.emit_organization();
            }
        });
        *core
            .organization_task
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(org_task);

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
        let data_dir = self.config.data_dir.clone();
        let fresh =
            tokio::task::spawn_blocking(move || discovery::scan_catalog(&tools_dir, &data_dir))
                .await
                .map_err(|err| CoreError::Internal(format!("varredura falhou: {err}")))?;

        let previous = {
            let mut guard = self.snapshot.write().unwrap_or_else(|e| e.into_inner());
            let previous = guard.clone();
            *guard = fresh.clone();
            previous
        };

        let changed = previous.scanned_at.is_empty()
            || discovery::snapshot_fingerprint(&previous)
                != discovery::snapshot_fingerprint(&fresh);
        if broadcast_if_changed && !previous.scanned_at.is_empty() && changed {
            let _ = self.events.send(CoreEvent::ToolsChanged {
                snapshot: fresh.clone(),
            });
        }
        if changed {
            let org = organization::organization_view(&self.config.workspace_dir, &fresh.tools);
            let _ = self
                .events
                .send(CoreEvent::OrganizationChanged { organization: org });
        }
        Ok(fresh)
    }

    async fn rescan_and_emit(&self) -> Result<ToolSnapshot> {
        let snapshot = self.rescan_internal(false).await?;
        let _ = self.events.send(CoreEvent::ToolsChanged {
            snapshot: snapshot.clone(),
        });
        let organization =
            organization::organization_view(&self.config.workspace_dir, &snapshot.tools);
        let _ = self
            .events
            .send(CoreEvent::OrganizationChanged { organization });
        Ok(snapshot)
    }

    fn snapshot_tools(&self) -> Vec<Tool> {
        self.snapshot
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .tools
            .clone()
    }

    fn snapshot_valid_ids(&self) -> BTreeSet<String> {
        let guard = self.snapshot.read().unwrap_or_else(|e| e.into_inner());
        guard.tools.iter().map(|tool| tool.id.clone()).collect()
    }

    fn emit_organization(&self) {
        let organization = self.organization();
        let _ = self
            .events
            .send(CoreEvent::OrganizationChanged { organization });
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

    // --- Catálogo v2 (inspeção, adição, edição externa, remoção) ---

    /// Inspeciona uma pasta em modo somente leitura para pré-preencher "Adicionar ferramenta".
    pub async fn inspect_folder(&self, path: &Path) -> Result<FolderInspection> {
        let path = path.to_path_buf();
        tokio::task::spawn_blocking(move || discovery::inspect_folder(&path))
            .await
            .map_err(|err| CoreError::Internal(format!("inspeção falhou: {err}")))?
    }

    /// Adiciona uma ferramenta ao registro em `<data_dir>/catalog.json` sem alterar a pasta dela.
    pub async fn add_tool(&self, input: AddToolInput) -> Result<Tool> {
        let id = input.card.id.clone();
        let resolved_path =
            dunce::canonicalize(&input.path).unwrap_or_else(|_| input.path.clone());
        let has_manifest = resolved_path.join("jys.json").is_file();
        let source = if input.use_internal_manifest && has_manifest {
            catalog::CatalogEntrySource::Internal
        } else {
            catalog::CatalogEntrySource::External
        };

        let data_dir = self.config.data_dir.clone();
        let entry = catalog::CatalogEntry {
            id: id.clone(),
            path: resolved_path,
            source,
            card: Some(input.card),
        };
        tokio::task::spawn_blocking(move || catalog::add_entry(&data_dir, entry))
            .await
            .map_err(|err| CoreError::Internal(format!("falha ao adicionar ferramenta: {err}")))??;

        let snapshot = self.rescan_and_emit().await?;
        snapshot
            .tools
            .into_iter()
            .find(|t| t.id == id)
            .ok_or_else(|| CoreError::ToolNotFound(id))
    }

    /// Atualiza a ficha externa de uma ferramenta em `<data_dir>/catalog.json`.
    pub async fn update_tool_card(&self, tool_id: &str, card: ToolCard) -> Result<Tool> {
        let id = tool_id.to_string();
        let data_dir = self.config.data_dir.clone();
        let id_clone = id.clone();
        tokio::task::spawn_blocking(move || catalog::update_entry_card(&data_dir, &id_clone, card))
            .await
            .map_err(|err| CoreError::Internal(format!("falha ao atualizar ficha: {err}")))??;

        let snapshot = self.rescan_and_emit().await?;
        snapshot
            .tools
            .into_iter()
            .find(|t| t.id == id)
            .ok_or_else(|| CoreError::ToolNotFound(id))
    }

    /// Remove uma ferramenta de `<data_dir>/catalog.json`. Nunca apaga arquivos da pasta dela.
    pub async fn remove_tool(&self, tool_id: &str) -> Result<bool> {
        let id = tool_id.to_string();
        let data_dir = self.config.data_dir.clone();
        let removed = tokio::task::spawn_blocking(move || catalog::remove_entry(&data_dir, &id))
            .await
            .map_err(|err| CoreError::Internal(format!("falha ao remover ferramenta: {err}")))??;
        self.rescan_and_emit().await?;
        Ok(removed)
    }

    /// Lê a documentação Markdown da ferramenta (`README.md`, `SKILL.md` ou `notes`).
    pub async fn read_doc(&self, tool_id: &str) -> Result<ToolDoc> {
        let tool = self.require_tool(tool_id)?;
        discovery::read_doc(&tool)
    }

    // --- Organização e busca ---

    /// Visão atual da organização (conciliada com `status`, `tags` e `notes` das fichas).
    pub fn organization(&self) -> OrganizationView {
        organization::organization_view(&self.config.workspace_dir, &self.snapshot_tools())
    }

    pub fn update_tool_meta(
        &self,
        tool_id: &str,
        patch: &ToolOrgPatch,
    ) -> Result<OrganizationView> {
        self.require_tool(tool_id)?;
        organization::update_tool_meta(&self.config.workspace_dir, tool_id, patch)?;
        let view = self.organization();
        let _ = self.events.send(CoreEvent::OrganizationChanged {
            organization: view.clone(),
        });
        Ok(view)
    }

    pub fn update_tool_page(
        &self,
        tool_id: &str,
        page: &ToolPageInput,
    ) -> Result<OrganizationView> {
        self.require_tool(tool_id)?;
        organization::update_tool_page(&self.config.workspace_dir, tool_id, page)?;
        let view = self.organization();
        let _ = self.events.send(CoreEvent::OrganizationChanged {
            organization: view.clone(),
        });
        Ok(view)
    }

    pub fn set_tool_relations(&self, tool_id: &str, uses: &[String]) -> Result<OrganizationView> {
        self.require_tool(tool_id)?;
        organization::set_tool_relations(&self.config.workspace_dir, tool_id, uses)?;
        let view = self.organization();
        let _ = self.events.send(CoreEvent::OrganizationChanged {
            organization: view.clone(),
        });
        Ok(view)
    }

    pub fn create_collection(&self, input: &CollectionInput) -> Result<OrganizationView> {
        organization::create_collection(&self.config.workspace_dir, input)?;
        let view = self.organization();
        let _ = self.events.send(CoreEvent::OrganizationChanged {
            organization: view.clone(),
        });
        Ok(view)
    }

    pub fn update_collection(
        &self,
        collection_id: &str,
        input: &CollectionInput,
    ) -> Result<OrganizationView> {
        organization::update_collection(&self.config.workspace_dir, collection_id, input)?;
        let view = self.organization();
        let _ = self.events.send(CoreEvent::OrganizationChanged {
            organization: view.clone(),
        });
        Ok(view)
    }

    pub fn delete_collection(&self, collection_id: &str) -> Result<OrganizationView> {
        organization::delete_collection(&self.config.workspace_dir, collection_id)?;
        let view = self.organization();
        let _ = self.events.send(CoreEvent::OrganizationChanged {
            organization: view.clone(),
        });
        Ok(view)
    }

    pub fn relink_orphan(&self, old_id: &str, new_id: &str) -> Result<OrganizationView> {
        if self.snapshot_valid_ids().contains(old_id) {
            return Err(CoreError::InvalidArgs(format!(
                "{old_id} não é um órfão (é uma ferramenta válida do catálogo)"
            )));
        }
        self.require_tool(new_id)?;
        organization::relink_orphan(&self.config.workspace_dir, old_id, new_id)?;
        let view = self.organization();
        let _ = self.events.send(CoreEvent::OrganizationChanged {
            organization: view.clone(),
        });
        Ok(view)
    }

    pub fn delete_orphan(&self, orphan_id: &str) -> Result<OrganizationView> {
        if self.snapshot_valid_ids().contains(orphan_id) {
            return Err(CoreError::InvalidArgs(format!(
                "{orphan_id} não é um órfão (é uma ferramenta válida do catálogo)"
            )));
        }
        organization::delete_orphan(&self.config.workspace_dir, orphan_id)?;
        let view = self.organization();
        let _ = self.events.send(CoreEvent::OrganizationChanged {
            organization: view.clone(),
        });
        Ok(view)
    }

    /// Registra a abertura de uma ferramenta nos recentes (SQLite).
    pub fn mark_tool_opened(&self, tool_id: &str) -> Result<()> {
        self.require_tool(tool_id)?;
        self.store.mark_recent_tool(tool_id)
    }

    /// Ferramentas recentes: somente válidas e não arquivadas, mais recentes primeiro.
    pub fn recent_tools(&self) -> Result<Vec<RecentTool>> {
        let view = self.organization();
        let recent = self.store.list_recent_tools()?;
        Ok(recent
            .into_iter()
            .filter(|item| {
                view.tools
                    .get(&item.tool_id)
                    .is_some_and(|entry| entry.status != ToolStatus::Archived)
            })
            .collect())
    }

    /// Busca ampliada (Ctrl+K) em metadados, tipo, link, notas, tags, página e documentação.
    pub async fn search_catalog(
        &self,
        query: String,
        include_archived: bool,
    ) -> Result<Vec<SearchHit>> {
        let snapshot = self.list_tools().await?;
        let workspace_dir = self.config.workspace_dir.clone();
        tokio::task::spawn_blocking(move || {
            organization::search_catalog(&workspace_dir, &snapshot.tools, &query, include_archived)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("busca falhou: {err}")))
    }

    // --- Execução simples ---

    /// Inicia uma ação com comando (`open`, `run` ou `install`).
    pub async fn run_tool_action(&self, request: RunActionRequest) -> Result<RunRecord> {
        let tool = self.require_tool(&request.tool_id)?;
        self.runs.start_action(&tool, request).await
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

    // --- Integrações MCP e Skill ---

    pub fn list_activations(&self, tool_id: &str) -> Result<Vec<ActivationStatus>> {
        let tool = self.require_tool(tool_id)?;
        integrations::list_activations(&self.store, &self.config.workspace_dir, &tool)
    }

    pub fn apply_mcp_config(&self, tool_id: &str, agent: Agent) -> Result<ActivationStatus> {
        let tool = self.require_tool(tool_id)?;
        integrations::apply_mcp_config(&self.store, &self.config.workspace_dir, &tool, agent)
    }

    pub fn remove_mcp_config(&self, tool_id: &str, agent: Agent) -> Result<ActivationStatus> {
        let tool = self.require_tool(tool_id)?;
        integrations::remove_mcp_config(&self.store, &self.config.workspace_dir, &tool, agent)
    }

    pub fn install_skill(&self, tool_id: &str, agent: Agent) -> Result<ActivationStatus> {
        let tool = self.require_tool(tool_id)?;
        integrations::install_skill(&self.store, &self.config.workspace_dir, &tool, agent)
    }

    pub fn copy_skill(&self, tool_id: &str, target_dir: &Path) -> Result<String> {
        let tool = self.require_tool(tool_id)?;
        integrations::copy_skill(&tool, target_dir)
    }

    pub fn remove_skill(&self, tool_id: &str, agent: Agent) -> Result<ActivationStatus> {
        let tool = self.require_tool(tool_id)?;
        integrations::remove_skill(&self.store, &self.config.workspace_dir, &tool, agent)
    }

    // --- Atalhos e caminhos ---

    /// Retorna o diretório absoluto da ferramenta.
    pub fn resolve_tool_dir(&self, tool_id: &str) -> Result<PathBuf> {
        Ok(self.require_tool(tool_id)?.dir)
    }

    /// Resolve o alvo de `actions.open.path` (URL `http`/`https`, caminho absoluto ou relativo).
    pub fn resolve_open_target(&self, tool_id: &str) -> Result<String> {
        let tool = self.require_tool(tool_id)?;
        let raw = tool
            .actions
            .open
            .as_ref()
            .and_then(|o| o.path.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                CoreError::InvalidArgs(format!(
                    "a ferramenta {} não declara actions.open.path",
                    tool.id
                ))
            })?;

        if raw.starts_with("http://") || raw.starts_with("https://") {
            return Ok(raw.to_string());
        }
        let path = Path::new(raw);
        let resolved = if path.is_absolute() {
            path.to_path_buf()
        } else {
            tool.dir.join(path)
        };
        Ok(resolved.to_string_lossy().into_owned())
    }

    /// Resolve o comando de um atalho externo configurado em preferência (`shortcut.*.argv`).
    pub fn resolve_shortcut(&self, tool_id: &str, preference_key: &str) -> Result<ResolvedCommand> {
        let tool = self.require_tool(tool_id)?;
        let raw = self
            .store
            .get_preference(preference_key)?
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                CoreError::InvalidConfig(format!(
                    "atalho não configurado ({preference_key}); defina a lista de argumentos em Preferências"
                ))
            })?;
        let template = organization::parse_shortcut_argv(&raw)?;
        organization::resolve_shortcut_command(&tool.dir, &template)
    }

    /// Abre a pasta da ferramenta no editor configurado em Preferências.
    pub fn open_tool_editor(&self, tool_id: &str) -> Result<ResolvedCommand> {
        self.spawn_shortcut(tool_id, organization::PREF_EDITOR_ARGV)
    }

    /// Abre o terminal na pasta da ferramenta usando o comando configurado em Preferências.
    pub fn open_tool_terminal(&self, tool_id: &str) -> Result<ResolvedCommand> {
        self.spawn_shortcut(tool_id, organization::PREF_TERMINAL_ARGV)
    }

    fn spawn_shortcut(&self, tool_id: &str, preference_key: &str) -> Result<ResolvedCommand> {
        let resolved = self.resolve_shortcut(tool_id, preference_key)?;
        std::process::Command::new(&resolved.program)
            .args(&resolved.args)
            .current_dir(&resolved.cwd)
            .spawn()?;
        Ok(resolved)
    }

    // --- Preferências e encerramento ---

    pub async fn get_preferences(&self) -> Result<BTreeMap<String, String>> {
        self.store.get_preferences()
    }

    pub async fn set_preference(&self, key: &str, value: &str) -> Result<()> {
        self.store.set_preference(key, value)
    }

    /// Encerra execuções ativas e os watchers. Deve ser chamado antes de fechar o app.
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
        if let Some(mut handle) = self
            .organization_watcher
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            handle.stop();
        }
        if let Some(task) = self
            .organization_task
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
    fn erro_serializa_codigo_e_mensagem() {
        let err = CoreError::ProgramNotFound("bin/app".into());
        let value = serde_json::to_value(&err).unwrap();
        assert_eq!(value["code"], "program_not_found");
        assert!(value["message"].as_str().unwrap().contains("bin/app"));
    }
}
