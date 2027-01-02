import type {
  ActivationState,
  AgentId,
  RunRecord,
  Tool,
  ToolIssue,
  ToolSource,
  ToolStatus,
  ToolType,
} from './api';

export const toolTypeLabels: Record<ToolType, string> = {
  app: 'App',
  cli: 'CLI',
  mcp: 'MCP',
  skill: 'Skill',
  other: 'Outro',
};

export const toolStatusLabels: Record<ToolStatus, string> = {
  idea: 'Ideia',
  development: 'Em desenvolvimento',
  ready: 'Pronta',
  archived: 'Arquivada',
};

export const toolSourceLabels: Record<ToolSource, string> = {
  workspace: 'Workspace',
  watched: 'Pasta vigiada',
  internal: 'Pasta da ferramenta',
  external: 'Catálogo local',
};

export const agentLabels: Record<AgentId, string> = {
  opencode: 'OpenCode',
  copilot: 'GitHub Copilot',
  cursor: 'Cursor',
  claude: 'Claude Code',
  agents: 'Agentes (.agents)',
};

export const activationStateLabels: Record<ActivationState, string> = {
  active: 'Ativa',
  inactive: 'Inativa',
  modified: 'Modificada',
  conflict: 'Conflito',
  error: 'Erro',
};

export const toolTypeValues: ToolType[] = ['app', 'cli', 'mcp', 'skill', 'other'];
export const toolStatusValues: ToolStatus[] = ['idea', 'development', 'ready', 'archived'];
export const agentValues: AgentId[] = ['opencode', 'copilot', 'cursor', 'claude', 'agents'];

export type CatalogView =
  | { kind: 'all' }
  | { kind: 'favorites' }
  | { kind: 'recents' }
  | { kind: 'type'; value: ToolType }
  | { kind: 'collection'; id: string };

export function issueLocation(issue: ToolIssue): string {
  return [issue.path, issue.jsonPath].filter(Boolean).join(' · ') || 'Localização não informada';
}

export function normalizeText(value: string): string {
  return value
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLocaleLowerCase()
    .trim();
}

export function safeHexColor(value: string | null | undefined): string | null {
  if (!value) return null;
  const trimmed = value.trim();
  return /^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/.test(trimmed) ? trimmed : null;
}

export function runStatusLabel(status: RunRecord['status'] | undefined): string {
  const labels: Record<RunRecord['status'], string> = {
    running: 'Em execução',
    exited: 'Concluída',
    failed: 'Falhou',
    stopped: 'Parada',
    interrupted: 'Interrompida',
  };
  return status ? labels[status] : 'Nenhuma execução ainda';
}

export function formatDateTime(iso: string | null | undefined): string {
  if (!iso) return '—';
  const parsed = new Date(iso);
  if (Number.isNaN(parsed.getTime())) return iso;
  return parsed.toLocaleString('pt-BR', {
    dateStyle: 'short',
    timeStyle: 'short',
  });
}

export function formatRunSummary(run: RunRecord): string {
  const status = runStatusLabel(run.status);
  const exit = run.exitCode !== null ? ` (código ${run.exitCode})` : '';
  return `${formatDateTime(run.startedAt)} · ${run.action} · ${status}${exit}`;
}

export function searchableToolText(tool: Tool): string {
  return normalizeText(
    [
      tool.id,
      tool.name,
      tool.type,
      toolTypeLabels[tool.type],
      tool.description,
      tool.category,
      tool.link ?? '',
      tool.notes,
      ...tool.tags,
    ].join(' '),
  );
}

export function formatArgv(command: string[]): string {
  return command
    .map((part) => {
      if (part === '') return "''";
      const needsQuoting = /[\s'"\\]/.test(part) || part.startsWith('[');
      if (!needsQuoting) return part;
      if (!part.includes("'")) {
        return `'${part}'`;
      }
      const escaped = part.replace(/\\/g, '\\\\').replace(/"/g, '\\"');
      return `"${escaped}"`;
    })
    .join(' ');
}

export function parseCommandInput(raw: string): string[] {
  const trimmed = raw.trim();
  if (!trimmed) return [];
  if (trimmed.startsWith('[')) {
    try {
      const parsed = JSON.parse(trimmed);
      if (Array.isArray(parsed) && parsed.every((item) => typeof item === 'string')) {
        return parsed.map((item) => item.trim()).filter(Boolean);
      }
    } catch {
      // Fallback para separação por espaço/aspas
    }
  }
  const tokens: string[] = [];
  let current = '';
  let quote: '"' | "'" | null = null;
  let inToken = false;

  for (let i = 0; i < trimmed.length; i += 1) {
    const ch = trimmed[i];
    if (quote === "'") {
      if (ch === "'") {
        quote = null;
      } else {
        current += ch;
      }
    } else if (quote === '"') {
      if (ch === '\\' && i + 1 < trimmed.length) {
        const next = trimmed[i + 1];
        if (next === '\\' || next === '"') {
          current += next;
          i += 1;
          continue;
        }
      }
      if (ch === '"') {
        quote = null;
      } else {
        current += ch;
      }
    } else if (ch === '"' || ch === "'") {
      quote = ch;
      inToken = true;
    } else if (/\s/.test(ch)) {
      if (inToken) {
        tokens.push(current);
        current = '';
        inToken = false;
      }
    } else {
      current += ch;
      inToken = true;
    }
  }

  if (inToken) tokens.push(current);
  return tokens;
}

export function trapFocus(event: KeyboardEvent, dialog: HTMLElement | null): void {
  if (event.key !== 'Tab' || !dialog) return;
  const focusable = [...dialog.querySelectorAll<HTMLElement>(
    'button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [href], [tabindex]:not([tabindex="-1"])',
  )].filter((element) => !element.hasAttribute('hidden'));
  if (!focusable.length) {
    event.preventDefault();
    dialog.focus();
    return;
  }
  const first = focusable[0];
  const last = focusable[focusable.length - 1];
  if (event.shiftKey && (document.activeElement === first || !dialog.contains(document.activeElement))) {
    event.preventDefault();
    last.focus();
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault();
    first.focus();
  }
}
