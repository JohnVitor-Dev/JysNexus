/**
 * Contrato tipado entre a UI e a casca Tauri (Catálogo v2).
 *
 * A UI nunca chama `invoke`/`listen` diretamente: tudo passa por aqui. Os tipos espelham
 * `crates/core/src/model.rs` (serde camelCase).
 */
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

// ---------------------------------------------------------------------------
// Tipos do domínio (espelham o core v2)
// ---------------------------------------------------------------------------

export type UserType = 'human' | 'agent';
export type ToolType = 'app' | 'cli' | 'mcp' | 'skill' | 'other';
export type ToolStatus = 'idea' | 'development' | 'ready' | 'archived';
export type ToolSource = 'workspace' | 'watched' | 'internal' | 'external';
export type ActionKind = 'open' | 'run' | 'install';
export type AgentId = 'opencode' | 'copilot' | 'cursor' | 'claude' | 'agents';
export type IntegrationKind = 'mcp' | 'skill';

export interface OpenAction {
  label?: string | null;
  path?: string | null;
  command?: string[] | null;
  cwd?: string | null;
}

export interface RunAction {
  label?: string | null;
  command: string[];
  cwd?: string | null;
}

export interface InstallAction {
  label?: string | null;
  instructions?: string | null;
  command?: string[] | null;
  cwd?: string | null;
}

export interface McpAction {
  serverName?: string | null;
  instructions?: string | null;
  config?: Record<string, unknown> | null;
}

export interface SkillAction {
  entry?: string | null;
  instructions?: string | null;
}

export interface ToolActions {
  open?: OpenAction | null;
  run?: RunAction | null;
  install?: InstallAction | null;
  mcp?: McpAction | null;
  skill?: SkillAction | null;
}

export interface ToolCard {
  schemaVersion?: number | null;
  id: string;
  name: string;
  type: ToolType;
  description?: string | null;
  version?: string | null;
  status?: ToolStatus | null;
  category?: string | null;
  tags?: string[] | null;
  users?: UserType[] | null;
  link?: string | null;
  notes?: string | null;
  actions?: ToolActions | null;
}

export type IssueSeverity = 'error' | 'warning';

export interface ToolIssue {
  severity: IssueSeverity;
  code: string;
  message: string;
  toolId?: string | null;
  path?: string | null;
  jsonPath?: string | null;
}

export interface Tool {
  id: string;
  name: string;
  type: ToolType;
  description: string;
  version: string;
  status: ToolStatus;
  category: string;
  tags: string[];
  users: UserType[];
  link?: string | null;
  notes: string;
  actions: ToolActions;
  card: ToolCard;
  dir: string;
  source: ToolSource;
  pathExists: boolean;
  warnings: ToolIssue[];
}

export interface ToolSnapshot {
  tools: Tool[];
  issues: ToolIssue[];
  scannedAt: string;
  toolsDir: string;
}

export interface FolderInspection {
  path: string;
  folderName: string;
  exists: boolean;
  hasManifest: boolean;
  manifestError?: string | null;
  hasReadme: boolean;
  hasSkillMd: boolean;
  suggestedCard: ToolCard;
}

export interface AddToolInput {
  path: string;
  card: ToolCard;
  useInternalManifest?: boolean;
}

export type DocSource = 'readme' | 'skill' | 'notes' | 'none';

export interface ToolDoc {
  toolId: string;
  source: DocSource;
  content: string;
}

export interface ResolvedCommand {
  program: string;
  args: string[];
  cwd: string;
}

export interface RunActionRequest {
  toolId: string;
  action: ActionKind;
  argsOverride?: string[] | null;
}

export type RunStatus = 'running' | 'exited' | 'failed' | 'stopped' | 'interrupted';

export interface RunRecord {
  id: string;
  toolId: string;
  action: ActionKind;
  command: ResolvedCommand;
  status: RunStatus;
  exitCode: number | null;
  startedAt: string;
  endedAt: string | null;
}

export type LogStream = 'stdout' | 'stderr' | 'system';

export interface LogEntry {
  runId: string;
  seq: number;
  stream: LogStream;
  text: string;
  ts: string;
}

