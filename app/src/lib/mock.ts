import type {
  ActivationStatus,
  AgentId,
  ArgsInput,
  Collection,
  CollectionInput,
  CoreEventHandlers,
  IntegrationKind,
  LogEntry,
  Manifest,
  OrganizationView,
  PendingItem,
  RecentTool,
  RunRecord,
  ScaffoldResult,
  ScaffoldSpec,
  SearchHit,
  Tool,
  ToolDoc,
  ToolOrgPatch,
  ToolOrganizationView,
  ToolPageInput,
  ToolSnapshot,
  ToolStatus,
} from './api';
import { api as realApi } from './api';

const manifest = (
  partial: Pick<Manifest, 'id' | 'name' | 'description' | 'category' | 'users' | 'commands' | 'interfaces'> &
    Partial<Manifest>,
): Manifest => ({
  schemaVersion: 1,
  version: '0.1.0',
  requirements: [],
  permissions: [],
  ...partial,
});

const examples: Tool[] = [
  {
    id: 'exemplo-cli',
    name: 'Exemplo CLI',
    description: 'Saudação por linha de comando com argumentos e opções.',
    version: '0.1.0',
    category: 'exemplos',
    users: ['human', 'agent'],
    requirements: ['Python 3.11+'],
    commands: { windows: { run: ['python', 'main.py'], cwd: '.' }, linux: { run: ['python3', 'main.py'], cwd: '.' } },
    permissions: [],
    interfaces: {
      cli: {
        args: [
          { name: 'nome', flag: '--nome', kind: 'string', required: false, default: 'mundo', description: 'Nome a cumprimentar.' },
          { name: 'maiusculas', flag: '--maiusculas', kind: 'boolean', required: false, default: false, description: 'Exibe a saudação em maiúsculas.' },
          { name: 'vezes', flag: '--vezes', kind: 'string', required: false, description: 'Quantas vezes repetir.' },
        ],
      },
    },
    manifest: manifest({
      id: 'exemplo-cli',
      name: 'Exemplo CLI',
      description: 'Saudação por linha de comando com argumentos e opções.',
      category: 'exemplos',
      users: ['human', 'agent'],
      commands: { windows: { run: ['python', 'main.py'], cwd: '.' }, linux: { run: ['python3', 'main.py'], cwd: '.' } },
      interfaces: {
        cli: {
          args: [
            { name: 'nome', flag: '--nome', kind: 'string', required: false, default: 'mundo', description: 'Nome a cumprimentar.' },
            { name: 'maiusculas', flag: '--maiusculas', kind: 'boolean', required: false, default: false, description: 'Exibe a saudação em maiúsculas.' },
            { name: 'vezes', flag: '--vezes', kind: 'string', required: false, description: 'Quantas vezes repetir.' },
          ],
        },
      },
    }),
    dir: 'tools/exemplo-cli',
    fingerprint: 'f2c46a84d7a7c97f',
    warnings: [],
  },
  {
    id: 'exemplo-app',
    name: 'Exemplo App',
    description: 'Checklist interativo exibido dentro do JysNexus.',
    version: '0.1.0',
    category: 'exemplos',
    users: ['human'],
    requirements: [],
    commands: {},
    permissions: [],
    interfaces: { app: { entry: 'ui/index.html', title: 'Checklist de exemplo' } },
    manifest: manifest({
      id: 'exemplo-app',
      name: 'Exemplo App',
      description: 'Checklist interativo exibido dentro do JysNexus.',
      category: 'exemplos',
      users: ['human'],
      commands: {},
      interfaces: { app: { entry: 'ui/index.html', title: 'Checklist de exemplo' } },
    }),
    dir: 'tools/exemplo-app',
    fingerprint: 'f8f9c6b7de4a22',
    warnings: [],
  },
  {
    id: 'exemplo-mcp',
    name: 'Exemplo MCP',
    description: 'Servidor MCP stdio mínimo em Python puro.',
    version: '0.1.0',
    category: 'exemplos',
    users: ['agent'],
    requirements: ['Python 3.11+'],
    commands: { windows: { mcp: ['python', 'server.py'], cwd: '.' }, linux: { mcp: ['python3', 'server.py'], cwd: '.' } },
    permissions: [],
    interfaces: { mcp: { transport: 'stdio' } },
    manifest: manifest({
      id: 'exemplo-mcp',
      name: 'Exemplo MCP',
      description: 'Servidor MCP stdio mínimo em Python puro.',
      category: 'exemplos',
      users: ['agent'],
      requirements: ['Python 3.11+'],
      commands: { windows: { mcp: ['python', 'server.py'], cwd: '.' }, linux: { mcp: ['python3', 'server.py'], cwd: '.' } },
      interfaces: { mcp: { transport: 'stdio' } },
    }),
    dir: 'tools/exemplo-mcp',
    fingerprint: 'b660f8bc0b4b8c1d',
    warnings: [],
  },
  {
    id: 'exemplo-skill',
    name: 'Exemplo Skill',
    description: 'Orientações para inspecionar e resumir uma pasta de projeto.',
    version: '0.1.0',
    category: 'exemplos',
    users: ['agent'],
    requirements: [],
    commands: {},
    permissions: ['filesystem:read'],
    interfaces: { skill: { entry: 'SKILL.md' } },
    manifest: manifest({
      id: 'exemplo-skill',
      name: 'Exemplo Skill',
      description: 'Orientações para inspecionar e resumir uma pasta de projeto.',
      category: 'exemplos',
      users: ['agent'],
      permissions: ['filesystem:read'],
      commands: {},
      interfaces: { skill: { entry: 'SKILL.md' } },
    }),
    dir: 'tools/exemplo-skill',
    fingerprint: '6a5dbb084324be34',
    warnings: [],
  },
];

