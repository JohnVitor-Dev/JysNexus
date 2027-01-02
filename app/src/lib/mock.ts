import type {
  ActionKind,
  ActivationStatus,
  AddToolInput,
  AgentId,
  BackupImportMode,
  BackupImportResult,
  BackupSummary,
  BatchInspection,
  Collection,
  CollectionInput,
  CoreEventHandlers,
  FolderInspection,
  InstallOfficialToolInput,
  IntegrationKind,
  IntegrationWorkspaceView,
  LogEntry,
  OfficialCatalogItem,
  OfficialCatalogView,
  OfficialCategory,
  OrganizationView,
  PendingItem,
  RecentTool,
  RemoveOrphanIntegrationInput,
  RunActionRequest,
  RunRecord,
  SearchHit,
  Tool,
  ToolActivationSummary,
  ToolCard,
  ToolDoc,
  ToolOrgPatch,
  ToolOrganizationView,
  ToolPageInput,
  ToolSnapshot,
  ToolSource,
  ToolStatus,
  UpdateInfo,
  UpdateProgress,
} from './api';
import { api as realApi } from './api';

function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

function mergeLegacyCategory(tags?: string[] | null, category?: string | null): string[] {
  const result: string[] = [];
  const seen = new Set<string>();
  const push = (raw: string) => {
    const trimmed = raw.trim();
    if (!trimmed) return;
    const key = trimmed.toLocaleLowerCase();
    if (!seen.has(key)) {
      seen.add(key);
      result.push(trimmed);
    }
  };
  for (const tag of tags ?? []) push(tag);
  if (category) push(category);
  return result;
}

function buildTool(
  card: ToolCard,
  dir: string,
  source: ToolSource = 'workspace',
  pathExists = true,
): Tool {
  const mergedTags = mergeLegacyCategory(card.tags, card.category);
  const normalizedCard: ToolCard = clone({
    schemaVersion: 2,
    ...card,
    tags: mergedTags.length ? mergedTags : null,
  });
  return {
    id: card.id,
    name: card.name,
    type: card.type,
    description: card.description ?? '',
    version: card.version ?? '',
    status: card.status ?? 'development',
    category: card.category ?? '',
    tags: mergedTags,
    users: card.users ? [...card.users] : [],
    link: card.link ?? null,
    notes: card.notes ?? '',
    actions: card.actions ? clone(card.actions) : {},
    card: normalizedCard,
    dir,
    source,
    pathExists,
    warnings: [],
  };
}

const examples: Tool[] = [
  buildTool(
    {
      id: 'exemplo-cli',
      name: 'Exemplo CLI',
      type: 'cli',
      description: 'Saudação por linha de comando em Python.',
      version: '0.1.0',
      status: 'ready',
      tags: ['python', 'cli', 'exemplos'],
      users: ['human', 'agent'],
      notes: 'Requer Python 3.11+. Aceita `--nome`, `--maiusculas` e `--vezes`.',
      actions: {
        run: {
          label: 'Rodar saudação',
          command: ['python', 'main.py', '--nome', 'mundo'],
          cwd: '.',
        },
      },
    },
    'tools/exemplo-cli',
    'workspace',
  ),
  buildTool(
    {
      id: 'exemplo-app',
      name: 'Exemplo App',
      type: 'app',
      description: 'Checklist interativo em HTML aberto no navegador padrão.',
      version: '0.1.0',
      status: 'ready',
      tags: ['html', 'checklist', 'exemplos'],
      users: ['human'],
      actions: {
        open: {
          label: 'Abrir checklist',
          path: 'ui/index.html',
        },
      },
    },
    'tools/exemplo-app',
    'workspace',
  ),
  buildTool(
    {
      id: 'exemplo-mcp',
      name: 'Exemplo MCP',
      type: 'mcp',
      description: 'Servidor MCP stdio mínimo em Python puro.',
      version: '0.1.0',
      status: 'ready',
      tags: ['python', 'mcp', 'exemplos'],
      users: ['agent'],
      actions: {
        mcp: {
          serverName: 'exemplo-mcp',
          instructions: 'Servidor MCP stdio em Python padrão (eco e soma).',
          config: {
            command: 'python',
            args: ['server.py'],
          },
        },
      },
    },
    'tools/exemplo-mcp',
    'workspace',
  ),
  buildTool(
    {
      id: 'exemplo-skill',
      name: 'Exemplo Skill',
      type: 'skill',
      description: 'Orientações para inspecionar e resumir uma pasta de projeto.',
      version: '0.1.0',
      status: 'ready',
      tags: ['skill', 'documentacao', 'exemplos'],
      users: ['agent'],
      actions: {
        skill: {
          entry: 'SKILL.md',
          instructions: 'Instale como link ou copie para a pasta de skills do OpenCode ou Copilot.',
        },
      },
    },
    'tools/exemplo-skill',
    'workspace',
  ),
];

const MAX_WATCHED_FOLDERS = 16;
const ALL_AGENTS: AgentId[] = ['opencode', 'copilot', 'cursor', 'claude', 'agents'];

const officialCategories: OfficialCategory[] = [
  {
    id: 'skills',
    name: 'Skills para Agentes',
    description: 'Skills especializadas reutilizáveis para fluxos de engenharia, UX e curadoria.',
  },
  {
    id: 'cli',
    name: 'Ferramentas CLI',
    description: 'Utilitários independentes de linha de comando.',
  },
];

