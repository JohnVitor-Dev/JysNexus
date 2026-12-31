import type {
  ActivationStatus,
  AgentId,
  ArgsInput,
  CoreEventHandlers,
  IntegrationKind,
  LogEntry,
  Manifest,
  RunRecord,
  ScaffoldResult,
  ScaffoldSpec,
  Tool,
  ToolDoc,
  ToolSnapshot,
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
  for (const key of Object.keys(preferences)) delete preferences[key];
}