let tools = [...examples];
let runSeq = 0;
let logSeq = 0;
const handlers = new Set<CoreEventHandlers>();
const logs = new Map<string, LogEntry[]>();
const runs = new Map<string, RunRecord>();
const activations = new Map<string, ActivationStatus>();
const preferences: Record<string, string> = {};
let mockRunTimer: ReturnType<typeof setTimeout> | undefined;

type MockOrgEntry = {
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
};
let collections: Collection[] = [];
const orgEntries = new Map<string, MockOrgEntry>();
let recentTools: RecentTool[] = [];

const emptyOrgEntry = (): MockOrgEntry => ({
  status: 'development',
  favorite: false,
  collections: [],
  tags: [],
  purpose: '',
  howTo: '',
  examples: '',
  notes: '',
  pending: [],
  uses: [],
});

const orgEntry = (toolId: string): MockOrgEntry => {
  let entry = orgEntries.get(toolId);
  if (!entry) {
    entry = emptyOrgEntry();
    orgEntries.set(toolId, entry);
  }
  return entry;
};

function organizationView(): OrganizationView {
  const validIds = new Set(tools.map((tool) => tool.id));
  const usedBy = new Map<string, string[]>();
  for (const [source, entry] of orgEntries) {
    for (const target of entry.uses) {
      const list = usedBy.get(target) ?? [];
      if (!list.includes(source)) list.push(source);
      usedBy.set(target, list);
    }
  }
  const toView = (toolId: string): ToolOrganizationView => {
    const entry = orgEntries.get(toolId) ?? emptyOrgEntry();
    return {
      toolId,
      status: entry.status,
      favorite: entry.favorite,
      collections: [...entry.collections],
      tags: [...entry.tags],
      purpose: entry.purpose,
      howTo: entry.howTo,
      examples: entry.examples,
      notes: entry.notes,
      pending: entry.pending.map((item) => ({ ...item })),
      uses: [...entry.uses],
      usedBy: [...(usedBy.get(toolId) ?? [])].sort(),
    };
  };
  const viewTools: Record<string, ToolOrganizationView> = {};
  for (const tool of tools) viewTools[tool.id] = toView(tool.id);
  const orphans = [...orgEntries.keys()].filter((id) => !validIds.has(id)).sort().map(toView);
  return {
    collections: collections.map((collection) => ({ ...collection })),
    tools: viewTools,
    orphans,
    error: null,
  };
}