const officialCatalogTools: Array<Omit<OfficialCatalogItem, 'installed' | 'installedDir'>> = [
  {
    relativePath: 'skills/design-ux-global',
    category: 'skills',
    featured: true,
    card: {
      schemaVersion: 2,
      id: 'design-ux-global',
      name: 'Design UX Global',
      type: 'skill',
      description:
        'Audita, cria ou redesenha interfaces com foco em design visual, hierarquia, contraste e usabilidade.',
      status: 'ready',
      tags: ['ux', 'ui', 'design', 'auditoria', 'acessibilidade'],
      users: ['agent', 'human'],
      actions: {
        open: { label: 'Abrir SKILL.md', path: 'SKILL.md' },
        skill: {
          entry: 'SKILL.md',
          instructions:
            'Instale como link ou copie para a pasta de skills do agente para auditar, criar ou redesenhar interfaces com regras consolidadas em references/.',
        },
      },
    },
  },
  {
    relativePath: 'skills/diakosmo',
    category: 'skills',
    featured: true,
    card: {
      schemaVersion: 2,
      id: 'diakosmo',
      name: 'Diakosmo',
      type: 'skill',
      description:
        'Ajuda a escrever, revisar, refatorar e planejar código e estrutura de projetos com foco em reduzir complexidade.',
      status: 'ready',
      tags: ['arquitetura', 'refatoracao', 'revisao', 'design-codigo'],
      users: ['agent'],
      actions: {
        open: { label: 'Abrir SKILL.md', path: 'SKILL.md' },
        skill: {
          entry: 'SKILL.md',
          instructions:
            'Instale como link ou copie para a pasta de skills do agente para aplicar princípios de design de software de baixa complexidade.',
        },
      },
    },
  },
  {
    relativePath: 'skills/isidore-curator',
    category: 'skills',
    featured: false,
    card: {
      schemaVersion: 2,
      id: 'isidore-curator',
      name: 'Isidore Curator',
      type: 'skill',
      description:
        'Transforma PDFs ou capítulos extraídos em skills estruturadas, com validação automática das notas.',
      status: 'ready',
      tags: ['curadoria', 'pdf', 'skills', 'extracao'],
      users: ['agent'],
      actions: {
        open: { label: 'Abrir SKILL.md', path: 'SKILL.md' },
        install: {
          label: 'Instalar dependências',
          instructions:
            'Instale a dependência Python dos scripts embarcados:\n\n```bash\npython -m pip install -r scripts/requirements.txt\n```',
          command: ['python', '-m', 'pip', 'install', '-r', 'scripts/requirements.txt'],
          cwd: '.',
        },
        skill: {
          entry: 'SKILL.md',
          instructions:
            'Instale como link ou copie para a pasta de skills do agente. Requer Python 3 com pymupdf4llm para os scripts auxiliares.',
        },
      },
    },
  },
  {
    relativePath: 'cli/scriptorium',
    category: 'cli',
    featured: true,
    card: {
      schemaVersion: 2,
      id: 'scriptorium',
      name: 'Scriptorium',
      type: 'cli',
      description:
        'Converte PDFs localmente em Markdown, exporta imagens e separa capítulos usando PyMuPDF4LLM sem acesso à rede.',
      version: '0.1.0',
      status: 'ready',
      tags: ['pdf', 'markdown', 'cli', 'python', 'ocr'],
      users: ['human', 'agent'],
      notes:
        'Requer Python 3 e `pymupdf4llm`. Aceita arquivos PDF ou diretórios, `--recursivo`, `--sobrescrever`, `--sem-ocr` e `--separar <markdown>`.',
      actions: {
        open: { label: 'Abrir README', path: 'README.md' },
        run: {
          label: 'Executar Scriptorium',
          command: ['python', 'scriptorium.py', '--help'],
          cwd: '.',
        },
        install: {
          label: 'Instalar dependências',
          instructions:
            'Instale o PyMuPDF4LLM antes de converter PDFs:\n\n```bash\npython -m pip install -r requirements.txt\n```',
          command: ['python', '-m', 'pip', 'install', '-r', 'requirements.txt'],
          cwd: '.',
        },
      },
    },
  },
];

let tools = examples.map((tool) => clone(tool));
let runSeq = 0;
let logSeq = 0;
const handlers = new Set<CoreEventHandlers>();
const logs = new Map<string, LogEntry[]>();
const runs = new Map<string, RunRecord>();
const activations = new Map<string, ActivationStatus>();
const preferences: Record<string, string> = {};
let watchedFolders: string[] = [];
const DEFAULT_INTEGRATION_WORKSPACE = 'C:/Users/JysNexus/workspace';
let integrationWorkspaceCurrent = DEFAULT_INTEGRATION_WORKSPACE;
let integrationWorkspaceRecent: string[] = [];
const mockRunTimers = new Map<string, ReturnType<typeof setTimeout>>();

interface MockBackupPayload {
  schemaVersion: 1;
  exportedAt: string;
  appVersion: string;
  catalogEntries: Array<{ path: string; card: ToolCard; source: ToolSource }>;
  watchedFolders: string[];
  collections: Collection[];
  orgEntries: Array<[string, MockOrgEntry]>;
  preferences: Record<string, string>;
}
const backups = new Map<string, MockBackupPayload>();
const DEFAULT_BACKUP_PATH = 'C:/Users/JysNexus/Backups/jysnexus-backup.json';

type MockOrgEntry = {
  status?: ToolStatus;
  favorite: boolean;
  collections: string[];
  tags?: string[];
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
  favorite: false,
  collections: [],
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
  const toolMap = new Map(tools.map((tool) => [tool.id, tool]));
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
    const tool = toolMap.get(toolId);
    return {
      toolId,
      status: entry.status ?? tool?.status ?? 'development',
      favorite: entry.favorite,
      collections: [...entry.collections],
      tags: entry.tags !== undefined ? [...entry.tags] : [...(tool?.tags ?? [])],
      purpose: entry.purpose,
      howTo: entry.howTo,
      examples: entry.examples,
      notes: entry.notes || tool?.notes || '',
      pending: entry.pending.map((item) => ({ ...item })),
      uses: [...entry.uses],
      usedBy: [...(usedBy.get(toolId) ?? [])].sort(),
    };
  };
  const viewTools: Record<string, ToolOrganizationView> = {};
  for (const tool of tools) viewTools[tool.id] = toView(tool.id);
  const orphans = [...orgEntries.keys()].filter((id) => !toolMap.has(id)).sort().map(toView);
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
  tools: tools.map((tool) => clone(tool)),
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