export type ActivationState = 'active' | 'inactive' | 'modified' | 'conflict' | 'error';

export interface ActivationStatus {
  agent: AgentId;
  kind: IntegrationKind;
  state: ActivationState;
  available: boolean;
  message?: string | null;
  targetPath?: string | null;
  entryKey?: string | null;
  snippet?: string | null;
}

export interface OfficialCategory {
  id: string;
  name: string;
  description: string;
}

export interface OfficialCatalogItem {
  relativePath: string;
  category: string;
  featured: boolean;
  card: ToolCard;
  installed: boolean;
  installedDir?: string | null;
  installedVersion?: string | null;
  updateAvailable?: boolean;
}

export interface IntegrationWorkspaceView {
  current: string;
  defaultWorkspace: string;
  isCustom: boolean;
  exists: boolean;
  recent: string[];
}

export interface RemoveOrphanIntegrationInput {
  toolId: string;
  agent: AgentId;
  kind: IntegrationKind;
  targetPath: string;
}

export interface OfficialCatalogView {
  available: boolean;
  rootDir?: string | null;
  categories: OfficialCategory[];
  items: OfficialCatalogItem[];
  error?: string | null;
}

export interface InstallOfficialToolInput {
  toolId: string;
  targetParentDir?: string | null;
}

export interface ToolActivationSummary {
  toolId: string;
  toolName: string;
  type: ToolType;
  inCatalog: boolean;
  activations: ActivationStatus[];
}

export interface BatchInspection {
  rootPath: string;
  exists: boolean;
  candidates: FolderInspection[];
  skippedExisting: number;
}

export type BackupImportMode = 'merge' | 'replace';

export interface BackupSummary {
  exportedAt?: string | null;
  appVersion?: string | null;
  catalogEntries: number;
  watchedFolders: number;
  collections: number;
  organizedTools: number;
  missingPathsOnHost: number;
  conflictingToolIds: string[];
}

export interface BackupImportResult {
  addedTools: number;
  skippedTools: number;
  addedWatchedFolders: number;
  mergedCollections: number;
  warnings: string[];
}

export type PreferenceMap = Record<string, string>;

// ---------------------------------------------------------------------------
// Organização do catálogo
// ---------------------------------------------------------------------------

export interface Collection {
  id: string;
  name: string;
  description: string;
  color?: string | null;
}

export interface CollectionInput {
  id?: string | null;
  name: string;
  description?: string | null;
  color?: string | null;
}

export interface PendingItem {
  id: string;
  text: string;
  done: boolean;
}

export interface ToolOrganizationView {
  toolId: string;
  status: ToolStatus;
  favorite: boolean;
  collections: string[];
  tags: string[];
  purpose: string;
  howTo: string;
  examples: string;
  notes: string;
  pending: PendingItem[];
  uses: string[];
  usedBy: string[];
}

export interface OrganizationView {
  collections: Collection[];
  tools: Record<string, ToolOrganizationView>;
  orphans: ToolOrganizationView[];
  error?: string | null;
}

export interface ToolOrgPatch {
  status?: ToolStatus | null;
  favorite?: boolean | null;
  collections?: string[] | null;
  tags?: string[] | null;
}

export interface ToolPageInput {
  purpose: string;
  howTo: string;
  examples: string;
  notes: string;
  pending: PendingItem[];
}

export interface RecentTool {
  toolId: string;
  openedAt: string;
}

export type SearchOrigin = 'metadata' | 'tag' | 'page' | 'docs';

export interface SearchHit {
  toolId: string;
  score: number;
  origin: SearchOrigin;
  field: string;
  snippet?: string | null;
}

/** Formato dos erros devolvidos pelo core/Tauri. */
export interface CoreErrorPayload {
  code: string;
  message: string;
}

export function isCoreError(value: unknown): value is CoreErrorPayload {
  return (
    typeof value === 'object' &&
    value !== null &&
    'code' in value &&
    'message' in value &&
    typeof (value as CoreErrorPayload).code === 'string' &&
    typeof (value as CoreErrorPayload).message === 'string'
  );
}

export function errorMessage(value: unknown): string {
  if (isCoreError(value)) return value.message;
  if (value instanceof Error) return value.message;
  if (typeof value === 'string') return value;
  return 'Erro inesperado.';
}

