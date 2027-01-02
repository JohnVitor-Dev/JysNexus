//! # jysnexus-core
//!
//! Núcleo do JysNexus, sem qualquer dependência de Tauri. A casca desktop (`src-tauri`) e um
//! futuro servidor web consomem esta fachada. Contratos: `docs/arquitetura.md` e `docs/jys-json.md`.

pub mod backup;
pub mod catalog;
pub mod discovery;
pub mod error;
pub mod execution;
pub mod integrations;
mod jsonc;
pub mod manifest;
pub mod model;
pub mod official_store;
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
/// Preferência que guarda a pasta de projeto ativa para integrações MCP/Skill.
pub const PREF_INTEGRATION_WORKSPACE: &str = "integration.workspace_dir";
/// Preferência JSON com o histórico recente de projetos de integração.
pub const PREF_INTEGRATION_RECENT_WORKSPACES: &str = "integration.recent_workspaces";
const MAX_RECENT_INTEGRATION_WORKSPACES: usize = 8;

/// Fachada principal do core. Barata de compartilhar (`Arc<Core>`), segura para uso concorrente.
pub struct Core {
    config: CoreConfig,
    store: Arc<state::Store>,
    events: broadcast::Sender<CoreEvent>,
    snapshot: RwLock<ToolSnapshot>,
    runs: execution::RunManager,
    catalog_lock: Arc<Mutex<()>>,
    organization_lock: Arc<Mutex<()>>,
    integrations_lock: Arc<Mutex<()>>,
    watcher: Mutex<Option<watcher::WatcherHandle>>,
    watcher_tx: tokio::sync::mpsc::UnboundedSender<()>,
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
        let (change_tx, mut change_rx) = tokio::sync::mpsc::unbounded_channel::<()>();

        let initial_watched = catalog::load_catalog(&config.data_dir)
            .map(|c| c.watched_folders)
            .unwrap_or_default();

        let core = Arc::new(Self {
            snapshot: RwLock::new(ToolSnapshot::empty(config.tools_dir.clone())),
            config,
            store,
            events,
            runs,
            catalog_lock: Arc::new(Mutex::new(())),
            organization_lock: Arc::new(Mutex::new(())),
            integrations_lock: Arc::new(Mutex::new(())),
            watcher: Mutex::new(None),
            watcher_tx: change_tx,
            watcher_task: Mutex::new(None),
            organization_watcher: Mutex::new(None),
            organization_task: Mutex::new(None),
        });

        core.refresh_tools_watcher_with(&initial_watched);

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
                if let Ok(view) = core.organization().await {
                    let _ = core
                        .events
                        .send(CoreEvent::OrganizationChanged { organization: view });
                }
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