function slugifyFolder(name: string): string {
  const slug = name
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLocaleLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '');
  return slug.length >= 2 ? slug.slice(0, 64) : 'minha-ferramenta';
}

function resolveActionCommand(tool: Tool, action: ActionKind): { command: string[]; cwd: string } {
  if (action === 'run' && tool.actions.run?.command?.length) {
    return { command: tool.actions.run.command, cwd: tool.actions.run.cwd || tool.dir };
  }
  if (action === 'install' && tool.actions.install?.command?.length) {
    return { command: tool.actions.install.command, cwd: tool.actions.install.cwd || tool.dir };
  }
  if (action === 'open' && tool.actions.open?.command?.length) {
    return { command: tool.actions.open.command, cwd: tool.actions.open.cwd || tool.dir };
  }
  throw { code: 'missing_action', message: 'Ação executável não declarada na ficha.' };
}

function cleanPath(raw: string): string {
  return raw.trim().replace(/[\\/]+$/, '');
}

function normalizePathKey(raw: string): string {
  return cleanPath(raw).replace(/\\/g, '/').toLocaleLowerCase();
}

function isValidToolId(id: string): boolean {
  return /^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(id) && id.length >= 2 && id.length <= 64;
}

function mcpTargetPath(agent: AgentId): string | null {
  switch (agent) {
    case 'opencode':
      return '.opencode/opencode.json';
    case 'copilot':
      return '.mcp.json';
    case 'cursor':
      return '.cursor/mcp.json';
    case 'claude':
    case 'agents':
      return null;
  }
}

function mcpUnavailableMessage(agent: AgentId): string | null {
  if (agent === 'claude') {
    return 'Claude Code compartilha .mcp.json com GitHub Copilot no workspace.';
  }
  if (agent === 'agents') {
    return 'Pasta .agents suporta apenas skills neste workspace.';
  }
  return null;
}

function skillTargetPath(agent: AgentId, toolId: string): string {
  switch (agent) {
    case 'opencode':
      return `.opencode/skills/${toolId}`;
    case 'copilot':
      return `.github/skills/${toolId}`;
    case 'cursor':
      return `.cursor/skills/${toolId}`;
    case 'claude':
      return `.claude/skills/${toolId}`;
    case 'agents':
      return `.agents/skills/${toolId}`;
  }
}

function buildToolActivations(tool: Tool): ActivationStatus[] {
  const hasMcp = Boolean(tool.actions.mcp?.config);
  const hasSkill = Boolean(tool.actions.skill || tool.type === 'skill');
  const serverName = tool.actions.mcp?.serverName || tool.id;
  const snippet = tool.actions.mcp?.config
    ? JSON.stringify({ [serverName]: tool.actions.mcp.config }, null, 2)
    : null;

  return ALL_AGENTS.flatMap((agent) =>
    (['mcp', 'skill'] as IntegrationKind[]).map((kind) => {
      const stored = activations.get(`${tool.id}:${agent}:${kind}`);
      if (stored) return clone(stored);
      if (kind === 'mcp') {
        const targetPath = mcpTargetPath(agent);
        const supportsMcp = targetPath !== null;
        return {
          agent,
          kind,
          state: 'inactive' as const,
          available: supportsMcp && hasMcp,
          message: supportsMcp ? null : mcpUnavailableMessage(agent),
          targetPath,
          entryKey: supportsMcp ? serverName : null,
          snippet: supportsMcp ? snippet : null,
        };
      }
      return {
        agent,
        kind,
        state: 'inactive' as const,
        available: hasSkill,
        message: null,
        targetPath: skillTargetPath(agent, tool.id),
        entryKey: tool.id,
        snippet: null,
      };
    }),
  );
}

function buildFolderInspection(clean: string): FolderInspection {
  const parts = clean.split(/[\\/]/).filter(Boolean);
  const folderName = parts[parts.length - 1] || 'ferramenta';
  const hasManifest = /com-manifest|manifest|jys|alpha/i.test(clean);
  const hasSkillMd = /skill/i.test(clean);
  const id = slugifyFolder(folderName);
  const name = folderName
    .split(/[-_\s]+/)
    .filter(Boolean)
    .map((part) => part.charAt(0).toLocaleUpperCase() + part.slice(1))
    .join(' ');
  return {
    path: clean,
    folderName,
    exists: Boolean(clean) && !/missing|inexistente/i.test(clean),
    hasManifest,
    manifestError: null,
    hasReadme: !hasSkillMd,
    hasSkillMd,
    suggestedCard: {
      schemaVersion: 2,
      id,
      name: name || 'Nova ferramenta',
      type: hasSkillMd ? 'skill' : hasManifest ? 'cli' : 'other',
      description: hasManifest
        ? 'Carregada automaticamente do jys.json encontrado na pasta.'
        : hasSkillMd
          ? 'Skill detectada a partir do SKILL.md na pasta.'
          : 'Resumo extraído do README.md da pasta.',
      status: 'development',
      users: hasSkillMd ? ['agent'] : ['human'],
      actions: hasManifest
        ? { run: { label: 'Executar', command: ['python', 'main.py'], cwd: '.' } }
        : undefined,
    },
  };
}