// ---------------------------------------------------------------------------
// Comandos (invoke)
// ---------------------------------------------------------------------------

export const api = {
  ping(): Promise<string> {
    return invoke<string>('ping');
  },

  // Catálogo
  listTools(): Promise<ToolSnapshot> {
    return invoke<ToolSnapshot>('list_tools');
  },

  rescanTools(): Promise<ToolSnapshot> {
    return invoke<ToolSnapshot>('rescan_tools');
  },

  readToolDoc(toolId: string): Promise<ToolDoc> {
    return invoke<ToolDoc>('read_tool_doc', { toolId });
  },

  pickFolder(): Promise<string | null> {
    return invoke<string | null>('pick_folder');
  },

  inspectFolder(path: string): Promise<FolderInspection> {
    return invoke<FolderInspection>('inspect_folder', { path });
  },

  addTool(input: AddToolInput): Promise<Tool> {
    return invoke<Tool>('add_tool', { input });
  },

  updateToolCard(toolId: string, card: ToolCard): Promise<Tool> {
    return invoke<Tool>('update_tool_card', { toolId, card });
  },

  removeTool(toolId: string): Promise<void> {
    return invoke<void>('remove_tool', { toolId });
  },

  // Ações e execução
  openToolAction(toolId: string): Promise<void> {
    return invoke<void>('open_tool_action', { toolId });
  },

  runToolAction(request: RunActionRequest): Promise<RunRecord> {
    return invoke<RunRecord>('run_tool_action', { request });
  },

  stopRun(runId: string): Promise<RunRecord> {
    return invoke<RunRecord>('stop_run', { runId });
  },

  getRunLogs(runId: string): Promise<LogEntry[]> {
    return invoke<LogEntry[]>('get_run_logs', { runId });
  },

  getLatestRun(toolId: string): Promise<RunRecord | null> {
    return invoke<RunRecord | null>('get_latest_run', { toolId });
  },

  // Integrações MCP e Skill
  listActivations(toolId: string): Promise<ActivationStatus[]> {
    return invoke<ActivationStatus[]>('list_activations', { toolId });
  },

  applyMcpConfig(toolId: string, agent: AgentId): Promise<ActivationStatus> {
    return invoke<ActivationStatus>('apply_mcp_config', { toolId, agent });
  },

  removeMcpConfig(toolId: string, agent: AgentId): Promise<ActivationStatus> {
    return invoke<ActivationStatus>('remove_mcp_config', { toolId, agent });
  },

  installSkill(toolId: string, agent: AgentId): Promise<ActivationStatus> {
    return invoke<ActivationStatus>('install_skill', { toolId, agent });
  },

  copySkill(toolId: string, targetDir: string): Promise<string> {
    return invoke<string>('copy_skill', { toolId, targetDir });
  },

  removeSkill(toolId: string, agent: AgentId): Promise<ActivationStatus> {
    return invoke<ActivationStatus>('remove_skill', { toolId, agent });
  },

  // Organização, busca, atalhos e preferências
  getPreferences(): Promise<PreferenceMap> {
    return invoke<PreferenceMap>('get_preferences');
  },

  setPreference(key: string, value: string): Promise<void> {
    return invoke<void>('set_preference', { key, value });
  },

  getOrganization(): Promise<OrganizationView> {
    return invoke<OrganizationView>('get_organization');
  },

  updateToolMeta(toolId: string, patch: ToolOrgPatch): Promise<OrganizationView> {
    return invoke<OrganizationView>('update_tool_meta', { toolId, patch });
  },

  updateToolPage(toolId: string, page: ToolPageInput): Promise<OrganizationView> {
    return invoke<OrganizationView>('update_tool_page', { toolId, page });
  },

  setToolRelations(toolId: string, uses: string[]): Promise<OrganizationView> {
    return invoke<OrganizationView>('set_tool_relations', { toolId, uses });
  },

  createCollection(input: CollectionInput): Promise<OrganizationView> {
    return invoke<OrganizationView>('create_collection', { input });
  },

  updateCollection(collectionId: string, input: CollectionInput): Promise<OrganizationView> {
    return invoke<OrganizationView>('update_collection', { collectionId, input });
  },

  deleteCollection(collectionId: string): Promise<OrganizationView> {
    return invoke<OrganizationView>('delete_collection', { collectionId });
  },

  relinkOrphan(oldId: string, newId: string): Promise<OrganizationView> {
    return invoke<OrganizationView>('relink_orphan', { oldId, newId });
  },

  deleteOrphan(orphanId: string): Promise<OrganizationView> {
    return invoke<OrganizationView>('delete_orphan', { orphanId });
  },

  getRecentTools(): Promise<RecentTool[]> {
    return invoke<RecentTool[]>('get_recent_tools');
  },

  markToolOpened(toolId: string): Promise<void> {
    return invoke<void>('mark_tool_opened', { toolId });
  },

  searchCatalog(query: string, includeArchived = false): Promise<SearchHit[]> {
    return invoke<SearchHit[]>('search_catalog', { query, includeArchived });
  },

  openToolFolder(toolId: string): Promise<void> {
    return invoke<void>('open_tool_folder', { toolId });
  },

  openToolEditor(toolId: string): Promise<void> {
    return invoke<void>('open_tool_editor', { toolId });
  },

  openToolTerminal(toolId: string): Promise<void> {
    return invoke<void>('open_tool_terminal', { toolId });
  },

  getAppVersion(): Promise<string> {
    return invoke<string>('get_app_version');
  },

  checkForUpdate(): Promise<UpdateInfo | null> {
    return invoke<UpdateInfo | null>('check_for_update');
  },

  installUpdate(): Promise<void> {
    return invoke<void>('install_update');
  },

  // Catálogo oficial (v0.2.0+)
  listOfficialCatalog(): Promise<OfficialCatalogView> {
    return invoke<OfficialCatalogView>('list_official_catalog');
  },

  installOfficialTool(input: InstallOfficialToolInput): Promise<Tool> {
    return invoke<Tool>('install_official_tool', { input });
  },

  updateOfficialTool(toolId: string): Promise<Tool> {
    return invoke<Tool>('update_official_tool', { toolId });
  },

  // Projeto de destino para integrações e limpeza de órfãos (v0.3.0)
  getIntegrationWorkspace(): Promise<IntegrationWorkspaceView> {
    return invoke<IntegrationWorkspaceView>('get_integration_workspace');
  },

  setIntegrationWorkspace(path: string | null): Promise<IntegrationWorkspaceView> {
    return invoke<IntegrationWorkspaceView>('set_integration_workspace', { path });
  },

  removeOrphanIntegration(input: RemoveOrphanIntegrationInput): Promise<void> {
    return invoke<void>('remove_orphan_integration', { input });
  },

  pickExecutableFile(): Promise<string | null> {
    return invoke<string | null>('pick_executable_file');
  },

  // Visão global de ativações e histórico de execuções
  listAllActivations(): Promise<ToolActivationSummary[]> {
    return invoke<ToolActivationSummary[]>('list_all_activations');
  },

  listToolRuns(toolId: string, limit?: number): Promise<RunRecord[]> {
    return invoke<RunRecord[]>('list_tool_runs', { toolId, limit });
  },

  // Pastas vigiadas, importação em lote e diagnóstico
  listWatchedFolders(): Promise<string[]> {
    return invoke<string[]>('list_watched_folders');
  },

  addWatchedFolder(path: string): Promise<string[]> {
    return invoke<string[]>('add_watched_folder', { path });
  },

  removeWatchedFolder(path: string): Promise<string[]> {
    return invoke<string[]>('remove_watched_folder', { path });
  },

  inspectBatchFolder(path: string): Promise<BatchInspection> {
    return invoke<BatchInspection>('inspect_batch_folder', { path });
  },

  addToolsBatch(inputs: AddToolInput[]): Promise<Tool[]> {
    return invoke<Tool[]>('add_tools_batch', { inputs });
  },

  relocateTool(toolId: string, newPath: string): Promise<Tool> {
    return invoke<Tool>('relocate_tool', { toolId, newPath });
  },

  openPathFolder(path: string): Promise<void> {
    return invoke<void>('open_path_folder', { path });
  },

  // Arquivos nativos e backup/portabilidade
  pickSaveFile(defaultName?: string): Promise<string | null> {
    return invoke<string | null>('pick_save_file', { defaultName });
  },

  pickOpenFile(): Promise<string | null> {
    return invoke<string | null>('pick_open_file');
  },

  exportBackup(path: string): Promise<BackupSummary> {
    return invoke<BackupSummary>('export_backup', { path });
  },

  inspectBackup(path: string): Promise<BackupSummary> {
    return invoke<BackupSummary>('inspect_backup', { path });
  },

  importBackup(path: string, mode: BackupImportMode): Promise<BackupImportResult> {
    return invoke<BackupImportResult>('import_backup', { path, mode });
  },
};