    fn refresh_tools_watcher_with(&self, watched_folders: &[PathBuf]) {
        let mut guard = self.watcher.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(mut previous) = guard.take() {
            previous.stop();
        }
        let tx = self.watcher_tx.clone();
        match watcher::spawn_multi_watcher(
            &self.config.tools_dir,
            watched_folders,
            WATCH_DEBOUNCE,
            move || {
                let _ = tx.send(());
            },
        ) {
            Ok(handle) => {
                *guard = Some(handle);
            }
            Err(err) => {
                eprintln!("[jysnexus] watcher indisponível: {err}");
            }
        }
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
            let workspace_dir = self.config.workspace_dir.clone();
            let tools = fresh.tools.clone();
            let org_lock = self.organization_lock.clone();
            if let Ok(org) = tokio::task::spawn_blocking(move || {
                let _guard = org_lock.lock().unwrap_or_else(|e| e.into_inner());
                organization::organization_view(&workspace_dir, &tools)
            })
            .await
            {
                let _ = self
                    .events
                    .send(CoreEvent::OrganizationChanged { organization: org });
            }
        }
        Ok(fresh)
    }

    async fn rescan_and_emit(&self) -> Result<ToolSnapshot> {
        let snapshot = self.rescan_internal(false).await?;
        let _ = self.events.send(CoreEvent::ToolsChanged {
            snapshot: snapshot.clone(),
        });
        let workspace_dir = self.config.workspace_dir.clone();
        let tools = snapshot.tools.clone();
        let org_lock = self.organization_lock.clone();
        if let Ok(organization) = tokio::task::spawn_blocking(move || {
            let _guard = org_lock.lock().unwrap_or_else(|e| e.into_inner());
            organization::organization_view(&workspace_dir, &tools)
        })
        .await
        {
            let _ = self
                .events
                .send(CoreEvent::OrganizationChanged { organization });
        }
        Ok(snapshot)
    }

    fn snapshot_valid_ids(&self) -> BTreeSet<String> {
        let guard = self.snapshot.read().unwrap_or_else(|e| e.into_inner());
        guard.tools.iter().map(|tool| tool.id.clone()).collect()
    }

    async fn ensure_tool(&self, tool_id: &str) -> Result<Tool> {
        let snapshot = self.list_tools().await?;
        snapshot
            .tools
            .into_iter()
            .find(|tool| tool.id == tool_id)
            .ok_or_else(|| CoreError::ToolNotFound(tool_id.to_string()))
    }

    async fn mutate_organization<F>(&self, label: &'static str, op: F) -> Result<OrganizationView>
    where
        F: FnOnce(&Path) -> Result<()> + Send + 'static,
    {
        let workspace_dir = self.config.workspace_dir.clone();
        let tools = self.list_tools().await?.tools;
        let lock = self.organization_lock.clone();
        let view = tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            op(&workspace_dir)?;
            Ok::<_, CoreError>(organization::organization_view(&workspace_dir, &tools))
        })
        .await
        .map_err(|err| CoreError::Internal(format!("{label} falhou: {err}")))??;
        let _ = self.events.send(CoreEvent::OrganizationChanged {
            organization: view.clone(),
        });
        Ok(view)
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
        let current = self.list_tools().await?;
        if current.tools.iter().any(|t| t.id == id) {
            return Err(CoreError::AlreadyExists(id));
        }

        let resolved_path =
            dunce::canonicalize(&input.path).unwrap_or_else(|_| input.path.clone());
        let has_manifest = resolved_path.join("jys.json").is_file();
        let source = if input.use_internal_manifest && has_manifest {
            catalog::CatalogEntrySource::Internal
        } else {
            catalog::CatalogEntrySource::External
        };

        let data_dir = self.config.data_dir.clone();
        let lock = self.catalog_lock.clone();
        let entry = catalog::CatalogEntry {
            id: id.clone(),
            path: resolved_path,
            source,
            card: Some(input.card),
        };
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            catalog::add_entry(&data_dir, entry)
        })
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
        let lock = self.catalog_lock.clone();
        let id_clone = id.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            catalog::update_entry_card(&data_dir, &id_clone, card)
        })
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
        let lock = self.catalog_lock.clone();
        let removed = tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            catalog::remove_entry(&data_dir, &id)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("falha ao remover ferramenta: {err}")))??;
        self.rescan_and_emit().await?;
        Ok(removed)
    }

    /// Lê a documentação Markdown da ferramenta (`README.md`, `SKILL.md` ou `notes`).
    pub async fn read_doc(&self, tool_id: &str) -> Result<ToolDoc> {
        let tool = self.ensure_tool(tool_id).await?;
        tokio::task::spawn_blocking(move || discovery::read_doc(&tool))
            .await
            .map_err(|err| CoreError::Internal(format!("leitura de documentação falhou: {err}")))?
    }

    // --- Catálogo Oficial, Pastas Vigiadas, Lote e Relocalização ---

    pub async fn list_official_catalog(&self) -> Result<OfficialCatalogView> {
        let snapshot = self.list_tools().await?;
        let official_dir = self.config.official_tools_dir.clone();
        tokio::task::spawn_blocking(move || {
            official_store::list_official_catalog(official_dir.as_deref(), &snapshot.tools)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("list_official_catalog falhou: {err}")))
    }

    pub async fn install_official_tool(&self, input: InstallOfficialToolInput) -> Result<Tool> {
        let snapshot = self.list_tools().await?;
        let official_dir = self.config.official_tools_dir.clone();
        let data_dir = self.config.data_dir.clone();
        let lock = self.catalog_lock.clone();
        let tool_id = input.tool_id.clone();

        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            official_store::install_official_tool(
                official_dir.as_deref(),
                &data_dir,
                &snapshot.tools,
                input,
            )
        })
        .await
        .map_err(|err| CoreError::Internal(format!("install_official_tool falhou: {err}")))??;

        let updated = self.rescan_and_emit().await?;
        updated
            .tools
            .into_iter()
            .find(|t| t.id == tool_id)
            .ok_or_else(|| CoreError::ToolNotFound(tool_id))
    }

    pub async fn update_official_tool(&self, tool_id: &str) -> Result<Tool> {
        let official_dir = self.config.official_tools_dir.clone();
        let data_dir = self.config.data_dir.clone();
        let lock = self.catalog_lock.clone();
        let id = tool_id.to_string();
        let id_clone = id.clone();

        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            official_store::update_official_tool(official_dir.as_deref(), &data_dir, &id_clone)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("update_official_tool falhou: {err}")))??;

        let updated = self.rescan_and_emit().await?;
        updated
            .tools
            .into_iter()
            .find(|t| t.id == id)
            .ok_or_else(|| CoreError::ToolNotFound(id))
    }

    pub async fn list_watched_folders(&self) -> Result<Vec<PathBuf>> {
        let data_dir = self.config.data_dir.clone();
        let lock = self.catalog_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            catalog::list_watched_folders(&data_dir)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("list_watched_folders falhou: {err}")))?
    }

    pub async fn add_watched_folder(&self, path: &Path) -> Result<Vec<PathBuf>> {
        let data_dir = self.config.data_dir.clone();
        let path = path.to_path_buf();
        let lock = self.catalog_lock.clone();
        let folders = tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            catalog::add_watched_folder(&data_dir, &path)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("add_watched_folder falhou: {err}")))??;

        self.refresh_tools_watcher_with(&folders);
        let _ = self.rescan_and_emit().await?;
        Ok(folders)
    }

    pub async fn remove_watched_folder(&self, path: &Path) -> Result<Vec<PathBuf>> {
        let data_dir = self.config.data_dir.clone();
        let path = path.to_path_buf();
        let lock = self.catalog_lock.clone();
        let folders = tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            catalog::remove_watched_folder(&data_dir, &path)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("remove_watched_folder falhou: {err}")))??;

        self.refresh_tools_watcher_with(&folders);
        let _ = self.rescan_and_emit().await?;
        Ok(folders)
    }

    pub async fn inspect_batch_folder(&self, path: &Path) -> Result<BatchInspection> {
        let snapshot = self.list_tools().await?;
        let data_dir = self.config.data_dir.clone();
        let path = path.to_path_buf();
        let lock = self.catalog_lock.clone();
        tokio::task::spawn_blocking(move || {
            let mut existing_dirs: Vec<PathBuf> =
                snapshot.tools.into_iter().map(|t| t.dir).collect();
            {
                let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
                if let Ok(cat) = catalog::load_catalog(&data_dir) {
                    existing_dirs.extend(cat.entries.into_iter().map(|e| e.path));
                }
            }
            discovery::inspect_batch_folder(&path, &existing_dirs)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("inspect_batch_folder falhou: {err}")))?
    }

    pub async fn add_tools_batch(&self, inputs: Vec<AddToolInput>) -> Result<Vec<Tool>> {
        if inputs.is_empty() {
            return Ok(Vec::new());
        }
        let current = self.list_tools().await?;
        let mut seen_ids: BTreeSet<String> = current.tools.iter().map(|t| t.id.clone()).collect();
        let mut ordered_ids = Vec::with_capacity(inputs.len());
        let mut entries = Vec::with_capacity(inputs.len());

        for input in inputs {
            let id = input.card.id.clone();
            if !seen_ids.insert(id.clone()) {
                return Err(CoreError::AlreadyExists(id));
            }
            let resolved_path =
                dunce::canonicalize(&input.path).unwrap_or_else(|_| input.path.clone());
            let has_manifest = resolved_path.join("jys.json").is_file();
            let source = if input.use_internal_manifest && has_manifest {
                catalog::CatalogEntrySource::Internal
            } else {
                catalog::CatalogEntrySource::External
            };
            ordered_ids.push(id.clone());
            entries.push(catalog::CatalogEntry {
                id,
                path: resolved_path,
                source,
                card: Some(input.card),
            });
        }

        let data_dir = self.config.data_dir.clone();
        let lock = self.catalog_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            catalog::add_entries_batch(&data_dir, entries)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("add_tools_batch falhou: {err}")))??;

        let snapshot = self.rescan_and_emit().await?;
        let by_id: BTreeMap<String, Tool> = snapshot
            .tools
            .into_iter()
            .map(|t| (t.id.clone(), t))
            .collect();
        let mut added = Vec::with_capacity(ordered_ids.len());
        for id in ordered_ids {
            let tool = by_id
                .get(&id)
                .cloned()
                .ok_or(CoreError::ToolNotFound(id))?;
            added.push(tool);
        }
        Ok(added)
    }

    pub async fn relocate_tool(&self, tool_id: &str, new_path: &Path) -> Result<Tool> {
        let id = tool_id.to_string();
        let new_path = new_path.to_path_buf();
        let data_dir = self.config.data_dir.clone();
        let lock = self.catalog_lock.clone();
        let id_clone = id.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            catalog::relocate_entry(&data_dir, &id_clone, &new_path)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("relocate_tool falhou: {err}")))??;

        let snapshot = self.rescan_and_emit().await?;
        snapshot
            .tools
            .into_iter()
            .find(|t| t.id == id)
            .ok_or_else(|| CoreError::ToolNotFound(id))
    }

    /// Resolve o diretório de um caminho de problema (relativo ao workspace ou absoluto)
    /// para abrir no gerenciador de arquivos do sistema.
    pub fn resolve_issue_folder(&self, raw_path: &str) -> Result<PathBuf> {
        let trimmed = raw_path.trim();
        if trimmed.is_empty() {
            return Err(CoreError::CwdInvalid("caminho vazio".into()));
        }
        if trimmed.contains('\0') {
            return Err(CoreError::InvalidArgs(
                "caminho contém caractere NUL".into(),
            ));
        }
        let raw = Path::new(trimmed);
        let is_abs = raw.is_absolute();
        if !is_abs
            && raw.components().any(|component| {
                matches!(
                    component,
                    std::path::Component::ParentDir
                        | std::path::Component::RootDir
                        | std::path::Component::Prefix(_)
                )
            })
        {
            return Err(CoreError::InvalidArgs(format!(
                "caminho relativo fora do workspace não permitido: {trimmed}"
            )));
        }
        let candidate = if is_abs {
            raw.to_path_buf()
        } else {
            self.config.workspace_dir.join(raw)
        };
        let resolved = if candidate.is_dir() {
            dunce::canonicalize(&candidate).map_err(|err| {
                CoreError::CwdInvalid(format!("pasta inacessível ({}): {err}", candidate.display()))
            })?
        } else if candidate.is_file() {
            let parent = candidate.parent().ok_or_else(|| {
                CoreError::CwdInvalid(format!("pasta não encontrada: {}", candidate.display()))
            })?;
            if !parent.is_dir() {
                return Err(CoreError::CwdInvalid(format!(
                    "pasta não encontrada: {}",
                    candidate.display()
                )));
            }
            dunce::canonicalize(parent).map_err(|err| {
                CoreError::CwdInvalid(format!("pasta inacessível ({}): {err}", parent.display()))
            })?
        } else {
            return Err(CoreError::CwdInvalid(format!(
                "pasta não encontrada: {}",
                candidate.display()
            )));
        };

        if !is_abs {
            let ws_canon = dunce::canonicalize(&self.config.workspace_dir).map_err(|err| {
                CoreError::CwdInvalid(format!(
                    "workspace inacessível ({}): {err}",
                    self.config.workspace_dir.display()
                ))
            })?;
            if !resolved.starts_with(&ws_canon) {
                return Err(CoreError::InvalidArgs(format!(
                    "caminho relativo escapa do workspace: {trimmed}"
                )));
            }
        }

        Ok(resolved)
    }

    // --- Backup e Portabilidade ---

    pub async fn export_backup(&self, dest_path: &Path) -> Result<BackupSummary> {
        let data_dir = self.config.data_dir.clone();
        let workspace_dir = self.config.workspace_dir.clone();
        let store = self.store.clone();
        let dest = dest_path.to_path_buf();
        let cat_lock = self.catalog_lock.clone();
        let org_lock = self.organization_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _cat_guard = cat_lock.lock().unwrap_or_else(|e| e.into_inner());
            let _org_guard = org_lock.lock().unwrap_or_else(|e| e.into_inner());
            backup::export_backup(&data_dir, &workspace_dir, &store, &dest)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("export_backup falhou: {err}")))?
    }

    pub async fn inspect_backup(&self, src_path: &Path) -> Result<BackupSummary> {
        let data_dir = self.config.data_dir.clone();
        let src = src_path.to_path_buf();
        let cat_lock = self.catalog_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _cat_guard = cat_lock.lock().unwrap_or_else(|e| e.into_inner());
            backup::inspect_backup(&src, &data_dir)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("inspect_backup falhou: {err}")))?
    }

    pub async fn import_backup(
        &self,
        src_path: &Path,
        mode: BackupImportMode,
    ) -> Result<BackupImportResult> {
        let data_dir = self.config.data_dir.clone();
        let workspace_dir = self.config.workspace_dir.clone();
        let store = self.store.clone();
        let src = src_path.to_path_buf();
        let cat_lock = self.catalog_lock.clone();
        let org_lock = self.organization_lock.clone();

        let (result, watched_folders) = tokio::task::spawn_blocking(move || {
            let _cat_guard = cat_lock.lock().unwrap_or_else(|e| e.into_inner());
            let _org_guard = org_lock.lock().unwrap_or_else(|e| e.into_inner());
            let result = backup::import_backup(&src, mode, &data_dir, &workspace_dir, &store)?;
            let folders = catalog::list_watched_folders(&data_dir)?;
            Ok::<_, CoreError>((result, folders))
        })
        .await
        .map_err(|err| CoreError::Internal(format!("import_backup falhou: {err}")))??;

        self.refresh_tools_watcher_with(&watched_folders);
        let _ = self.rescan_and_emit().await?;
        Ok(result)
    }

    // --- Organização e busca ---

    /// Visão atual da organização (conciliada com `status`, `tags` e `notes` das fichas).
    pub async fn organization(&self) -> Result<OrganizationView> {
        let tools = self.list_tools().await?.tools;
        let workspace_dir = self.config.workspace_dir.clone();
        let lock = self.organization_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            organization::organization_view(&workspace_dir, &tools)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("leitura da organização falhou: {err}")))
    }

    pub async fn update_tool_meta(
        &self,
        tool_id: &str,
        patch: ToolOrgPatch,
    ) -> Result<OrganizationView> {
        self.ensure_tool(tool_id).await?;
        let id = tool_id.to_string();
        self.mutate_organization("update_tool_meta", move |workspace_dir| {
            organization::update_tool_meta(workspace_dir, &id, &patch)?;
            Ok(())
        })
        .await
    }

    pub async fn update_tool_page(
        &self,
        tool_id: &str,
        page: ToolPageInput,
    ) -> Result<OrganizationView> {
        self.ensure_tool(tool_id).await?;
        let id = tool_id.to_string();
        self.mutate_organization("update_tool_page", move |workspace_dir| {
            organization::update_tool_page(workspace_dir, &id, &page)?;
            Ok(())
        })
        .await
    }

    pub async fn set_tool_relations(
        &self,
        tool_id: &str,
        uses: Vec<String>,
    ) -> Result<OrganizationView> {
        self.ensure_tool(tool_id).await?;
        let id = tool_id.to_string();
        self.mutate_organization("set_tool_relations", move |workspace_dir| {
            organization::set_tool_relations(workspace_dir, &id, &uses)?;
            Ok(())
        })
        .await
    }

    pub async fn create_collection(&self, input: CollectionInput) -> Result<OrganizationView> {
        self.mutate_organization("create_collection", move |workspace_dir| {
            organization::create_collection(workspace_dir, &input)?;
            Ok(())
        })
        .await
    }

    pub async fn update_collection(
        &self,
        collection_id: &str,
        input: CollectionInput,
    ) -> Result<OrganizationView> {
        let id = collection_id.to_string();
        self.mutate_organization("update_collection", move |workspace_dir| {
            organization::update_collection(workspace_dir, &id, &input)?;
            Ok(())
        })
        .await
    }

    pub async fn delete_collection(&self, collection_id: &str) -> Result<OrganizationView> {
        let id = collection_id.to_string();
        self.mutate_organization("delete_collection", move |workspace_dir| {
            organization::delete_collection(workspace_dir, &id)?;
            Ok(())
        })
        .await
    }

    pub async fn relink_orphan(&self, old_id: &str, new_id: &str) -> Result<OrganizationView> {
        let _ = self.list_tools().await?;
        if self.snapshot_valid_ids().contains(old_id) {
            return Err(CoreError::InvalidArgs(format!(
                "{old_id} não é um órfão (é uma ferramenta válida do catálogo)"
            )));
        }
        self.ensure_tool(new_id).await?;
        let old = old_id.to_string();
        let new = new_id.to_string();
        self.mutate_organization("relink_orphan", move |workspace_dir| {
            organization::relink_orphan(workspace_dir, &old, &new)?;
            Ok(())
        })
        .await
    }

    pub async fn delete_orphan(&self, orphan_id: &str) -> Result<OrganizationView> {
        let _ = self.list_tools().await?;
        if self.snapshot_valid_ids().contains(orphan_id) {
            return Err(CoreError::InvalidArgs(format!(
                "{orphan_id} não é um órfão (é uma ferramenta válida do catálogo)"
            )));
        }
        let id = orphan_id.to_string();
        self.mutate_organization("delete_orphan", move |workspace_dir| {
            organization::delete_orphan(workspace_dir, &id)?;
            Ok(())
        })
        .await
    }

    /// Registra a abertura de uma ferramenta nos recentes (SQLite).
    pub async fn mark_tool_opened(&self, tool_id: &str) -> Result<()> {
        self.ensure_tool(tool_id).await?;
        let store = self.store.clone();
        let id = tool_id.to_string();
        tokio::task::spawn_blocking(move || store.mark_recent_tool(&id))
            .await
            .map_err(|err| CoreError::Internal(format!("mark_tool_opened falhou: {err}")))?
    }

    /// Ferramentas recentes: somente válidas e não arquivadas, mais recentes primeiro.
    pub async fn recent_tools(&self) -> Result<Vec<RecentTool>> {
        let view = self.organization().await?;
        let store = self.store.clone();
        let recent = tokio::task::spawn_blocking(move || store.list_recent_tools())
            .await
            .map_err(|err| CoreError::Internal(format!("recent_tools falhou: {err}")))??;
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
        let lock = self.organization_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            organization::search_catalog(&workspace_dir, &snapshot.tools, &query, include_archived)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("busca falhou: {err}")))
    }

    // --- Execução simples ---

    /// Inicia uma ação com comando (`open`, `run` ou `install`).
    pub async fn run_tool_action(&self, request: RunActionRequest) -> Result<RunRecord> {
        let tool = self.ensure_tool(&request.tool_id).await?;
        self.runs.start_action(&tool, request).await
    }

    pub async fn stop_run(&self, run_id: &str) -> Result<RunRecord> {
        self.runs.stop(run_id).await
    }

    pub async fn get_run_logs(&self, run_id: &str) -> Result<Vec<RunLogEntry>> {
        let store = self.store.clone();
        let id = run_id.to_string();
        tokio::task::spawn_blocking(move || {
            if store.get_run(&id)?.is_none() {
                return Err(CoreError::RunNotFound(id));
            }
            store.get_run_logs(&id)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("get_run_logs falhou: {err}")))?
    }

    pub async fn get_latest_run(&self, tool_id: &str) -> Result<Option<RunRecord>> {
        let store = self.store.clone();
        let id = tool_id.to_string();
        tokio::task::spawn_blocking(move || store.latest_run_for_tool(&id))
            .await
            .map_err(|err| CoreError::Internal(format!("get_latest_run falhou: {err}")))?
    }

    pub async fn list_tool_runs(
        &self,
        tool_id: &str,
        limit: Option<usize>,
    ) -> Result<Vec<RunRecord>> {
        let store = self.store.clone();
        let id = tool_id.to_string();
        let cap = limit.unwrap_or(50).min(50);
        tokio::task::spawn_blocking(move || store.list_runs_for_tool(&id, cap))
            .await
            .map_err(|err| CoreError::Internal(format!("list_tool_runs falhou: {err}")))?
    }

    // --- Integrações MCP e Skill ---

    fn read_integration_workspace_sync(
        store: &state::Store,
        default_workspace: &Path,
    ) -> Result<IntegrationWorkspaceView> {
        let raw_current = store
            .get_preference(PREF_INTEGRATION_WORKSPACE)?
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let (current, is_custom) = match raw_current {
            Some(path_str) => (PathBuf::from(path_str), true),
            None => (default_workspace.to_path_buf(), false),
        };
        let exists = current.is_dir();
        let recent = store
            .get_preference(PREF_INTEGRATION_RECENT_WORKSPACES)?
            .and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok())
            .unwrap_or_default()
            .into_iter()
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
            .collect();
        Ok(IntegrationWorkspaceView {
            current,
            default_workspace: default_workspace.to_path_buf(),
            is_custom,
            exists,
            recent,
        })
    }

    pub async fn integration_workspace(&self) -> Result<IntegrationWorkspaceView> {
        let store = self.store.clone();
        let default_ws = self.config.workspace_dir.clone();
        tokio::task::spawn_blocking(move || {
            Self::read_integration_workspace_sync(&store, &default_ws)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("integration_workspace falhou: {err}")))?
    }

    pub async fn set_integration_workspace(
        &self,
        path: Option<PathBuf>,
    ) -> Result<IntegrationWorkspaceView> {
        let store = self.store.clone();
        let default_ws = self.config.workspace_dir.clone();
        let lock = self.integrations_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            match path {
                Some(raw) => {
                    if !raw.is_dir() {
                        return Err(CoreError::CwdInvalid(format!(
                            "pasta de projeto não encontrada: {}",
                            raw.display()
                        )));
                    }
                    let resolved = dunce::canonicalize(&raw).map_err(|err| {
                        CoreError::CwdInvalid(format!(
                            "pasta de projeto inacessível ({}): {err}",
                            raw.display()
                        ))
                    })?;
                    let resolved_str = resolved.to_string_lossy().into_owned();
                    store.set_preference(PREF_INTEGRATION_WORKSPACE, &resolved_str)?;

                    let mut recent = store
                        .get_preference(PREF_INTEGRATION_RECENT_WORKSPACES)?
                        .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
                        .unwrap_or_default();
                    recent.retain(|item| {
                        if cfg!(windows) {
                            !item.eq_ignore_ascii_case(&resolved_str)
                        } else {
                            item != &resolved_str
                        }
                    });
                    recent.insert(0, resolved_str);
                    recent.truncate(MAX_RECENT_INTEGRATION_WORKSPACES);
                    let json = serde_json::to_string(&recent)?;
                    store.set_preference(PREF_INTEGRATION_RECENT_WORKSPACES, &json)?;
                }
                None => {
                    store.set_preference(PREF_INTEGRATION_WORKSPACE, "")?;
                }
            }
            Self::read_integration_workspace_sync(&store, &default_ws)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("set_integration_workspace falhou: {err}")))?
    }

    pub async fn list_all_activations(&self) -> Result<Vec<ToolActivationSummary>> {
        let snapshot = self.list_tools().await?;
        let store = self.store.clone();
        let default_ws = self.config.workspace_dir.clone();
        let lock = self.integrations_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            let workspace_dir = Self::read_integration_workspace_sync(&store, &default_ws)?.current;
            integrations::list_all_activations(&store, &workspace_dir, &snapshot.tools)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("list_all_activations falhou: {err}")))?
    }

    pub async fn list_activations(&self, tool_id: &str) -> Result<Vec<ActivationStatus>> {
        let tool = self.ensure_tool(tool_id).await?;
        let store = self.store.clone();
        let default_ws = self.config.workspace_dir.clone();
        let lock = self.integrations_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            let workspace_dir = Self::read_integration_workspace_sync(&store, &default_ws)?.current;
            integrations::list_activations(&store, &workspace_dir, &tool)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("list_activations falhou: {err}")))?
    }

    pub async fn apply_mcp_config(&self, tool_id: &str, agent: Agent) -> Result<ActivationStatus> {
        let tool = self.ensure_tool(tool_id).await?;
        let store = self.store.clone();
        let default_ws = self.config.workspace_dir.clone();
        let lock = self.integrations_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            let workspace_dir = Self::read_integration_workspace_sync(&store, &default_ws)?.current;
            integrations::apply_mcp_config(&store, &workspace_dir, &tool, agent)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("apply_mcp_config falhou: {err}")))?
    }

    pub async fn remove_mcp_config(&self, tool_id: &str, agent: Agent) -> Result<ActivationStatus> {
        let tool = self.ensure_tool(tool_id).await?;
        let store = self.store.clone();
        let default_ws = self.config.workspace_dir.clone();
        let lock = self.integrations_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            let workspace_dir = Self::read_integration_workspace_sync(&store, &default_ws)?.current;
            integrations::remove_mcp_config(&store, &workspace_dir, &tool, agent)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("remove_mcp_config falhou: {err}")))?
    }

    pub async fn install_skill(&self, tool_id: &str, agent: Agent) -> Result<ActivationStatus> {
        let tool = self.ensure_tool(tool_id).await?;
        let store = self.store.clone();
        let default_ws = self.config.workspace_dir.clone();
        let lock = self.integrations_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            let workspace_dir = Self::read_integration_workspace_sync(&store, &default_ws)?.current;
            integrations::install_skill(&store, &workspace_dir, &tool, agent)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("install_skill falhou: {err}")))?
    }

    pub async fn copy_skill(&self, tool_id: &str, target_dir: &Path) -> Result<String> {
        let tool = self.ensure_tool(tool_id).await?;
        let target = target_dir.to_path_buf();
        let lock = self.integrations_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            integrations::copy_skill(&tool, &target)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("copy_skill falhou: {err}")))?
    }

    pub async fn remove_skill(&self, tool_id: &str, agent: Agent) -> Result<ActivationStatus> {
        let tool = self.ensure_tool(tool_id).await?;
        let store = self.store.clone();
        let default_ws = self.config.workspace_dir.clone();
        let lock = self.integrations_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            let workspace_dir = Self::read_integration_workspace_sync(&store, &default_ws)?.current;
            integrations::remove_skill(&store, &workspace_dir, &tool, agent)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("remove_skill falhou: {err}")))?
    }

    pub async fn remove_orphan_integration(
        &self,
        input: RemoveOrphanIntegrationInput,
    ) -> Result<()> {
        let store = self.store.clone();
        let lock = self.integrations_lock.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            integrations::remove_orphan_integration(
                &store,
                &input.tool_id,
                input.agent,
                input.kind,
                &input.target_path,
            )
        })
        .await
        .map_err(|err| CoreError::Internal(format!("remove_orphan_integration falhou: {err}")))?
    }

    // --- Atalhos e caminhos ---

    /// Retorna o diretório absoluto da ferramenta.
    pub async fn resolve_tool_dir(&self, tool_id: &str) -> Result<PathBuf> {
        Ok(self.ensure_tool(tool_id).await?.dir)
    }

    /// Resolve o alvo de `actions.open.path` (URL `http`/`https`, caminho absoluto ou relativo).
    pub async fn resolve_open_target(&self, tool_id: &str) -> Result<String> {
        let tool = self.ensure_tool(tool_id).await?;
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
    pub async fn resolve_shortcut(
        &self,
        tool_id: &str,
        preference_key: &str,
    ) -> Result<ResolvedCommand> {
        let tool = self.ensure_tool(tool_id).await?;
        let store = self.store.clone();
        let pref_key = preference_key.to_string();
        tokio::task::spawn_blocking(move || {
            let raw = store
                .get_preference(&pref_key)?
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| {
                    CoreError::InvalidConfig(format!(
                        "atalho não configurado ({pref_key}); defina a lista de argumentos em Preferências"
                    ))
                })?;
            let template = organization::parse_shortcut_argv(&raw)?;
            organization::resolve_shortcut_command(&tool.dir, &template)
        })
        .await
        .map_err(|err| CoreError::Internal(format!("resolve_shortcut falhou: {err}")))?
    }

    /// Abre a pasta da ferramenta no editor configurado em Preferências.
    pub async fn open_tool_editor(&self, tool_id: &str) -> Result<ResolvedCommand> {
        self.spawn_shortcut(tool_id, organization::PREF_EDITOR_ARGV)
            .await
    }

    /// Abre o terminal na pasta da ferramenta usando o comando configurado em Preferências.
    pub async fn open_tool_terminal(&self, tool_id: &str) -> Result<ResolvedCommand> {
        self.spawn_shortcut(tool_id, organization::PREF_TERMINAL_ARGV)
            .await
    }

    async fn spawn_shortcut(
        &self,
        tool_id: &str,
        preference_key: &str,
    ) -> Result<ResolvedCommand> {
        let resolved = self.resolve_shortcut(tool_id, preference_key).await?;
        let spawned = resolved.clone();
        tokio::task::spawn_blocking(move || {
            std::process::Command::new(&spawned.program)
                .args(&spawned.args)
                .current_dir(&spawned.cwd)
                .spawn()?;
            Ok::<_, CoreError>(())
        })
        .await
        .map_err(|err| CoreError::Internal(format!("spawn_shortcut falhou: {err}")))??;
        Ok(resolved)
    }

    // --- Preferências e encerramento ---

    pub async fn get_preferences(&self) -> Result<BTreeMap<String, String>> {
        let store = self.store.clone();
        tokio::task::spawn_blocking(move || store.get_preferences())
            .await
            .map_err(|err| CoreError::Internal(format!("get_preferences falhou: {err}")))?
    }

    pub async fn set_preference(&self, key: &str, value: &str) -> Result<()> {
        let store = self.store.clone();
        let key = key.to_string();
        let value = value.to_string();
        tokio::task::spawn_blocking(move || store.set_preference(&key, &value))
            .await
            .map_err(|err| CoreError::Internal(format!("set_preference falhou: {err}")))?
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

    #[test]
    fn search_catalog_preserva_campo_com_maior_score() {
        let ws = tempfile::tempdir().unwrap();
        let card = ToolCard {
            schema_version: Some(2),
            id: "alpha".into(),
            name: "Alpha Tool".into(),
            tool_type: ToolType::Cli,
            description: Some("Ferramenta genérica".into()),
            version: None,
            status: Some(ToolStatus::Ready),
            category: None,
            tags: None,
            users: None,
            link: None,
            notes: Some("menciona alpha nas notas".into()),
            actions: None,
        };
        let tool = Tool::from_card(
            card,
            ws.path().join("alpha"),
            ToolSource::External,
            true,
            Vec::new(),
        );
        let hits = organization::search_catalog(ws.path(), &[tool], "alpha", true);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].field, "id");
        assert_eq!(hits[0].snippet.as_deref(), Some("alpha"));
    }

    #[test]
    fn load_organization_aceita_utf8_com_bom() {
        let ws = tempfile::tempdir().unwrap();
        let org_dir = ws.path().join(".jysnexus");
        std::fs::create_dir_all(&org_dir).unwrap();
        std::fs::write(
            org_dir.join("organization.json"),
            "\u{feff}{\"schemaVersion\":1,\"collections\":[],\"tools\":{}}\n",
        )
        .unwrap();
        let org = organization::load_organization(ws.path()).unwrap();
        assert_eq!(org.schema_version, 1);
    }

    #[test]
    fn copy_skill_rejeita_destino_dentro_da_propria_pasta() {
        let ws = tempfile::tempdir().unwrap();
        let skill_dir = ws.path().join("minha-skill");
        std::fs::create_dir_all(&skill_dir).unwrap();
        std::fs::write(skill_dir.join("SKILL.md"), "# Skill").unwrap();
        let card = ToolCard {
            schema_version: Some(2),
            id: "minha-skill".into(),
            name: "Minha Skill".into(),
            tool_type: ToolType::Skill,
            description: None,
            version: None,
            status: Some(ToolStatus::Ready),
            category: None,
            tags: None,
            users: None,
            link: None,
            notes: None,
            actions: None,
        };
        let tool = Tool::from_card(
            card,
            skill_dir.clone(),
            ToolSource::External,
            true,
            Vec::new(),
        );
        let err = integrations::copy_skill(&tool, &skill_dir.join("sub")).unwrap_err();
        assert_eq!(err.code(), "invalid_args");
    }

    #[tokio::test]
    async fn add_tool_rejeita_id_duplicado_com_tools_do_workspace() {
        let ws = tempfile::tempdir().unwrap();
        let existing = ws.path().join("tools").join("minha-cli");
        std::fs::create_dir_all(&existing).unwrap();
        std::fs::write(
            existing.join("jys.json"),
            r#"{"schemaVersion":2,"id":"minha-cli","name":"Minha CLI","type":"cli"}"#,
        )
        .unwrap();
        let ext_dir = ws.path().join("externa");
        std::fs::create_dir_all(&ext_dir).unwrap();

        let core = Core::open(CoreConfig {
            workspace_dir: ws.path().to_path_buf(),
            tools_dir: ws.path().join("tools"),
            data_dir: ws.path().join("data"),
            official_tools_dir: None,
        })
        .await
        .unwrap();

        let err = core
            .add_tool(AddToolInput {
                path: ext_dir,
                use_internal_manifest: false,
                card: ToolCard {
                    schema_version: Some(2),
                    id: "minha-cli".into(),
                    name: "Duplicada".into(),
                    tool_type: ToolType::Cli,
                    description: None,
                    version: None,
                    status: None,
                    category: None,
                    tags: None,
                    users: None,
                    link: None,
                    notes: None,
                    actions: None,
                },
            })
            .await
            .unwrap_err();
        assert_eq!(err.code(), "already_exists");
        let snapshot = core.list_tools().await.unwrap();
        assert_eq!(snapshot.tools.len(), 1);
        assert_eq!(snapshot.tools[0].id, "minha-cli");
        core.shutdown().await;
    }

    #[tokio::test]
    async fn resolve_issue_folder_rejeita_traversal_e_aceita_relativo_e_absoluto() {
        let root = tempfile::tempdir().unwrap();
        let ws = root.path().join("workspace");
        let tool_dir = ws.join("tools").join("cli").join("scriptorium");
        let outside_dir = root.path().join("OutsideSecret");
        std::fs::create_dir_all(&tool_dir).unwrap();
        std::fs::create_dir_all(&outside_dir).unwrap();
        std::fs::write(tool_dir.join("jys.json"), b"{}").unwrap();

        let core = Core::open(CoreConfig {
            workspace_dir: ws.clone(),
            tools_dir: ws.join("tools"),
            data_dir: ws.join("data"),
            official_tools_dir: None,
        })
        .await
        .unwrap();

        let err = core.resolve_issue_folder("../OutsideSecret").unwrap_err();
        assert_eq!(err.code(), "invalid_args");

        let err_nested = core
            .resolve_issue_folder("tools/../../OutsideSecret")
            .unwrap_err();
        assert_eq!(err_nested.code(), "invalid_args");

        #[cfg(windows)]
        {
            let err_root = core.resolve_issue_folder("\\OutsideSecret").unwrap_err();
            assert_eq!(err_root.code(), "invalid_args");
            let err_drive = core.resolve_issue_folder("C:OutsideSecret").unwrap_err();
            assert_eq!(err_drive.code(), "invalid_args");
        }

        let resolved_rel = core.resolve_issue_folder("tools/cli/scriptorium").unwrap();
        assert_eq!(resolved_rel, dunce::canonicalize(&tool_dir).unwrap());

        let resolved_file_parent = core
            .resolve_issue_folder("tools/cli/scriptorium/jys.json")
            .unwrap();
        assert_eq!(
            resolved_file_parent,
            dunce::canonicalize(&tool_dir).unwrap()
        );

        let resolved_abs = core
            .resolve_issue_folder(outside_dir.to_str().unwrap())
            .unwrap();
        assert_eq!(resolved_abs, dunce::canonicalize(&outside_dir).unwrap());

        core.shutdown().await;
    }
}