function emitOrganization(): void {
  const current = organizationView();
  handlers.forEach((handler) => handler.onOrganizationChanged?.(current));
}

const mockNormalize = (value: string) =>
  value.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLocaleLowerCase();

function mockSnippet(text: string, needle: string): string | undefined {
  const normalized = mockNormalize(text);
  const index = normalized.indexOf(needle);
  if (index < 0) return undefined;
  const start = Math.max(0, index - 40);
  const end = Math.min(text.length, index + needle.length + 60);
  return `${start > 0 ? '…' : ''}${text.slice(start, end).replace(/\s+/g, ' ')}${end < text.length ? '…' : ''}`;
}

const snapshot = (): ToolSnapshot => ({
  tools: [...tools],
  issues: [
    {
      severity: 'warning',
      code: 'missing_docs',
      message: 'A ferramenta não possui README.md nem SKILL.md.',
      toolId: 'exemplo-app',
      path: 'tools/exemplo-app',
    },
  ],
  scannedAt: new Date().toISOString(),
  toolsDir: 'tools',
});

function emitWorkspace(): void {
  const current = snapshot();
  handlers.forEach((handler) => handler.onWorkspaceChanged?.(current));
}

function makeLog(runId: string, stream: LogEntry['stream'], text: string): LogEntry {
  return { runId, seq: ++logSeq, stream, text, ts: new Date().toISOString() };
}

function emitStatus(run: RunRecord): void {
  handlers.forEach((handler) => handler.onRunStatus?.(run));
}

