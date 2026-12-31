import type { InterfaceKind, Tool, ToolIssue } from './api';

export const interfaceLabels: Record<InterfaceKind, string> = {
  app: 'App',
  cli: 'CLI',
  mcp: 'MCP',
  skill: 'Skill',
};

export function issueLocation(issue: ToolIssue): string {
  return [issue.path, issue.jsonPath].filter(Boolean).join(' · ') || 'Localização não informada';
}

export function searchableToolText(tool: Tool): string {
  return [
    tool.id,
    tool.name,
    tool.description,
    tool.category,
    ...Object.keys(tool.interfaces),
  ]
    .join(' ')
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLocaleLowerCase();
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