// ---------------------------------------------------------------------------
// Atualização do aplicativo
// ---------------------------------------------------------------------------

export interface UpdateInfo {
  version: string;
  currentVersion: string;
  date?: string | null;
  body?: string | null;
}

export type UpdatePhase = 'downloading' | 'installing' | 'restarting';

export interface UpdateProgress {
  phase: UpdatePhase;
  downloaded: number;
  total?: number | null;
}

// ---------------------------------------------------------------------------
// Eventos (listen)
// ---------------------------------------------------------------------------

export interface CoreEventHandlers {
  onWorkspaceChanged?: (snapshot: ToolSnapshot) => void;
  onRunLog?: (entry: LogEntry) => void;
  onRunStatus?: (run: RunRecord) => void;
  onOrganizationChanged?: (organization: OrganizationView) => void;
  onUpdateProgress?: (progress: UpdateProgress) => void;
  onDragDrop?: (paths: string[]) => void;
}

export const events = {
  onWorkspaceChanged(handler: (snapshot: ToolSnapshot) => void): Promise<UnlistenFn> {
    return listen<ToolSnapshot>('workspace://changed', (event) => handler(event.payload));
  },

  onOrganizationChanged(handler: (organization: OrganizationView) => void): Promise<UnlistenFn> {
    return listen<OrganizationView>('organization://changed', (event) => handler(event.payload));
  },

  onRunLog(handler: (entry: LogEntry) => void): Promise<UnlistenFn> {
    return listen<LogEntry>('run://log', (event) => handler(event.payload));
  },

  onRunStatus(handler: (run: RunRecord) => void): Promise<UnlistenFn> {
    return listen<RunRecord>('run://status', (event) => handler(event.payload));
  },

  onUpdateProgress(handler: (progress: UpdateProgress) => void): Promise<UnlistenFn> {
    return listen<UpdateProgress>('updater://progress', (event) => handler(event.payload));
  },

  onDragDrop(handler: (paths: string[]) => void): Promise<UnlistenFn> {
    return listen<{ paths?: string[] }>('tauri://drag-drop', (event) => {
      const paths = Array.isArray(event.payload?.paths) ? event.payload.paths : [];
      if (paths.length > 0) handler(paths);
    });
  },

  /** Registra os listeners de uma vez e devolve uma função para removê-los. */
  async subscribe(handlers: CoreEventHandlers): Promise<() => void> {
    const unlisteners: UnlistenFn[] = [];
    try {
      if (handlers.onWorkspaceChanged) {
        unlisteners.push(await events.onWorkspaceChanged(handlers.onWorkspaceChanged));
      }
      if (handlers.onRunLog) {
        unlisteners.push(await events.onRunLog(handlers.onRunLog));
      }
      if (handlers.onRunStatus) {
        unlisteners.push(await events.onRunStatus(handlers.onRunStatus));
      }
      if (handlers.onOrganizationChanged) {
        unlisteners.push(await events.onOrganizationChanged(handlers.onOrganizationChanged));
      }
      if (handlers.onUpdateProgress) {
        unlisteners.push(await events.onUpdateProgress(handlers.onUpdateProgress));
      }
      if (handlers.onDragDrop) {
        unlisteners.push(await events.onDragDrop(handlers.onDragDrop));
      }
    } catch (error) {
      for (const unlisten of unlisteners) unlisten();
      throw error;
    }
    return () => {
      for (const unlisten of unlisteners) unlisten();
    };
  },
};