function resolveBackupPayload(path: string): MockBackupPayload {
  const clean = cleanPath(path);
  if (!clean || /missing|inexistente/i.test(clean)) {
    throw { code: 'io_error', message: 'Arquivo de backup não encontrado.' };
  }
  if (/invalid|corrupt/i.test(clean)) {
    throw { code: 'invalid_json', message: 'Arquivo de backup inválido ou corrompido.' };
  }
  const existing = backups.get(normalizePathKey(clean));
  if (existing) return clone(existing);
  if (normalizePathKey(clean) === normalizePathKey(DEFAULT_BACKUP_PATH)) {
    return {
      schemaVersion: 1,
      exportedAt: new Date().toISOString(),
      appVersion: '0.2.0',
      catalogEntries: [],
      watchedFolders: [],
      collections: [],
      orgEntries: [],
      preferences: {},
    };
  }
  throw { code: 'io_error', message: 'Arquivo de backup não encontrado.' };
}

function summarizeBackup(payload: MockBackupPayload): BackupSummary {
  const existingIds = new Set(tools.map((tool) => tool.id));
  const conflictingToolIds = payload.catalogEntries
    .map((entry) => entry.card.id)
    .filter((id) => existingIds.has(id));
  const missingPathsOnHost = payload.catalogEntries.filter((entry) =>
    /missing|inexistente/i.test(entry.path),
  ).length;
  return {
    exportedAt: payload.exportedAt,
    appVersion: payload.appVersion,
    catalogEntries: payload.catalogEntries.length,
    watchedFolders: payload.watchedFolders.length,
    collections: payload.collections.length,
    organizedTools: payload.orgEntries.length,
    missingPathsOnHost,
    conflictingToolIds,
  };
}

