/**
 * Contrato tipado entre a UI e a casca Tauri.
 *
 * A UI nunca chama `invoke`/`listen` diretamente: tudo passa por aqui. Os tipos espelham
 * `crates/core/src/model.rs` (serde camelCase). T4 pode mockar este módulo nos testes;
 * T5 implementa os comandos e eventos correspondentes em `src-tauri`.
 */
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

// ---------------------------------------------------------------------------
// Tipos do domínio (espelham o core)
// ---------------------------------------------------------------------------

export type UserType = 'human' | 'agent';
export type InterfaceKind = 'app' | 'cli' | 'mcp' | 'skill';
export type AgentId = 'opencode' | 'copilot';
export type IntegrationKind = 'mcp' | 'skill';
export type Permission =
  | 'filesystem:read'
  | 'filesystem:write'
  | 'network'
  | 'process:spawn'
  | 'environment:read'
  | 'clipboard';

export type ArgKind = 'string' | 'boolean';
export type ArgValue = string | boolean;
export type ArgsInput = Record<string, ArgValue>;

export interface ArgSpec {
  name: string;
  flag?: string | null;
  kind: ArgKind;
  required: boolean;
  default?: ArgValue | null;
  description?: string | null;
}

export interface AppInterface {
  entry: string;
  title?: string | null;
}

export interface CliInterface {
  args: ArgSpec[];
}

export interface McpInterface {
  transport: 'stdio';
}

export interface SkillInterface {
  entry: string;
}

export interface Interfaces {
  app?: AppInterface | null;
  cli?: CliInterface | null;
  mcp?: McpInterface | null;
  skill?: SkillInterface | null;
}

export interface OsCommands {
  run?: string[] | null;
  mcp?: string[] | null;
  cwd?: string | null;
}

export interface Commands {
  windows?: OsCommands | null;
  linux?: OsCommands | null;
}

export interface Manifest {
  schemaVersion: number;
  id: string;
  name: string;
  description: string;
  version: string;
  category: string;
  users: UserType[];
  requirements: string[];
  commands: Commands;
  permissions: Permission[];
  interfaces: Interfaces;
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
  description: string;
  version: string;
  category: string;
  users: UserType[];
  requirements: string[];
  commands: Commands;
  permissions: Permission[];
  interfaces: Interfaces;
  manifest: Manifest;
  dir: string;
  fingerprint: string;
  warnings: ToolIssue[];
}

export interface ToolSnapshot {
  tools: Tool[];
  issues: ToolIssue[];
  scannedAt: string;
  toolsDir: string;
}

export type DocSource = 'readme' | 'skill' | 'generated';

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

export interface RunRequest {
  toolId: string;
  args: ArgsInput;
}

export interface ApprovalRequest {
  toolId: string;
  toolName: string;
  toolVersion: string;
  fingerprint: string;
  command: ResolvedCommand;
  permissions: Permission[];
  interfaces: InterfaceKind[];
}

export type StartRunOutcome =
  | { status: 'started'; run: RunRecord }
  | { status: 'approvalRequired'; approval: ApprovalRequest };

export type RunStatus = 'running' | 'exited' | 'failed' | 'stopped' | 'interrupted';

export interface RunRecord {
  id: string;
  toolId: string;
  toolVersion: string;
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
  interfaceAvailable: boolean;
  message?: string | null;
  targetPath?: string | null;
  entryKey?: string | null;
  command?: ResolvedCommand | null;
}

export type ScaffoldTemplate = 'cli-python' | 'mcp-python' | 'skill' | 'app-html';

export interface ScaffoldSpec {
  template: ScaffoldTemplate;
  id: string;
  name: string;
  description: string;
  category: string;
  users: UserType[];
}

export interface ScaffoldResult {
  toolId: string;
  dir: string;
  files: string[];
}

export type PreferenceMap = Record<string, string>;

// ---------------------------------------------------------------------------
// Organização do catálogo (Fase 4)
// ---------------------------------------------------------------------------

export type ToolStatus = 'idea' | 'development' | 'ready' | 'archived';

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

  listTools(): Promise<ToolSnapshot> {
    return invoke<ToolSnapshot>('list_tools');
  },

  rescanTools(): Promise<ToolSnapshot> {
    return invoke<ToolSnapshot>('rescan_tools');
  },

  readToolDoc(toolId: string): Promise<ToolDoc> {
    return invoke<ToolDoc>('read_tool_doc', { toolId });
  },

  startRun(request: RunRequest): Promise<StartRunOutcome> {
    return invoke<StartRunOutcome>('start_run', { request });
  },

  confirmAndStartRun(request: RunRequest): Promise<RunRecord> {
    return invoke<RunRecord>('confirm_and_start_run', { request });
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

  listActivations(toolId: string): Promise<ActivationStatus[]> {
    return invoke<ActivationStatus[]>('list_activations', { toolId });
  },

  setActivation(
    toolId: string,
    agent: AgentId,
    kind: IntegrationKind,
    enabled: boolean,
  ): Promise<ActivationStatus> {
    return invoke<ActivationStatus>('set_activation', { toolId, agent, kind, enabled });
  },

  scaffoldTool(spec: ScaffoldSpec): Promise<ScaffoldResult> {
    return invoke<ScaffoldResult>('scaffold_tool', { spec });
  },

  getPreferences(): Promise<PreferenceMap> {
    return invoke<PreferenceMap>('get_preferences');
  },

  setPreference(key: string, value: string): Promise<void> {
    return invoke<void>('set_preference', { key, value });
  },

  getAppUrl(toolId: string): Promise<string> {
    return invoke<string>('get_app_url', { toolId });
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
};

// ---------------------------------------------------------------------------
// Eventos (listen)
// ---------------------------------------------------------------------------

export interface CoreEventHandlers {
  onWorkspaceChanged?: (snapshot: ToolSnapshot) => void;
  onRunLog?: (entry: LogEntry) => void;
  onRunStatus?: (run: RunRecord) => void;
  onOrganizationChanged?: (organization: OrganizationView) => void;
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

  /** Registra os três listeners de uma vez e devolve uma função para removê-los. */
  async subscribe(handlers: CoreEventHandlers): Promise<() => void> {
    const unlisteners: UnlistenFn[] = [];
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
    return () => {
      for (const unlisten of unlisteners) unlisten();
    };
  },
};