const mockApi = {
  ...realApi,
  async ping() {
    return 'mock';
  },
  async listTools() {
    return snapshot();
  },
  async rescanTools() {
    return snapshot();
  },
  async readToolDoc(toolId: string): Promise<ToolDoc> {
    const tool = tools.find((item) => item.id === toolId);
    if (!tool) throw new Error('Ferramenta não encontrada.');
    const content =
      toolId === 'exemplo-skill'
        ? '# Exemplo Skill\n\nLeia os arquivos relevantes e apresente um resumo conciso.'
        : `# ${tool.name}\n\n${tool.description}\n\nEsta documentação é fornecida pelo ambiente de demonstração.`;
    return { toolId, source: tool.interfaces.skill ? 'skill' : 'readme', content };
  },
  async startRun(request: { toolId: string; args: ArgsInput }) {
    const tool = tools.find((item) => item.id === request.toolId);
    if (!tool) throw new Error('Ferramenta não encontrada.');
    return {
      status: 'approvalRequired' as const,
      approval: {
        toolId: tool.id,
        toolName: tool.name,
        toolVersion: tool.version,
        fingerprint: tool.fingerprint,
        command: { program: 'python', args: ['main.py'], cwd: tool.dir },
        permissions: tool.permissions,
        interfaces: Object.keys(tool.interfaces) as Array<'app' | 'cli' | 'mcp' | 'skill'>,
      },
    };
  },
  async confirmAndStartRun(request: { toolId: string; args: ArgsInput }) {
    const tool = tools.find((item) => item.id === request.toolId);
    if (!tool) throw new Error('Ferramenta não encontrada.');
    const run: RunRecord = {
      id: `mock-run-${++runSeq}`,
      toolId: tool.id,
      toolVersion: tool.version,
      command: { program: 'python', args: ['main.py'], cwd: tool.dir },
      status: 'running',
      exitCode: null,
      startedAt: new Date().toISOString(),
      endedAt: null,
    };
    runs.set(run.id, run);
    logs.set(run.id, []);
    emitStatus(run);
    const entry = makeLog(run.id, 'system', `Execução iniciada para ${tool.name}.`);
    logs.get(run.id)?.push(entry);
    handlers.forEach((handler) => handler.onRunLog?.(entry));
    mockRunTimer = setTimeout(() => {
      const next = makeLog(run.id, 'stdout', `Olá, ${String(request.args.nome ?? 'mundo')}!`);
      logs.get(run.id)?.push(next);
      handlers.forEach((handler) => handler.onRunLog?.(next));
      const ended: RunRecord = { ...run, status: 'exited', exitCode: 0, endedAt: new Date().toISOString() };
      runs.set(run.id, ended);
      emitStatus(ended);
    }, 120);
    return run;
  },
  async stopRun(runId: string) {
    if (mockRunTimer) clearTimeout(mockRunTimer);
    const previous = runs.get(runId);
    if (!previous) throw new Error('Execução não encontrada.');
    const stopped: RunRecord = { ...previous, status: 'stopped', endedAt: new Date().toISOString() };
    runs.set(runId, stopped);
    emitStatus(stopped);
    return stopped;
  },
  async getRunLogs(runId: string) {
    return [...(logs.get(runId) ?? [])];
  },
  async getLatestRun(toolId: string) {
    return [...runs.values()].reverse().find((run) => run.toolId === toolId) ?? null;
  },
  async listActivations(toolId: string) {
    return (['opencode', 'copilot'] as AgentId[]).flatMap((agent) =>
      (['mcp', 'skill'] as IntegrationKind[]).map(
        (kind) =>
          activations.get(`${toolId}:${agent}:${kind}`) ?? {
            agent,
            kind,
            state: 'inactive' as const,
            interfaceAvailable: Boolean(tools.find((item) => item.id === toolId)?.interfaces[kind]),
            targetPath:
              kind === 'mcp'
                ? agent === 'opencode'
                  ? '.opencode/opencode.json'
                  : '.mcp.json'
                : agent === 'opencode'
                  ? `.opencode/skills/${toolId}`
                  : `.github/skills/${toolId}`,
            entryKey: kind === 'mcp' ? `jysnexus-${toolId}` : toolId,
          },
      ),
    );
  },
  async setActivation(toolId: string, agent: AgentId, kind: IntegrationKind, enabled: boolean) {
    const current = (await mockApi.listActivations(toolId)).find((item) => item.agent === agent && item.kind === kind);
    if (!current?.interfaceAvailable) throw new Error('Esta interface não está disponível para ativação.');
    const next: ActivationStatus = {
      ...current,
      state: enabled ? 'active' : 'inactive',
      message: enabled ? 'Integração ativada no ambiente de demonstração.' : 'Integração desativada.',
    };
    activations.set(`${toolId}:${agent}:${kind}`, next);
    return next;
  },
  async scaffoldTool(spec: ScaffoldSpec): Promise<ScaffoldResult> {
    if (tools.some((tool) => tool.id === spec.id)) throw { code: 'already_exists', message: 'Já existe uma ferramenta com esse id.' };
    const interfaces: Tool['interfaces'] =
      spec.template === 'cli-python'
        ? { cli: { args: [] } }
        : spec.template === 'mcp-python'
          ? { mcp: { transport: 'stdio' } }
          : spec.template === 'skill'
            ? { skill: { entry: 'SKILL.md' } }
            : { app: { entry: 'ui/index.html', title: spec.name } };
    const toolManifest = manifest({
      id: spec.id,
      name: spec.name,
      description: spec.description,
      category: spec.category,
      users: spec.users,
      commands:
        spec.template === 'cli-python'
          ? { windows: { run: ['python', 'main.py'] }, linux: { run: ['python3', 'main.py'] } }
          : spec.template === 'mcp-python'
            ? { windows: { mcp: ['python', 'server.py'] }, linux: { mcp: ['python3', 'server.py'] } }
            : {},
      interfaces,
    });
    const tool: Tool = {
      id: spec.id,
      name: spec.name,
      description: spec.description,
      version: '0.1.0',
      category: spec.category,
      users: spec.users,
      requirements: [],
      commands: toolManifest.commands,
      permissions: [],
      interfaces,
      manifest: toolManifest,
      dir: `tools/${spec.id}`,
      fingerprint: 'mock-scaffold',
      warnings: [],
    };
    tools = [...tools, tool];
    emitWorkspace();
    return { toolId: tool.id, dir: tool.dir, files: ['jys.json', 'README.md'] };
  },
  async getPreferences() {
    return { ...preferences };
  },
  async setPreference(key: string, value: string) {
    preferences[key] = value;
  },
  async getAppUrl(toolId: string) {
    if (!tools.some((tool) => tool.id === toolId)) throw new Error('URL da interface indisponível.');
    return `jys-app://localhost/${toolId}/ui/index.html`;
  },
  async getOrganization() {
    return organizationView();
  },
  async updateToolMeta(toolId: string, patch: ToolOrgPatch) {
    if (!tools.some((tool) => tool.id === toolId)) throw new Error('Ferramenta não encontrada.');
    const entry = orgEntry(toolId);
    if (patch.status !== undefined && patch.status !== null) entry.status = patch.status;
    if (patch.favorite !== undefined && patch.favorite !== null) entry.favorite = patch.favorite;
    if (patch.collections !== undefined && patch.collections !== null) {
      for (const id of patch.collections) {
        if (!collections.some((collection) => collection.id === id)) throw new Error(`Coleção inexistente: ${id}`);
      }
      entry.collections = [...new Set(patch.collections)];
    }
    if (patch.tags !== undefined && patch.tags !== null) {
      const seen = new Set<string>();
      const tags: string[] = [];
      for (const raw of patch.tags) {
        const tag = raw.trim();
        if (!tag) continue;
        const key = tag.toLocaleLowerCase();
        if (!seen.has(key)) {
          seen.add(key);
          tags.push(tag);
        }
      }
      entry.tags = tags;
    }
    const view = organizationView();
    emitOrganization();
    return view;
  },
  async updateToolPage(toolId: string, page: ToolPageInput) {
    if (!tools.some((tool) => tool.id === toolId)) throw new Error('Ferramenta não encontrada.');
    const entry = orgEntry(toolId);
    entry.purpose = page.purpose;
    entry.howTo = page.howTo;
    entry.examples = page.examples;
    entry.notes = page.notes;
    entry.pending = page.pending
      .filter((item) => item.text.trim())
      .map((item, index) => ({
        id: item.id || `mock-pending-${Date.now()}-${index}`,
        text: item.text.trim(),
        done: Boolean(item.done),
      }));
    const view = organizationView();
    emitOrganization();
    return view;
  },
  async setToolRelations(toolId: string, uses: string[]) {
    if (!tools.some((tool) => tool.id === toolId)) throw new Error('Ferramenta não encontrada.');
    if (uses.includes(toolId)) throw new Error('Uma ferramenta não pode usar a si mesma.');
    for (const target of uses) {
      if (!/^[a-z][a-z0-9]*(-[a-z0-9]+)*$/.test(target)) throw new Error(`Id inválido: ${target}`);
    }
    orgEntry(toolId).uses = [...new Set(uses)];
    const view = organizationView();
    emitOrganization();
    return view;
  },
  async createCollection(input: CollectionInput) {
    const id = (input.id ?? '').trim();
    if (!/^[a-z][a-z0-9]*(-[a-z0-9]+)*$/.test(id)) throw new Error('Id de coleção inválido.');
    if (collections.some((collection) => collection.id === id)) throw new Error('Já existe uma coleção com esse id.');
    if (!input.name.trim()) throw new Error('Nome da coleção é obrigatório.');
    collections = [
      ...collections,
      {
        id,
        name: input.name.trim(),
        description: (input.description ?? '').trim(),
        color: input.color?.trim() || null,
      },
    ];
    const view = organizationView();
    emitOrganization();
    return view;
  },
  async updateCollection(collectionId: string, input: CollectionInput) {
    const current = collections.find((collection) => collection.id === collectionId);
    if (!current) throw new Error('Coleção não encontrada.');
    if (!input.name.trim()) throw new Error('Nome da coleção é obrigatório.');
    collections = collections.map((collection) =>
      collection.id === collectionId
        ? {
            ...collection,
            name: input.name.trim(),
            description: (input.description ?? '').trim(),
            color: input.color?.trim() || null,
          }
        : collection,
    );
    const view = organizationView();
    emitOrganization();
    return view;
  },
  async deleteCollection(collectionId: string) {
    if (!collections.some((collection) => collection.id === collectionId)) throw new Error('Coleção não encontrada.');
    collections = collections.filter((collection) => collection.id !== collectionId);
    for (const entry of orgEntries.values()) {
      entry.collections = entry.collections.filter((id) => id !== collectionId);
    }
    const view = organizationView();
    emitOrganization();
    return view;
  },
  async relinkOrphan(oldId: string, newId: string) {
    const entry = orgEntries.get(oldId);
    if (!entry) throw new Error('Órfão não encontrado.');
    if (!tools.some((tool) => tool.id === newId)) throw new Error('Ferramenta de destino não encontrada.');
    if (orgEntries.has(newId)) {
      throw { code: 'organization_conflict', message: `A ferramenta ${newId} já possui dados de organização; nenhum dado foi alterado` };
    }
    orgEntries.set(newId, entry);
    orgEntries.delete(oldId);
    for (const item of orgEntries.values()) {
      item.uses = [...new Set(item.uses.map((target) => (target === oldId ? newId : target)).filter((target) => target !== newId || item !== entry))];
    }
    const view = organizationView();
    emitOrganization();
    return view;
  },
  async deleteOrphan(orphanId: string) {
    if (tools.some((tool) => tool.id === orphanId)) throw new Error('Não é um órfão.');
    if (!orgEntries.delete(orphanId)) throw new Error('Órfão não encontrado.');
    const view = organizationView();
    emitOrganization();
    return view;
  },
  async getRecentTools(): Promise<RecentTool[]> {
    const view = organizationView();
    return recentTools.filter((item) => view.tools[item.toolId] && view.tools[item.toolId].status !== 'archived');
  },
  async markToolOpened(toolId: string) {
    if (!tools.some((tool) => tool.id === toolId)) throw new Error('Ferramenta não encontrada.');
    recentTools = [
      { toolId, openedAt: new Date().toISOString() },
      ...recentTools.filter((item) => item.toolId !== toolId),
    ].slice(0, 12);
  },
  async searchCatalog(query: string, includeArchived = false): Promise<SearchHit[]> {
    const needle = mockNormalize(query.trim());
    if (!needle) return [];
    const view = organizationView();
    const hits: SearchHit[] = [];
    for (const tool of tools) {
      const entry = view.tools[tool.id];
      if (!includeArchived && entry?.status === 'archived') continue;
      let best: SearchHit | null = null;
      const consider = (score: number, hit: Omit<SearchHit, 'toolId' | 'score'>) => {
        if (!best || score > best.score) best = { toolId: tool.id, score, ...hit };
      };
      const meta = mockNormalize([tool.id, tool.name, tool.description, tool.category, ...Object.keys(tool.interfaces)].join(' '));
      if (meta.includes(needle)) {
        const strong = mockNormalize(tool.name).includes(needle) || tool.id.includes(needle);
        consider(strong ? 60 : 15, { origin: 'metadata', field: 'metadados', snippet: tool.description });
      }
      for (const tag of entry?.tags ?? []) {
        if (mockNormalize(tag).includes(needle)) consider(mockNormalize(tag) === needle ? 90 : 55, { origin: 'tag', field: `tag: ${tag}`, snippet: null });
      }
      const pageFields: Array<[string, string]> = [
        ['Para que serve', entry?.purpose ?? ''],
        ['Como usar', entry?.howTo ?? ''],
        ['Exemplos', entry?.examples ?? ''],
        ['Anotações', entry?.notes ?? ''],
      ];
      for (const [field, value] of pageFields) {
        if (value && mockNormalize(value).includes(needle)) consider(25, { origin: 'page', field, snippet: mockSnippet(value, needle) ?? null });
      }
      if ((entry?.pending ?? []).some((item) => mockNormalize(item.text).includes(needle))) {
        const item = entry!.pending.find((pending) => mockNormalize(pending.text).includes(needle))!;
        consider(28, { origin: 'page', field: 'Pendências', snippet: item.text });
      }
      const doc = await mockApi.readToolDoc(tool.id);
      if (mockNormalize(doc.content).includes(needle)) {
        consider(10, { origin: 'docs', field: 'Documentação', snippet: mockSnippet(doc.content, needle) ?? null });
      }
      if (best) hits.push(best);
    }
    return hits.sort((a, b) => b.score - a.score || a.toolId.localeCompare(b.toolId));
  },
  async openToolFolder(toolId: string) {
    if (!tools.some((tool) => tool.id === toolId)) throw new Error('Ferramenta não encontrada.');
  },
  async openToolEditor(toolId: string) {
    if (!preferences['shortcut.editor.argv']) throw new Error('Atalho não configurado (shortcut.editor.argv); defina a lista de argumentos em Preferências.');
    if (!tools.some((tool) => tool.id === toolId)) throw new Error('Ferramenta não encontrada.');
  },
  async openToolTerminal(toolId: string) {
    if (!preferences['shortcut.terminal.argv']) throw new Error('Atalho não configurado (shortcut.terminal.argv); defina a lista de argumentos em Preferências.');
    if (!tools.some((tool) => tool.id === toolId)) throw new Error('Ferramenta não encontrada.');
  },
};