const mockApi: typeof realApi = {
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
    if (tool.type === 'skill') {
      return {
        toolId,
        source: 'skill',
        content: '# Exemplo Skill\n\nLeia os arquivos relevantes e apresente um resumo conciso.',
      };
    }
    if (tool.source === 'workspace' && tool.id !== 'exemplo-app') {
      return {
        toolId,
        source: 'readme',
        content: `# ${tool.name}\n\n${tool.description || 'Sem descrição.'}\n\nEsta documentação é fornecida pelo ambiente de demonstração.`,
      };
    }
    if (tool.notes.trim()) {
      return { toolId, source: 'notes', content: tool.notes };
    }
    return { toolId, source: 'none', content: '' };
  },
  async pickFolder(): Promise<string | null> {
    return 'C:/projetos/meu-script';
  },
  async inspectFolder(path: string): Promise<FolderInspection> {
    return buildFolderInspection(cleanPath(path));
  },
  async addTool(input: AddToolInput): Promise<Tool> {
    const id = input.card.id.trim();
    if (!isValidToolId(id)) {
      throw { code: 'schema_error', message: 'Id inválido: use kebab-case (2–64 caracteres).' };
    }
    if (tools.some((tool) => tool.id === id)) {
      throw { code: 'duplicate_id', message: 'Já existe uma ferramenta com esse id no catálogo.' };
    }
    const source: ToolSource = (input.useInternalManifest ?? true) ? 'internal' : 'external';
    const created = buildTool({ ...input.card, id }, input.path.trim(), source, true);
    tools = [...tools, created];
    emitWorkspace();
    emitOrganization();
    return clone(created);
  },
  async updateToolCard(toolId: string, card: ToolCard): Promise<Tool> {
    const index = tools.findIndex((item) => item.id === toolId);
    if (index < 0) throw { code: 'not_found', message: 'Ferramenta não encontrada.' };
    const existing = tools[index];
    const updated = buildTool({ ...card, id: toolId }, existing.dir, existing.source, existing.pathExists);
    tools = tools.map((item, idx) => (idx === index ? updated : item));
    emitWorkspace();
    emitOrganization();
    return clone(updated);
  },
  async removeTool(toolId: string): Promise<void> {
    if (!tools.some((item) => item.id === toolId)) {
      throw { code: 'not_found', message: 'Ferramenta não encontrada.' };
    }
    tools = tools.filter((item) => item.id !== toolId);
    recentTools = recentTools.filter((item) => item.toolId !== toolId);
    emitWorkspace();
    emitOrganization();
  },
  async openToolAction(toolId: string): Promise<void> {
    const tool = tools.find((item) => item.id === toolId);
    if (!tool) throw { code: 'not_found', message: 'Ferramenta não encontrada.' };
    if (!tool.actions.open?.path) {
      throw { code: 'missing_action', message: 'Esta ferramenta não declara caminho para abrir.' };
    }
  },
  async runToolAction(request: RunActionRequest): Promise<RunRecord> {
    const tool = tools.find((item) => item.id === request.toolId);
    if (!tool) throw { code: 'not_found', message: 'Ferramenta não encontrada.' };
    const resolved = resolveActionCommand(tool, request.action);
    const [program, ...defaultArgs] = resolved.command;
    let args = defaultArgs;
    if (request.argsOverride !== undefined && request.argsOverride !== null) {
      if (1 + request.argsOverride.length > 64) {
        throw { code: 'invalid_args', message: 'Comando excede o limite máximo de 64 argumentos.' };
      }
      for (const token of request.argsOverride) {
        if (token.includes('\0') || token.length > 1024) {
          throw { code: 'invalid_args', message: 'Argumento inválido no comando.' };
        }
      }
      args = [...request.argsOverride];
    }
    const run: RunRecord = {
      id: `mock-run-${++runSeq}`,
      toolId: tool.id,
      action: request.action,
      command: { program, args, cwd: resolved.cwd },
      status: 'running',
      exitCode: null,
      startedAt: new Date().toISOString(),
      endedAt: null,
    };
    runs.set(run.id, run);
    logs.set(run.id, []);
    emitStatus(run);
    const entry = makeLog(run.id, 'system', `Execução iniciada (${request.action}) para ${tool.name}.`);
    logs.get(run.id)?.push(entry);
    handlers.forEach((handler) => handler.onRunLog?.(entry));
    const timer = setTimeout(() => {
      mockRunTimers.delete(run.id);
      const renderedCmd = args.length ? `${program} ${args.join(' ')}` : program;
      const next = makeLog(run.id, 'stdout', `Olá, mundo! (${renderedCmd})`);
      logs.get(run.id)?.push(next);
      handlers.forEach((handler) => handler.onRunLog?.(next));
      const ended: RunRecord = { ...run, status: 'exited', exitCode: 0, endedAt: new Date().toISOString() };
      runs.set(run.id, ended);
      emitStatus(ended);
    }, 80);
    mockRunTimers.set(run.id, timer);
    return run;
  },
  async stopRun(runId: string) {
    const timer = mockRunTimers.get(runId);
    if (timer) {
      clearTimeout(timer);
      mockRunTimers.delete(runId);
    }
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
  async listToolRuns(toolId: string, limit = 50): Promise<RunRecord[]> {
    const capped = Math.max(0, Math.min(limit, 50));
    return [...runs.values()]
      .filter((run) => run.toolId === toolId)
      .reverse()
      .slice(0, capped)
      .map((run) => clone(run));
  },
  async listActivations(toolId: string): Promise<ActivationStatus[]> {
    const tool = tools.find((item) => item.id === toolId);
    if (!tool) {
      return ALL_AGENTS.flatMap((agent) =>
        (['mcp', 'skill'] as IntegrationKind[]).map(
          (kind) =>
            activations.get(`${toolId}:${agent}:${kind}`) ?? {
              agent,
              kind,
              state: 'inactive' as const,
              available: false,
              message: kind === 'mcp' ? mcpUnavailableMessage(agent) : null,
              targetPath: kind === 'mcp' ? mcpTargetPath(agent) : skillTargetPath(agent, toolId),
              entryKey: kind === 'mcp' ? (mcpTargetPath(agent) ? toolId : null) : toolId,
              snippet: null,
            },
        ),
      );
    }
    return buildToolActivations(tool);
  },
  async listAllActivations(): Promise<ToolActivationSummary[]> {
    const summaries: ToolActivationSummary[] = [];
    const knownIds = new Set<string>();
    for (const tool of tools) {
      knownIds.add(tool.id);
      const hasMcp = Boolean(tool.actions.mcp?.config);
      const hasSkill = Boolean(tool.actions.skill || tool.type === 'skill');
      const list = buildToolActivations(tool);
      const hasLedger = list.some((item) => item.state !== 'inactive');
      if (hasMcp || hasSkill || hasLedger) {
        summaries.push({
          toolId: tool.id,
          toolName: tool.name,
          type: tool.type,
          inCatalog: true,
          activations: list,
        });
      }
    }
    const orphanIds = new Set<string>();
    for (const key of activations.keys()) {
      const toolId = key.split(':')[0];
      if (toolId && !knownIds.has(toolId)) orphanIds.add(toolId);
    }
    for (const orphanId of [...orphanIds].sort()) {
      const list = (await mockApi.listActivations(orphanId))
        .filter((item) => item.state !== 'inactive')
        .map((item) => ({
          ...item,
          state: 'modified' as const,
          available: false,
          message: 'ferramenta ausente do catálogo (registro órfão no ledger)',
          snippet: null,
        }));
      if (list.length > 0) {
        summaries.push({
          toolId: orphanId,
          toolName: orphanId,
          type: 'other',
          inCatalog: false,
          activations: list,
        });
      }
    }
    return summaries;
  },
  async applyMcpConfig(toolId: string, agent: AgentId): Promise<ActivationStatus> {
    if (agent === 'claude' || agent === 'agents') {
      throw {
        code: 'activation_not_allowed',
        message: 'Integração MCP não é suportada para este agente neste workspace.',
      };
    }
    const current = (await mockApi.listActivations(toolId)).find(
      (item) => item.agent === agent && item.kind === 'mcp',
    );
    if (!current?.available) throw { code: 'missing_action', message: 'Configuração MCP indisponível nesta ficha.' };
    const next: ActivationStatus = {
      ...current,
      state: 'active',
      message: 'Configuração MCP aplicada com merge seguro.',
    };
    activations.set(`${toolId}:${agent}:mcp`, next);
    return next;
  },
  async removeMcpConfig(toolId: string, agent: AgentId): Promise<ActivationStatus> {
    if (agent === 'claude' || agent === 'agents') {
      throw {
        code: 'activation_not_allowed',
        message: 'Integração MCP não é suportada para este agente neste workspace.',
      };
    }
    const current = (await mockApi.listActivations(toolId)).find(
      (item) => item.agent === agent && item.kind === 'mcp',
    );
    if (!current) throw new Error('Integração MCP não encontrada.');
    const next: ActivationStatus = {
      ...current,
      state: 'inactive',
      message: 'Configuração MCP removida.',
    };
    activations.set(`${toolId}:${agent}:mcp`, next);
    return next;
  },
  async installSkill(toolId: string, agent: AgentId): Promise<ActivationStatus> {
    const current = (await mockApi.listActivations(toolId)).find(
      (item) => item.agent === agent && item.kind === 'skill',
    );
    if (!current?.available) throw { code: 'missing_action', message: 'Skill indisponível para instalação.' };
    const next: ActivationStatus = {
      ...current,
      state: 'active',
      message: 'Skill instalada por link.',
    };
    activations.set(`${toolId}:${agent}:skill`, next);
    return next;
  },
  async copySkill(toolId: string, targetDir: string): Promise<string> {
    if (!tools.some((item) => item.id === toolId)) throw { code: 'not_found', message: 'Ferramenta não encontrada.' };
    if (!targetDir.trim()) throw { code: 'invalid_path', message: 'Informe a pasta de destino.' };
    return `${targetDir.replace(/[\\/]+$/, '')}/${toolId}`;
  },
  async removeSkill(toolId: string, agent: AgentId): Promise<ActivationStatus> {
    const current = (await mockApi.listActivations(toolId)).find(
      (item) => item.agent === agent && item.kind === 'skill',
    );
    if (!current) throw new Error('Integração de skill não encontrada.');
    const next: ActivationStatus = {
      ...current,
      state: 'inactive',
      message: 'Skill removida.',
    };
    activations.set(`${toolId}:${agent}:skill`, next);
    return next;
  },
  async getPreferences() {
    return { ...preferences };
  },
  async setPreference(key: string, value: string) {
    preferences[key] = value;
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
      if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(target)) throw new Error(`Id inválido: ${target}`);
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
      const meta = mockNormalize(
        [tool.id, tool.name, tool.type, tool.description, tool.category, tool.link ?? '', tool.notes].join(' '),
      );
      if (meta.includes(needle)) {
        const strong = mockNormalize(tool.name).includes(needle) || tool.id.includes(needle);
        consider(strong ? 60 : 15, { origin: 'metadata', field: 'metadados', snippet: tool.description || tool.notes || null });
      }
      for (const tag of entry?.tags ?? []) {
        if (mockNormalize(tag).includes(needle)) {
          consider(mockNormalize(tag) === needle ? 90 : 55, { origin: 'tag', field: `tag: ${tag}`, snippet: null });
        }
      }
      const pageFields: Array<[string, string]> = [
        ['Para que serve', entry?.purpose ?? ''],
        ['Como usar', entry?.howTo ?? ''],
        ['Exemplos', entry?.examples ?? ''],
        ['Anotações', entry?.notes ?? ''],
      ];
      for (const [field, value] of pageFields) {
        if (value && mockNormalize(value).includes(needle)) {
          consider(25, { origin: 'page', field, snippet: mockSnippet(value, needle) ?? null });
        }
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
  async getAppVersion(): Promise<string> {
    return '0.3.0';
  },
  async checkForUpdate(): Promise<UpdateInfo | null> {
    return null;
  },
  async installUpdate(): Promise<void> {
    // Em modo mock não reinicia o processo.
  },
  async listOfficialCatalog(): Promise<OfficialCatalogView> {
    const byId = new Map(tools.map((tool) => [tool.id, tool]));
    return {
      available: true,
      rootDir: 'official-tools',
      categories: officialCategories.map((category) => ({ ...category })),
      items: officialCatalogTools.map((item) => {
        const installedTool = byId.get(item.card.id);
        const installedVersion = installedTool?.version?.trim() || null;
        const officialVersion = item.card.version?.trim() || null;
        const updateAvailable = Boolean(
          installedTool &&
            installedTool.source === 'external' &&
            officialVersion &&
            installedVersion !== officialVersion,
        );
        return {
          ...clone(item),
          installed: Boolean(installedTool),
          installedDir: installedTool?.dir ?? null,
          installedVersion,
          updateAvailable,
        };
      }),
      error: null,
    };
  },
  async installOfficialTool(input: InstallOfficialToolInput): Promise<Tool> {
    const item = officialCatalogTools.find((candidate) => candidate.card.id === input.toolId);
    if (!item) {
      throw { code: 'not_found', message: 'Ferramenta oficial não encontrada.' };
    }
    if (tools.some((tool) => tool.id === item.card.id)) {
      throw { code: 'already_exists', message: 'Já existe uma ferramenta com esse id no catálogo.' };
    }
    const parent = input.targetParentDir?.trim()
      ? cleanPath(input.targetParentDir)
      : `C:/Users/JysNexus/installed-tools/${item.category}`;
    const destDir = `${parent}/${item.card.id}`;
    if (tools.some((tool) => normalizePathKey(tool.dir) === normalizePathKey(destDir))) {
      throw { code: 'integration_conflict', message: 'A pasta de destino já está em uso.' };
    }
    const created = buildTool(item.card, destDir, 'external', true);
    tools = [...tools, created];
    emitWorkspace();
    emitOrganization();
    return clone(created);
  },
  async updateOfficialTool(toolId: string): Promise<Tool> {
    const item = officialCatalogTools.find((candidate) => candidate.card.id === toolId);
    if (!item) {
      throw { code: 'not_found', message: 'Ferramenta oficial não encontrada.' };
    }
    const index = tools.findIndex((tool) => tool.id === toolId);
    if (index < 0) {
      throw { code: 'not_found', message: 'Ferramenta não encontrada no catálogo.' };
    }
    const existing = tools[index];
    if (existing.source !== 'external') {
      throw { code: 'invalid_args', message: 'Somente ferramentas externas podem ser atualizadas.' };
    }
    const updated = buildTool(item.card, existing.dir, 'external', true);
    tools = tools.map((tool, idx) => (idx === index ? updated : tool));
    emitWorkspace();
    emitOrganization();
    return clone(updated);
  },
  async getIntegrationWorkspace(): Promise<IntegrationWorkspaceView> {
    return {
      current: integrationWorkspaceCurrent,
      defaultWorkspace: DEFAULT_INTEGRATION_WORKSPACE,
      isCustom: integrationWorkspaceCurrent !== DEFAULT_INTEGRATION_WORKSPACE,
      exists: !/missing|inexistente/i.test(integrationWorkspaceCurrent),
      recent: [...integrationWorkspaceRecent],
    };
  },
  async setIntegrationWorkspace(path: string | null): Promise<IntegrationWorkspaceView> {
    if (!path || !path.trim()) {
      integrationWorkspaceCurrent = DEFAULT_INTEGRATION_WORKSPACE;
    } else {
      const clean = cleanPath(path);
      if (/missing|inexistente/i.test(clean)) {
        throw { code: 'cwd_invalid', message: 'Pasta de projeto não encontrada.' };
      }
      integrationWorkspaceCurrent = clean;
      const key = normalizePathKey(clean);
      integrationWorkspaceRecent = [
        clean,
        ...integrationWorkspaceRecent.filter((item) => normalizePathKey(item) !== key),
      ].slice(0, 8);
    }
    return this.getIntegrationWorkspace();
  },
  async removeOrphanIntegration(input: RemoveOrphanIntegrationInput): Promise<void> {
    activations.delete(`${input.toolId}:${input.agent}:${input.kind}`);
  },
  async pickExecutableFile(): Promise<string | null> {
    return 'C:/Program Files/Microsoft VS Code/Code.exe';
  },
  async listWatchedFolders(): Promise<string[]> {
    return [...watchedFolders];
  },
  async addWatchedFolder(path: string): Promise<string[]> {
    const clean = cleanPath(path);
    if (!clean || /missing|inexistente/i.test(clean)) {
      throw { code: 'cwd_invalid', message: 'Pasta vigiada não encontrada.' };
    }
    const key = normalizePathKey(clean);
    if (watchedFolders.some((folder) => normalizePathKey(folder) === key)) {
      return [...watchedFolders];
    }
    if (watchedFolders.length >= MAX_WATCHED_FOLDERS) {
      throw {
        code: 'invalid_args',
        message: `Limite máximo de ${MAX_WATCHED_FOLDERS} pastas vigiadas atingido.`,
      };
    }
    watchedFolders = [...watchedFolders, clean];
    emitWorkspace();
    return [...watchedFolders];
  },
  async removeWatchedFolder(path: string): Promise<string[]> {
    const key = normalizePathKey(path);
    watchedFolders = watchedFolders.filter((folder) => normalizePathKey(folder) !== key);
    tools = tools.filter(
      (tool) =>
        !(
          tool.source === 'watched' &&
          normalizePathKey(tool.dir).startsWith(`${key}/`)
        ),
    );
    emitWorkspace();
    return [...watchedFolders];
  },
  async inspectBatchFolder(path: string): Promise<BatchInspection> {
    const rootPath = cleanPath(path);
    if (!rootPath || /missing|inexistente/i.test(rootPath)) {
      return { rootPath, exists: false, candidates: [], skippedExisting: 0 };
    }
    const existingDirs = new Set(tools.map((tool) => normalizePathKey(tool.dir)));
    const candidateDirs = [
      `${rootPath}/ferramenta-alpha`,
      `${rootPath}/skill-beta`,
      `${rootPath}/util-gamma`,
    ];
    const candidates: FolderInspection[] = [];
    let skippedExisting = 0;
    for (const dir of candidateDirs) {
      if (existingDirs.has(normalizePathKey(dir))) {
        skippedExisting += 1;
      } else {
        candidates.push(buildFolderInspection(dir));
      }
    }
    return { rootPath, exists: true, candidates, skippedExisting };
  },
  async addToolsBatch(inputs: AddToolInput[]): Promise<Tool[]> {
    const seenIds = new Set(tools.map((tool) => tool.id));
    const created: Tool[] = [];
    for (const input of inputs) {
      const id = input.card.id.trim();
      if (!isValidToolId(id)) {
        throw { code: 'schema_error', message: `Id inválido (${id}): use kebab-case (2–64 caracteres).` };
      }
      if (seenIds.has(id)) {
        throw { code: 'duplicate_id', message: `Já existe uma ferramenta com id "${id}".` };
      }
      seenIds.add(id);
      const source: ToolSource = (input.useInternalManifest ?? true) ? 'internal' : 'external';
      created.push(buildTool({ ...input.card, id }, cleanPath(input.path), source, true));
    }
    tools = [...tools, ...created];
    emitWorkspace();
    emitOrganization();
    return created.map((tool) => clone(tool));
  },
  async relocateTool(toolId: string, newPath: string): Promise<Tool> {
    const index = tools.findIndex((tool) => tool.id === toolId);
    if (index < 0) {
      throw { code: 'not_found', message: 'Ferramenta não encontrada.' };
    }
    const clean = cleanPath(newPath);
    if (!clean || /missing|inexistente/i.test(clean)) {
      throw { code: 'cwd_invalid', message: 'Pasta de destino não encontrada.' };
    }
    const existing = tools[index];
    const updated: Tool = {
      ...clone(existing),
      dir: clean,
      pathExists: true,
      warnings: existing.warnings.filter((issue) => issue.code !== 'missing_path'),
    };
    tools = tools.map((tool, idx) => (idx === index ? updated : tool));
    emitWorkspace();
    return clone(updated);
  },
  async openPathFolder(path: string): Promise<void> {
    const clean = cleanPath(path);
    if (!clean || /missing|inexistente/i.test(clean)) {
      throw { code: 'cwd_invalid', message: 'Pasta não encontrada.' };
    }
  },
  async pickSaveFile(defaultName?: string): Promise<string | null> {
    const name = defaultName?.trim() || 'jysnexus-backup.json';
    return `C:/Users/JysNexus/Backups/${name}`;
  },
  async pickOpenFile(): Promise<string | null> {
    return DEFAULT_BACKUP_PATH;
  },
  async exportBackup(path: string): Promise<BackupSummary> {
    const clean = cleanPath(path);
    if (!clean) {
      throw { code: 'invalid_args', message: 'Informe o caminho do arquivo de backup.' };
    }
    const exportedPrefs: Record<string, string> = {};
    for (const key of ['shortcut.editor.argv', 'shortcut.terminal.argv', 'sidebar.collapsed']) {
      if (key in preferences) exportedPrefs[key] = preferences[key];
    }
    const payload: MockBackupPayload = {
      schemaVersion: 1,
      exportedAt: new Date().toISOString(),
      appVersion: '0.2.0',
      catalogEntries: tools
        .filter((tool) => tool.source !== 'workspace')
        .map((tool) => ({ path: tool.dir, card: clone(tool.card), source: tool.source })),
      watchedFolders: [...watchedFolders],
      collections: collections.map((collection) => ({ ...collection })),
      orgEntries: [...orgEntries.entries()].map(([id, entry]) => [id, clone(entry)]),
      preferences: exportedPrefs,
    };
    backups.set(normalizePathKey(clean), payload);
    const summary = summarizeBackup(payload);
    return { ...summary, conflictingToolIds: [] };
  },
  async inspectBackup(path: string): Promise<BackupSummary> {
    const payload = resolveBackupPayload(path);
    return summarizeBackup(payload);
  },
  async importBackup(path: string, mode: BackupImportMode): Promise<BackupImportResult> {
    const payload = resolveBackupPayload(path);
    const warnings: string[] = [];
    let addedTools = 0;
    let skippedTools = 0;
    let addedWatchedFolders = 0;
    let mergedCollections = 0;

    if (mode === 'replace') {
      const workspaceTools = tools.filter((tool) => tool.source === 'workspace');
      const restored = payload.catalogEntries.map((entry) =>
        buildTool(
          entry.card,
          entry.path,
          entry.source === 'internal' ? 'internal' : 'external',
          !/missing|inexistente/i.test(entry.path),
        ),
      );
      tools = [...workspaceTools, ...restored];
      addedTools = restored.length;

      watchedFolders = payload.watchedFolders.slice(0, MAX_WATCHED_FOLDERS);
      addedWatchedFolders = watchedFolders.length;
      if (payload.watchedFolders.length > MAX_WATCHED_FOLDERS) {
        warnings.push(`Apenas ${MAX_WATCHED_FOLDERS} pastas vigiadas foram importadas.`);
      }

      collections = payload.collections.map((collection) => ({ ...collection }));
      mergedCollections = collections.length;
      orgEntries.clear();
      for (const [id, entry] of payload.orgEntries) {
        orgEntries.set(id, clone(entry));
      }
      for (const key of ['shortcut.editor.argv', 'shortcut.terminal.argv', 'sidebar.collapsed']) {
        if (key in payload.preferences) preferences[key] = payload.preferences[key];
        else delete preferences[key];
      }
    } else {
      const existingIds = new Set(tools.map((tool) => tool.id));
      for (const entry of payload.catalogEntries) {
        if (existingIds.has(entry.card.id)) {
          skippedTools += 1;
          continue;
        }
        existingIds.add(entry.card.id);
        tools = [
          ...tools,
          buildTool(
            entry.card,
            entry.path,
            entry.source === 'internal' ? 'internal' : 'external',
            !/missing|inexistente/i.test(entry.path),
          ),
        ];
        addedTools += 1;
      }

      const existingFolders = new Set(watchedFolders.map(normalizePathKey));
      for (const folder of payload.watchedFolders) {
        const key = normalizePathKey(folder);
        if (existingFolders.has(key)) continue;
        if (watchedFolders.length >= MAX_WATCHED_FOLDERS) {
          warnings.push(`Limite de ${MAX_WATCHED_FOLDERS} pastas vigiadas atingido; excedentes ignoradas.`);
          break;
        }
        existingFolders.add(key);
        watchedFolders = [...watchedFolders, cleanPath(folder)];
        addedWatchedFolders += 1;
      }

      const existingCollections = new Set(collections.map((collection) => collection.id));
      for (const collection of payload.collections) {
        if (!existingCollections.has(collection.id)) {
          existingCollections.add(collection.id);
          collections = [...collections, { ...collection }];
          mergedCollections += 1;
        }
      }
      for (const [id, entry] of payload.orgEntries) {
        if (!orgEntries.has(id)) {
          orgEntries.set(id, clone(entry));
        }
      }
      for (const [key, value] of Object.entries(payload.preferences)) {
        if (!(key in preferences)) preferences[key] = value;
      }
    }

    emitWorkspace();
    emitOrganization();
    return {
      addedTools,
      skippedTools,
      addedWatchedFolders,
      mergedCollections,
      warnings,
    };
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
  onUpdateProgress(handler: (progress: UpdateProgress) => void) {
    const wrapped: CoreEventHandlers = { onUpdateProgress: handler };
    handlers.add(wrapped);
    return Promise.resolve(() => handlers.delete(wrapped));
  },
  onDragDrop(handler: (paths: string[]) => void) {
    const wrapped: CoreEventHandlers = { onDragDrop: handler };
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
  for (const timer of mockRunTimers.values()) clearTimeout(timer);
  mockRunTimers.clear();
  tools = examples.map((tool) => clone(tool));
  runSeq = 0;
  logSeq = 0;
  handlers.clear();
  logs.clear();
  runs.clear();
  activations.clear();
  collections = [];
  orgEntries.clear();
  recentTools = [];
  watchedFolders = [];
  integrationWorkspaceCurrent = DEFAULT_INTEGRATION_WORKSPACE;
  integrationWorkspaceRecent = [];
  backups.clear();
  for (const key of Object.keys(preferences)) delete preferences[key];
}

export const resetMockState = resetMock;