const mockEvents = {
  onWorkspaceChanged(handler: (snapshot: ToolSnapshot) => void) {
    const wrapped: CoreEventHandlers = { onWorkspaceChanged: handler };
    handlers.add(wrapped);
    return Promise.resolve(() => handlers.delete(wrapped));
  },
  onRunLog(handler: (entry: LogEntry) => void) {
    const wrapped: CoreEventHandlers = { onRunLog: handler };
    handlers.add(wrapped);
    return Promise.resolve(() => handlers.delete(wrapped));
  },
  onRunStatus(handler: (run: RunRecord) => void) {
    const wrapped: CoreEventHandlers = { onRunStatus: handler };
    handlers.add(wrapped);
    return Promise.resolve(() => handlers.delete(wrapped));
  },
  onOrganizationChanged(handler: (organization: OrganizationView) => void) {
    const wrapped: CoreEventHandlers = { onOrganizationChanged: handler };
    handlers.add(wrapped);
    return Promise.resolve(() => handlers.delete(wrapped));
  },
  async subscribe(events: CoreEventHandlers) {
    handlers.add(events);
    return () => handlers.delete(events);
  },
};

export { mockApi, mockEvents };

export function resetMock(): void {
  if (mockRunTimer) clearTimeout(mockRunTimer);
  tools = [...examples];
  runSeq = 0;
  logSeq = 0;
  handlers.clear();
  logs.clear();
  runs.clear();
  activations.clear();
  collections = [];
  orgEntries.clear();
  recentTools = [];
  for (const key of Object.keys(preferences)) delete preferences[key];
}
