<script lang="ts">
  import { onMount } from 'svelte';
  import {
    ArrowLeft,
    Check,
    CircleAlert,
    Copy,
    Download,
    ExternalLink,
    FolderOpen,
    FolderSync,
    Globe,
    Link2,
    LoaderCircle,
    MoreHorizontal,
    Pencil,
    Play,
    RotateCcw,
    Square,
    SquareTerminal,
    Star,
    Trash2,
    TriangleAlert,
  } from 'lucide-svelte';
  import type {
    ActionKind,
    ActivationStatus,
    AgentId,
    DocSource,
    IntegrationWorkspaceView,
    LogEntry,
    OrganizationView,
    RunRecord,
    Tool,
    ToolOrganizationView,
  } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import { errorMessage } from '../lib/api';
  import { renderSafeMarkdown } from '../lib/markdown';
  import {
    agentLabels,
    agentValues,
    formatArgv,
    parseCommandInput,
    runStatusLabel,
    toolStatusLabels,
    toolTypeLabels,
  } from '../lib/presentation';
  import AddToolDialog from './AddToolDialog.svelte';
  import ModalFrame from './ModalFrame.svelte';
  import ToolLogsPanel from './ToolLogsPanel.svelte';
  import ToolOrganization from './ToolOrganization.svelte';

  let {
    tool,
    organization,
    tools,
    bindings,
    onBack,
    onOpenTool,
    onOpenPreferences,
    onToast,
    onOrgChange,
    onToolUpdated,
    onToolRemoved,
  }: {
    tool: Tool;
    organization: OrganizationView | null;
    tools: Tool[];
    bindings: AppBindings;
    onBack: () => void;
    onOpenTool?: (id: string) => void;
    onOpenPreferences?: () => void;
    onToast: (message: string, kind?: 'success' | 'error' | 'info') => void;
    onOrgChange: (view: OrganizationView) => void;
    onToolUpdated: () => void;
    onToolRemoved: () => void;
  } = $props();

  type DetailTab = 'overview' | 'docs' | 'org' | 'logs';
  type ConfirmModal =
    | {
        kind: 'run';
        action: ActionKind;
        label: string;
        command: string[];
        defaultArgsText: string;
        cwd: string;
      }
    | { kind: 'mcp-apply'; agent: AgentId; targetPath: string; entryKey: string; snippet: string }
    | { kind: 'mcp-remove'; agent: AgentId; targetPath: string; entryKey: string }
    | { kind: 'skill-install'; agent: AgentId; targetPath: string }
    | { kind: 'skill-remove'; agent: AgentId; targetPath: string }
    | { kind: 'skill-copy'; targetDir: string; label: string }
    | { kind: 'remove-tool' };

  let activeTab = $state<DetailTab>('overview');
  let favoriteBusy = $state(false);
  let shortcutBusy = $state('');
  let relocateBusy = $state(false);
  let copiedQuick = $state<'id' | 'dir' | null>(null);
  let editCardOpen = $state(false);
  let menuOpen = $state(false);
  let menuContainer = $state<HTMLDivElement | null>(null);

  const defaultOrgEntry = (currentTool: Tool): ToolOrganizationView => ({
    toolId: currentTool.id,
    status: currentTool.status ?? 'development',
    favorite: false,
    collections: [],
    tags: [...currentTool.tags],
    purpose: '',
    howTo: '',
    examples: '',
    notes: currentTool.notes ?? '',
    pending: [],
    uses: [],
    usedBy: [],
  });

  const orgView = $derived<OrganizationView>(
    organization ?? { collections: [], tools: {}, orphans: [], error: null },
  );
  const orgEntry = $derived(organization?.tools[tool.id] ?? defaultOrgEntry(tool));
  const isArchived = $derived(orgEntry.status === 'archived');
  const safeExternalLink = $derived(
    tool.link && /^https?:\/\//i.test(tool.link.trim()) ? tool.link.trim() : null,
  );

  // Markdown renderizado (sanitizado)
  let docHtml = $state('');
  let docSource = $state<DocSource>('none');
  let docLoading = $state(false);
  let docError = $state('');
  let notesHtml = $state('');
  let installHtml = $state('');
  let mcpHtml = $state('');
  let skillHtml = $state('');

  // Execução, histórico e logs
  let run = $state<RunRecord | null>(null);
  let runs = $state<RunRecord[]>([]);
  let logs = $state<LogEntry[]>([]);
  let runError = $state('');
  let runBusy = $state(false);
  let runArgsText = $state('');

  // Integrações MCP e Skill
  let activationList = $state<ActivationStatus[]>([]);
  let integrationWorkspace = $state<IntegrationWorkspaceView | null>(null);
  let workspaceBusy = $state(false);
  let activationLoading = $state(false);
  let actionBusy = $state(false);
  let copiedMcp = $state(false);
  let deactivateOnRemove = $state(false);

  // Controle de sequência para respostas assíncronas
  let docSeq = 0;
  let runSeq = 0;
  let activationSeq = 0;

  // Confirmação simples
  let confirmModal = $state<ConfirmModal | null>(null);

  const hasOpenAction = $derived(Boolean(tool.actions.open?.path || tool.actions.open?.command?.length));
  const hasRunAction = $derived(Boolean(tool.actions.run?.command?.length));
  const hasInstallAction = $derived(Boolean(tool.actions.install?.instructions || tool.actions.install?.command?.length));
  const hasMcpAction = $derived(Boolean(tool.actions.mcp?.config || tool.actions.mcp?.instructions));
  const hasSkillAction = $derived(Boolean(tool.actions.skill || tool.type === 'skill'));
  const hasAnyAction = $derived(
    hasOpenAction || hasRunAction || hasInstallAction || hasMcpAction || hasSkillAction,
  );
  const primaryActionKind = $derived<'run' | 'open' | 'install' | null>(
    hasRunAction
      ? 'run'
      : hasOpenAction
        ? 'open'
        : tool.actions.install?.command?.length
          ? 'install'
          : null,
  );
  const hasExecutableAction = $derived(
    Boolean(
      tool.actions.run?.command?.length ||
        tool.actions.install?.command?.length ||
        tool.actions.open?.command?.length,
    ),
  );

  const mcpSnippet = $derived.by(() => {
    if (!tool.actions.mcp?.config) return '';
    const serverName = tool.actions.mcp.serverName || tool.id;
    return JSON.stringify({ [serverName]: tool.actions.mcp.config }, null, 2);
  });

  const tabs = $derived(
    [
      { id: 'overview' as const, label: 'Visão geral', available: true },
      { id: 'docs' as const, label: 'Documentação', available: true },
      { id: 'org' as const, label: 'Organização', available: true },
      { id: 'logs' as const, label: 'Logs', available: hasExecutableAction || Boolean(run) || runs.length > 0 },
    ].filter((tab) => tab.available),
  );

  const agentName = (agent: AgentId): string => agentLabels[agent];

  function activationFor(agent: AgentId, kind: 'mcp' | 'skill'): ActivationStatus | undefined {
    return activationList.find((item) => item.agent === agent && item.kind === kind);
  }

  const mcpAgentRows = $derived(
    agentValues.map((agent) => {
      const status = activationFor(agent, 'mcp');
      const unavailable = status?.available === false || (!status && (agent === 'claude' || agent === 'agents'));
      return { agent, status, unavailable };
    }),
  );
  const skillAgentRows = $derived(
    agentValues.map((agent) => ({ agent, status: activationFor(agent, 'skill') })),
  );
  const activeIntegrations = $derived(
    activationList.filter((item) => item.state === 'active'),
  );

  const resolvedRunPreview = $derived.by(() => {
    if (confirmModal?.kind !== 'run') return '';
    const program = confirmModal.command[0] ?? '';
    const args = parseCommandInput(runArgsText);
    return formatArgv([program, ...args]);
  });

  const recentArgPresets = $derived.by(() => {
    if (confirmModal?.kind !== 'run') return [];
    const seen = new Set<string>([confirmModal.defaultArgsText.trim()]);
    const presets: string[] = [];
    for (const item of runs) {
      if (item.action !== confirmModal.action) continue;
      const formatted = formatArgv(item.command.args).trim();
      if (!formatted || seen.has(formatted)) continue;
      seen.add(formatted);
      presets.push(formatted);
      if (presets.length >= 4) break;
    }
    return presets;
  });

  async function copyCardJson(): Promise<void> {
    try {
      const payload = JSON.stringify({ schemaVersion: 2, ...tool.card }, null, 2);
      await navigator.clipboard.writeText(payload);
      onToast('Ficha jys.json copiada para a área de transferência.', 'success');
    } catch {
      onToast('Não foi possível copiar a ficha jys.json.', 'error');
    }
  }

  onMount(() => {
    void loadDoc();
    if (hasExecutableAction) void loadLatestRun();
    if (hasMcpAction || hasSkillAction) void loadActivations();
    let disposed = false;
    let unlisten: (() => void) | undefined;
    bindings.events
      .subscribe({
        onRunLog: (entry) => {
          if (run?.id === entry.runId) {
            logs = [...logs, entry].slice(-5000);
          }
        },
        onRunStatus: (next) => {
          if (next.toolId !== tool.id) return;
          if (!run || run.id === next.id) run = next;
          const exists = runs.some((item) => item.id === next.id);
          runs = exists
            ? runs.map((item) => (item.id === next.id ? next : item))
            : [next, ...runs].slice(0, 50);
        },
      })
      .then((stop) => {
        if (disposed) stop();
        else unlisten = stop;
      })
      .catch((error) => {
        if (!disposed) {
          onToast(`Não foi possível acompanhar eventos: ${errorMessage(error)}`, 'error');
        }
      });
    return () => {
      disposed = true;
      unlisten?.();
    };
  });

  $effect(() => {
    const texts = [
      tool.notes ?? '',
      tool.actions.install?.instructions ?? '',
      tool.actions.mcp?.instructions ?? '',
      tool.actions.skill?.instructions ?? '',
    ];
    let cancelled = false;
    Promise.all(texts.map((text) => renderSafeMarkdown(text)))
      .then(([n, inst, mcp, sk]) => {
        if (cancelled) return;
        notesHtml = n;
        installHtml = inst;
        mcpHtml = mcp;
        skillHtml = sk;
      })
      .catch((error) => {
        console.error('[jysnexus] falha ao renderizar markdown da ficha:', error);
        if (!cancelled) {
          notesHtml = '';
          installHtml = '';
          mcpHtml = '';
          skillHtml = '';
        }
      });
    return () => {
      cancelled = true;
    };
  });

  async function loadDoc(): Promise<void> {
    const seq = ++docSeq;
    docLoading = true;
    docError = '';
    try {
      const doc = await bindings.api.readToolDoc(tool.id);
      const rendered = await renderSafeMarkdown(doc.content);
      if (seq !== docSeq) return;
      docHtml = rendered;
      docSource = doc.source;
    } catch (error) {
      if (seq !== docSeq) return;
      docError = errorMessage(error);
    } finally {
      if (seq === docSeq) docLoading = false;
    }
  }

  async function loadLatestRun(): Promise<void> {
    const seq = ++runSeq;
    try {
      const [latest, history] = await Promise.all([
        bindings.api.getLatestRun(tool.id),
        bindings.api.listToolRuns(tool.id, 50).catch((): RunRecord[] => []),
      ]);
      if (seq !== runSeq) return;
      runs = history.length ? history : latest ? [latest] : [];
      const activeRun = latest ?? history[0] ?? null;
      if (!activeRun) return;
      run = activeRun;
      const persisted = await bindings.api.getRunLogs(activeRun.id);
      if (seq !== runSeq) return;
      logs = mergeLogs(
        persisted,
        logs.filter((entry) => entry.runId === activeRun.id),
      ).slice(-5000);
    } catch (error) {
      if (seq !== runSeq) return;
      onToast(`Não foi possível carregar a última execução: ${errorMessage(error)}`, 'error');
    }
  }

  async function selectHistoryRun(runId: string): Promise<void> {
    const selected = runs.find((item) => item.id === runId);
    if (!selected) return;
    run = selected;
    try {
      const persisted = await bindings.api.getRunLogs(runId);
      logs = persisted.slice(-5000);
    } catch (error) {
      onToast(`Não foi possível carregar os logs da execução: ${errorMessage(error)}`, 'error');
    }
  }

  async function loadActivations(): Promise<void> {
    const seq = ++activationSeq;
    activationLoading = true;
    try {
      const [ws, list] = await Promise.all([
        bindings.api.getIntegrationWorkspace().catch(() => null),
        bindings.api.listActivations(tool.id),
      ]);
      if (seq !== activationSeq) return;
      integrationWorkspace = ws;
      activationList = list;
    } catch (error) {
      if (seq !== activationSeq) return;
      activationList = [];
      onToast(`Não foi possível carregar as integrações: ${errorMessage(error)}`, 'error');
    } finally {
      if (seq === activationSeq) activationLoading = false;
    }
  }

  async function pickIntegrationWorkspace(): Promise<void> {
    if (workspaceBusy) return;
    try {
      const picked = await bindings.api.pickFolder();
      if (!picked) return;
      await changeIntegrationWorkspace(picked);
    } catch (error) {
      onToast(`Não foi possível selecionar o projeto: ${errorMessage(error)}`, 'error');
    }
  }

  async function changeIntegrationWorkspace(path: string | null): Promise<void> {
    workspaceBusy = true;
    try {
      integrationWorkspace = await bindings.api.setIntegrationWorkspace(path);
      await loadActivations();
      onToast(
        path ? 'Projeto de destino atualizado.' : 'Projeto de destino restaurado para o padrão.',
        'success',
      );
    } catch (error) {
      onToast(`Não foi possível alterar o projeto: ${errorMessage(error)}`, 'error');
    } finally {
      workspaceBusy = false;
    }
  }

  function mergeLogs(...entries: LogEntry[][]): LogEntry[] {
    const unique = new Map<string, LogEntry>();
    for (const entry of entries.flat()) unique.set(`${entry.runId}:${entry.seq}`, entry);
    return [...unique.values()].sort((left, right) => left.seq - right.seq);
  }

  function openRunConfirm(action: ActionKind, label: string, command: string[], cwd: string): void {
    const defaultArgsText = formatArgv(command.slice(1));
    runArgsText = defaultArgsText;
    runError = '';
    confirmModal = {
      kind: 'run',
      action,
      label,
      command,
      defaultArgsText,
      cwd,
    };
  }

  async function triggerOpenAction(): Promise<void> {
    const open = tool.actions.open;
    if (!open) return;
    if (open.path) {
      actionBusy = true;
      try {
        await bindings.api.openToolAction(tool.id);
      } catch (error) {
        onToast(`Não foi possível abrir: ${errorMessage(error)}`, 'error');
      } finally {
        actionBusy = false;
      }
    } else if (open.command?.length) {
      openRunConfirm('open', open.label || 'Abrir', open.command, open.cwd || tool.dir);
    }
  }

  function requestRunAction(action: 'run' | 'install'): void {
    if (action === 'run' && tool.actions.run?.command?.length) {
      openRunConfirm(
        'run',
        tool.actions.run.label || 'Rodar',
        tool.actions.run.command,
        tool.actions.run.cwd || tool.dir,
      );
    } else if (action === 'install' && tool.actions.install?.command?.length) {
      openRunConfirm(
        'install',
        tool.actions.install.label || 'Instalar',
        tool.actions.install.command,
        tool.actions.install.cwd || tool.dir,
      );
    }
  }

  async function copyQuick(kind: 'id' | 'dir', value: string): Promise<void> {
    try {
      await navigator.clipboard.writeText(value);
      copiedQuick = kind;
      onToast(kind === 'id' ? 'ID copiado.' : 'Caminho da pasta copiado.', 'success');
      setTimeout(() => {
        if (copiedQuick === kind) copiedQuick = null;
      }, 2000);
    } catch {
      onToast('Não foi possível copiar para a área de transferência.', 'error');
    }
  }

  async function copyMcpConfig(): Promise<void> {
    if (!mcpSnippet) return;
    try {
      await navigator.clipboard.writeText(mcpSnippet);
      copiedMcp = true;
      onToast('Configuração MCP copiada.', 'success');
      setTimeout(() => (copiedMcp = false), 2000);
    } catch {
      onToast('Não foi possível copiar para a área de transferência.', 'error');
    }
  }

  function defaultMcpPath(agent: AgentId): string {
    switch (agent) {
      case 'opencode':
        return '.opencode/opencode.json';
      case 'copilot':
        return '.mcp.json';
      case 'cursor':
        return '.cursor/mcp.json';
      case 'claude':
      case 'agents':
        return '';
    }
  }

  function defaultSkillDir(agent: AgentId): string {
    switch (agent) {
      case 'opencode':
        return '.opencode/skills';
      case 'copilot':
        return '.github/skills';
      case 'cursor':
        return '.cursor/skills';
      case 'claude':
        return '.claude/skills';
      case 'agents':
        return '.agents/skills';
    }
  }

  function requestMcpAction(agent: AgentId): void {
    const current = activationFor(agent, 'mcp');
    if (current?.available === false) return;
    const targetPath = current?.targetPath || defaultMcpPath(agent);
    const entryKey = current?.entryKey || tool.actions.mcp?.serverName || tool.id;
    if (current?.state === 'active') {
      confirmModal = { kind: 'mcp-remove', agent, targetPath, entryKey };
    } else {
      confirmModal = {
        kind: 'mcp-apply',
        agent,
        targetPath,
        entryKey,
        snippet: current?.snippet || mcpSnippet,
      };
    }
  }

  function requestSkillInstall(agent: AgentId): void {
    const current = activationFor(agent, 'skill');
    const targetPath = current?.targetPath || `${defaultSkillDir(agent)}/${tool.id}`;
    if (current?.state === 'active') {
      confirmModal = { kind: 'skill-remove', agent, targetPath };
    } else {
      confirmModal = { kind: 'skill-install', agent, targetPath };
    }
  }

  async function requestSkillCopy(preset?: AgentId): Promise<void> {
    let targetDir: string | null = null;
    let label = '';
    if (preset) {
      targetDir = defaultSkillDir(preset);
      label = `${agentName(preset)} (${targetDir})`;
    } else {
      try {
        targetDir = await bindings.api.pickFolder();
        label = targetDir || '';
      } catch (error) {
        onToast(`Não foi possível escolher a pasta: ${errorMessage(error)}`, 'error');
        return;
      }
    }
    if (!targetDir) return;
    confirmModal = { kind: 'skill-copy', targetDir, label };
  }

  async function executeConfirmed(): Promise<void> {
    const modal = confirmModal;
    if (!modal) return;
    actionBusy = true;
    runError = '';
    try {
      if (modal.kind === 'run') {
        runBusy = true;
        const editedArgs = runArgsText.trim() !== modal.defaultArgsText.trim();
        const request = editedArgs
          ? { toolId: tool.id, action: modal.action, argsOverride: parseCommandInput(runArgsText) }
          : { toolId: tool.id, action: modal.action };
        const started = await bindings.api.runToolAction(request);
        run = started;
        runs = [started, ...runs.filter((item) => item.id !== started.id)].slice(0, 50);
        logs = mergeLogs(
          await bindings.api.getRunLogs(started.id),
          logs.filter((entry) => entry.runId === started.id),
        ).slice(-5000);
        confirmModal = null;
        activeTab = 'logs';
        onToast('Execução iniciada.', 'success');
      } else if (modal.kind === 'mcp-apply') {
        const updated = await bindings.api.applyMcpConfig(tool.id, modal.agent);
        updateActivationState(updated);
        confirmModal = null;
        if (updated.state === 'conflict') {
          onToast(updated.message || 'Conflito de configuração; nada foi alterado.', 'error');
        } else {
          onToast(`MCP aplicado no ${agentName(modal.agent)}.`, 'success');
        }
      } else if (modal.kind === 'mcp-remove') {
        const updated = await bindings.api.removeMcpConfig(tool.id, modal.agent);
        updateActivationState(updated);
        confirmModal = null;
        onToast(`MCP removido do ${agentName(modal.agent)}.`, 'success');
      } else if (modal.kind === 'skill-install') {
        const updated = await bindings.api.installSkill(tool.id, modal.agent);
        updateActivationState(updated);
        confirmModal = null;
        if (updated.state === 'conflict') {
          onToast(updated.message || 'Destino já existe; nada foi sobrescrito.', 'error');
        } else {
          onToast(`Skill instalada no ${agentName(modal.agent)}.`, 'success');
        }
      } else if (modal.kind === 'skill-remove') {
        const updated = await bindings.api.removeSkill(tool.id, modal.agent);
        updateActivationState(updated);
        confirmModal = null;
        onToast(`Skill removida do ${agentName(modal.agent)}.`, 'success');
      } else if (modal.kind === 'skill-copy') {
        const destination = await bindings.api.copySkill(tool.id, modal.targetDir);
        confirmModal = null;
        onToast(`Skill copiada para ${destination}.`, 'success');
      } else if (modal.kind === 'remove-tool') {
        if (deactivateOnRemove && activeIntegrations.length > 0) {
          for (const item of activeIntegrations) {
            if (item.kind === 'mcp') {
              await bindings.api.removeMcpConfig(tool.id, item.agent);
            } else {
              await bindings.api.removeSkill(tool.id, item.agent);
            }
          }
        }
        await bindings.api.removeTool(tool.id);
        deactivateOnRemove = false;
        confirmModal = null;
        onToolRemoved();
      }
    } catch (error) {
      const msg = errorMessage(error);
      runError = msg;
      onToast(msg, 'error');
    } finally {
      actionBusy = false;
      runBusy = false;
    }
  }

  function updateActivationState(updated: ActivationStatus): void {
    const exists = activationList.some(
      (item) => item.agent === updated.agent && item.kind === updated.kind,
    );
    activationList = exists
      ? activationList.map((item) =>
          item.agent === updated.agent && item.kind === updated.kind ? updated : item,
        )
      : [...activationList, updated];
  }

  async function stopRun(): Promise<void> {
    if (!run) return;
    runBusy = true;
    try {
      run = await bindings.api.stopRun(run.id);
    } catch (error) {
      runError = errorMessage(error);
      onToast(`Não foi possível parar a execução: ${runError}`, 'error');
    } finally {
      runBusy = false;
    }
  }

  function cancelConfirm(): void {
    if (actionBusy) return;
    confirmModal = null;
    runError = '';
  }

  function handleWindowClick(event: MouseEvent): void {
    if (!menuOpen || !menuContainer) return;
    if (event.target instanceof Node && !menuContainer.contains(event.target)) {
      menuOpen = false;
    }
  }

  function handleWindowKeydown(event: KeyboardEvent): void {
    if (menuOpen && event.key === 'Escape') {
      menuOpen = false;
    }
  }

  function activationLabel(state: ActivationStatus['state'] | undefined): string {
    const labels: Record<ActivationStatus['state'], string> = {
      active: 'Ativa',
      inactive: 'Inativa',
      modified: 'Modificada',
      conflict: 'Conflito',
      error: 'Erro',
    };
    return state ? labels[state] : 'Inativa';
  }

  async function toggleFavorite(): Promise<void> {
    favoriteBusy = true;
    try {
      const view = await bindings.api.updateToolMeta(tool.id, { favorite: !orgEntry.favorite });
      onOrgChange(view);
    } catch (error) {
      onToast(`Não foi possível alterar o favorito: ${errorMessage(error)}`, 'error');
    } finally {
      favoriteBusy = false;
    }
  }

  async function runShortcut(kind: 'folder' | 'editor' | 'terminal'): Promise<void> {
    shortcutBusy = kind;
    try {
      if (kind === 'folder') await bindings.api.openToolFolder(tool.id);
      else if (kind === 'editor') await bindings.api.openToolEditor(tool.id);
      else await bindings.api.openToolTerminal(tool.id);
    } catch (error) {
      const msg = errorMessage(error);
      if ((kind === 'editor' || kind === 'terminal') && /atalho não configurado/i.test(msg)) {
        onToast(`${msg} Use um preset em 1 clique em Preferências.`, 'info');
      } else {
        onToast(msg, 'error');
      }
    } finally {
      shortcutBusy = '';
    }
  }

  async function relocateToolFolder(): Promise<void> {
    if (relocateBusy) return;
    try {
      const picked = await bindings.api.pickFolder();
      if (!picked) return;
      relocateBusy = true;
      await bindings.api.relocateTool(tool.id, picked);
      onToolUpdated();
      void loadDoc();
      void loadActivations();
    } catch (error) {
      onToast(`Não foi possível relocalizar: ${errorMessage(error)}`, 'error');
    } finally {
      relocateBusy = false;
    }
  }

  function selectTab(tab: DetailTab): void {
    activeTab = tab;
    if (tab === 'logs' && hasExecutableAction) void loadLatestRun();
  }

  function navigateTabs(event: KeyboardEvent): void {
    if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
    const tabButtons = [
      ...(event.currentTarget as HTMLElement).parentElement!.querySelectorAll<HTMLButtonElement>(
        '[role="tab"]',
      ),
    ];
    const currentIndex = tabButtons.indexOf(event.currentTarget as HTMLButtonElement);
    const nextIndex =
      event.key === 'Home'
        ? 0
        : event.key === 'End'
          ? tabButtons.length - 1
          : (currentIndex + (event.key === 'ArrowRight' ? 1 : -1) + tabButtons.length) %
            tabButtons.length;
    event.preventDefault();
    tabButtons[nextIndex]?.focus();
    tabButtons[nextIndex]?.click();
  }

  function confirmTitle(modal: ConfirmModal): string {
    switch (modal.kind) {
      case 'run':
        return `Confirmar execução · ${modal.label}`;
      case 'mcp-apply':
        return `Aplicar MCP no ${agentName(modal.agent)}`;
      case 'mcp-remove':
        return `Remover MCP do ${agentName(modal.agent)}`;
      case 'skill-install':
        return `Instalar skill no ${agentName(modal.agent)}`;
      case 'skill-remove':
        return `Remover skill do ${agentName(modal.agent)}`;
      case 'skill-copy':
        return 'Copiar skill para pasta';
      case 'remove-tool':
        return 'Remover do catálogo';
    }
  }
</script>

<svelte:window onclick={handleWindowClick} onkeydown={handleWindowKeydown} />

<div class="detail">
  <div class="detail-top">
    <button class="back-button" type="button" onclick={onBack}>
      <ArrowLeft size={16} aria-hidden="true" /> Voltar ao catálogo
    </button>
  </div>

  <header class="tool-header">
    <div class="header-layout">
      <div class="tool-heading">
        <span class="tool-mark" aria-hidden="true">{tool.name.slice(0, 1).toLocaleUpperCase()}</span>
        <div class="tool-heading-copy">
          <div class="tool-id-row">
            <p class="tool-id">{tool.id}</p>
            <button
              class="copy-chip"
              type="button"
              aria-label="Copiar ID"
              onclick={() => void copyQuick('id', tool.id)}
            >
              {#if copiedQuick === 'id'}
                <Check size={11} aria-hidden="true" /> ID copiado
              {:else}
                <Copy size={11} aria-hidden="true" /> Copiar ID
              {/if}
            </button>
          </div>
          <h2>{tool.name} {#if tool.version}<span>v{tool.version}</span>{/if}</h2>
          <div class="badges" aria-label="Tipo e status">
            <span class="badge type-badge">{toolTypeLabels[tool.type]}</span>
            <span class="badge status-badge" data-status={orgEntry.status}>{toolStatusLabels[orgEntry.status]}</span>
            {#if tool.users.includes('human')}<span class="badge user-badge">Humano</span>{/if}
            {#if tool.users.includes('agent')}<span class="badge user-badge">Agente</span>{/if}
          </div>
          {#if tool.description}<p class="tool-description">{tool.description}</p>{/if}
          <div class="tool-env">
            <p class="tool-path" title="Pasta da ferramenta">
              <code>{tool.dir}</code>
              <button
                class="copy-chip"
                type="button"
                aria-label="Copiar caminho da pasta"
                onclick={() => void copyQuick('dir', tool.dir)}
              >
                {#if copiedQuick === 'dir'}
                  <Check size={11} aria-hidden="true" /> Pasta copiada
                {:else}
                  <Copy size={11} aria-hidden="true" /> Copiar pasta
                {/if}
              </button>
            </p>
            <div class="env-shortcuts" role="group" aria-label="Atalhos da pasta">
              <button class="env-action" type="button" disabled={shortcutBusy === 'folder'} onclick={() => void runShortcut('folder')}>
                <FolderOpen size={13} aria-hidden="true" /> Abrir pasta
              </button>
              <button class="env-action" type="button" disabled={shortcutBusy === 'editor'} onclick={() => void runShortcut('editor')}>
                <ExternalLink size={13} aria-hidden="true" /> Abrir no editor
              </button>
              <button class="env-action" type="button" disabled={shortcutBusy === 'terminal'} onclick={() => void runShortcut('terminal')}>
                <SquareTerminal size={13} aria-hidden="true" /> Abrir terminal
              </button>
              {#if safeExternalLink}
                <a class="tool-link" href={safeExternalLink} target="_blank" rel="noopener noreferrer">
                  <Globe size={12} aria-hidden="true" /> {safeExternalLink}
                </a>
              {/if}
            </div>
          </div>
        </div>
      </div>

      <div class="header-actions">
        {#if primaryActionKind === 'run'}
          <button
            class="button primary"
            type="button"
            disabled={runBusy || run?.status === 'running'}
            onclick={() => requestRunAction('run')}
          >
            <Play size={15} aria-hidden="true" />
            {tool.actions.run?.label || 'Rodar'}
          </button>
        {:else if primaryActionKind === 'open'}
          <button
            class="button primary"
            type="button"
            disabled={actionBusy}
            onclick={() => void triggerOpenAction()}
          >
            <ExternalLink size={15} aria-hidden="true" />
            {tool.actions.open?.label || 'Abrir'}
          </button>
        {:else if primaryActionKind === 'install'}
          <button
            class="button primary"
            type="button"
            disabled={runBusy || run?.status === 'running'}
            onclick={() => requestRunAction('install')}
          >
            <Download size={15} aria-hidden="true" />
            {tool.actions.install?.label || 'Instalar'}
          </button>
        {/if}

        {#if run?.status === 'running'}
          <button class="button secondary" type="button" onclick={stopRun} disabled={runBusy}>
            <Square size={14} aria-hidden="true" /> Parar
          </button>
        {/if}

        <button
          class="icon-action"
          type="button"
          aria-label={orgEntry.favorite ? 'Remover dos favoritos' : 'Adicionar aos favoritos'}
          aria-pressed={orgEntry.favorite}
          title={orgEntry.favorite ? 'Remover dos favoritos' : 'Adicionar aos favoritos'}
          disabled={favoriteBusy}
          onclick={toggleFavorite}
        ><Star size={15} fill={orgEntry.favorite ? 'currentColor' : 'none'} /></button>

        <div class="menu-wrapper" bind:this={menuContainer}>
          <button
            class="icon-action"
            type="button"
            aria-label="Mais opções"
            aria-haspopup="menu"
            aria-expanded={menuOpen}
            onclick={() => (menuOpen = !menuOpen)}
          ><MoreHorizontal size={16} aria-hidden="true" /></button>

          {#if menuOpen}
            <div class="options-menu" role="menu" aria-label="Opções da ferramenta">
              {#if tool.source === 'external'}
                <button
                  type="button"
                  role="menuitem"
                  class="menu-item"
                  onclick={() => {
                    menuOpen = false;
                    editCardOpen = true;
                  }}
                >
                  <Pencil size={14} aria-hidden="true" /> Editar ficha
                </button>
              {/if}
              <button
                type="button"
                role="menuitem"
                class="menu-item"
                onclick={() => {
                  menuOpen = false;
                  void copyCardJson();
                }}
              >
                <Copy size={14} aria-hidden="true" /> Copiar jys.json
              </button>
              <button
                type="button"
                role="menuitem"
                class="menu-item menu-item-remove"
                onclick={() => {
                  menuOpen = false;
                  deactivateOnRemove = false;
                  confirmModal = { kind: 'remove-tool' };
                }}
              >
                <Trash2 size={14} aria-hidden="true" /> Remover do catálogo
              </button>
            </div>
          {/if}
        </div>
      </div>
    </div>

    {#if !tool.pathExists}
      <div class="archived-notice missing-notice" role="alert">
        <span>
          <TriangleAlert size={14} aria-hidden="true" /> Pasta não encontrada no disco: <code>{tool.dir}</code>. A ficha continua preservada no catálogo.
        </span>
        <button
          class="small-button"
          type="button"
          disabled={relocateBusy}
          onclick={() => void relocateToolFolder()}
        >
          <FolderSync size={12} aria-hidden="true" />
          {relocateBusy ? 'Relocalizando…' : 'Relocalizar pasta…'}
        </button>
      </div>
    {/if}
    {#if isArchived}
      <p class="archived-notice" role="note">
        Ferramenta arquivada: oculta do catálogo por padrão. Ela continua acessível por este detalhe.
      </p>
    {/if}
  </header>

  <div class="tabs" role="tablist" aria-label="Detalhes da ferramenta">
    {#each tabs as tab (tab.id)}
      <button
        type="button"
        role="tab"
        aria-selected={activeTab === tab.id}
        tabindex={activeTab === tab.id ? 0 : -1}
        class={activeTab === tab.id ? 'active' : ''}
        onkeydown={navigateTabs}
        onclick={() => selectTab(tab.id)}
      >{tab.label}</button>
    {/each}
  </div>

  <section class="tab-panel" role="tabpanel" tabindex="0" aria-live="polite">
    {#if activeTab === 'overview'}
      <div class="overview-grid">
        {#if hasOpenAction || hasRunAction}
          <article class="action-card">
            <div class="action-head">
              <div>
                <h3>Ações rápidas</h3>
                <p class="muted">Comandos são executados diretamente sem shell, sempre após confirmação.</p>
              </div>
              {#if run}
                <span class="run-status" data-status={run.status}><i></i>{runStatusLabel(run.status)}</span>
              {/if}
            </div>
            <div class="action-buttons">
              {#if hasOpenAction}
                <button
                  class="button secondary"
                  type="button"
                  disabled={actionBusy}
                  onclick={() => void triggerOpenAction()}
                >
                  <ExternalLink size={15} aria-hidden="true" />
                  {tool.actions.open?.label || 'Abrir'}
                </button>
              {/if}
              {#if hasRunAction}
                <button
                  class="button secondary"
                  type="button"
                  disabled={runBusy || run?.status === 'running'}
                  onclick={() => requestRunAction('run')}
                >
                  <Play size={15} aria-hidden="true" />
                  {tool.actions.run?.label || 'Rodar'}
                </button>
                {#if run?.status === 'running'}
                  <button class="button secondary" type="button" onclick={stopRun} disabled={runBusy}>
                    <Square size={14} aria-hidden="true" /> Parar
                  </button>
                {/if}
              {/if}
            </div>
            {#if tool.actions.run?.command?.length}
              <p class="command-preview"><code>{formatArgv(tool.actions.run.command)}</code></p>
            {/if}
          </article>
        {/if}

        {#if hasInstallAction}
          <article class="action-card">
            <div class="action-head">
              <div>
                <h3>Instalação</h3>
                <p class="muted">Instruções e comando opcional declarados na ficha.</p>
              </div>
              {#if tool.actions.install?.command?.length}
                <button
                  class="button secondary"
                  type="button"
                  disabled={runBusy || run?.status === 'running'}
                  onclick={() => requestRunAction('install')}
                >
                  <Download size={15} aria-hidden="true" />
                  {tool.actions.install?.label || 'Instalar'}
                </button>
              {/if}
            </div>
            {#if installHtml}
              <div class="inline-markdown">{@html installHtml}</div>
            {/if}
            {#if tool.actions.install?.command?.length}
              <p class="command-preview"><code>{formatArgv(tool.actions.install.command)}</code></p>
            {/if}
          </article>
        {/if}

        {#if (hasMcpAction || hasSkillAction) && integrationWorkspace}
          <div class="workspace-strip" aria-label="Projeto de destino das integrações">
            <div class="workspace-strip-copy">
              <span class="workspace-strip-label">
                Projeto de destino ({integrationWorkspace.isCustom ? 'personalizado' : 'padrão'})
              </span>
              <code>{integrationWorkspace.current}</code>
            </div>
            <div class="workspace-strip-actions">
              <button
                class="small-button"
                type="button"
                disabled={workspaceBusy}
                onclick={() => void pickIntegrationWorkspace()}
              >
                <FolderOpen size={12} aria-hidden="true" /> Trocar projeto…
              </button>
              {#if integrationWorkspace.isCustom}
                <button
                  class="small-button"
                  type="button"
                  disabled={workspaceBusy}
                  onclick={() => void changeIntegrationWorkspace(null)}
                >
                  <RotateCcw size={12} aria-hidden="true" /> Padrão
                </button>
              {/if}
            </div>
          </div>
        {/if}

        {#if hasMcpAction}
          <article class="action-card">
            <div class="action-head">
              <div>
                <h3>Servidor MCP</h3>
                <p class="muted">Copie o trecho ou aplique no agente com merge seguro (preserva comentários e chaves existentes).</p>
              </div>
              {#if activationLoading}<LoaderCircle size={16} class="spin" aria-label="Carregando integrações" />{/if}
            </div>
            {#if mcpHtml}
              <div class="inline-markdown">{@html mcpHtml}</div>
            {/if}
            {#if mcpSnippet}
              <div class="snippet-block">
                <div class="snippet-bar">
                  <span>Configuração JSON</span>
                  <button class="small-button" type="button" onclick={copyMcpConfig}>
                    {#if copiedMcp}<Check size={13} /> Copiado{:else}<Copy size={13} /> Copiar configuração{/if}
                  </button>
                </div>
                <pre><code>{mcpSnippet}</code></pre>
              </div>
              <div class="agent-actions">
                {#each mcpAgentRows as { agent, status, unavailable } (agent)}
                  <div class="agent-row" data-state={status?.state ?? 'inactive'}>
                    <div>
                      <strong>{agentName(agent)}</strong>
                      {#if unavailable}
                        <span class="state-pill"><i></i>Indisponível</span>
                      {:else}
                        <span class="state-pill" data-state={status?.state ?? 'inactive'}>
                          <i></i>{activationLabel(status?.state)}
                        </span>
                      {/if}
                      {#if status?.targetPath}<p class="agent-path">{status.targetPath}</p>{/if}
                      {#if status?.message}<p class="agent-message">{status.message}</p>{/if}
                    </div>
                    {#if !unavailable}
                      <button
                        class="button secondary"
                        type="button"
                        disabled={actionBusy || status?.state === 'conflict' || status?.state === 'modified'}
                        onclick={() => requestMcpAction(agent)}
                      >
                        {status?.state === 'active'
                          ? `Remover do ${agentName(agent)}`
                          : `Aplicar no ${agentName(agent)}`}
                      </button>
                    {/if}
                  </div>
                {/each}
              </div>
            {/if}
          </article>
        {/if}

        {#if hasSkillAction}
          <article class="action-card">
            <div class="action-head">
              <div>
                <h3>Skill para agentes</h3>
                <p class="muted">Instale via link ou copie a pasta da skill sem sobrescrever nada existente.</p>
              </div>
              {#if activationLoading}<LoaderCircle size={16} class="spin" aria-label="Carregando integrações" />{/if}
            </div>
            {#if skillHtml}
              <div class="inline-markdown">{@html skillHtml}</div>
            {/if}
            <div class="agent-actions">
              {#each skillAgentRows as { agent, status } (agent)}
                <div class="agent-row" data-state={status?.state ?? 'inactive'}>
                  <div>
                    <strong>{agentName(agent)}</strong>
                    <span class="state-pill" data-state={status?.state ?? 'inactive'}>
                      <i></i>{activationLabel(status?.state)}
                    </span>
                    {#if status?.targetPath}<p class="agent-path">{status.targetPath}</p>{/if}
                    {#if status?.message}<p class="agent-message">{status.message}</p>{/if}
                  </div>
                  <div class="agent-row-buttons">
                    <button
                      class="button secondary"
                      type="button"
                      disabled={actionBusy || status?.state === 'conflict'}
                      onclick={() => requestSkillInstall(agent)}
                    >
                      <Link2 size={14} aria-hidden="true" />
                      {status?.state === 'active'
                        ? `Remover do ${agentName(agent)}`
                        : `Instalar no ${agentName(agent)} (link)`}
                    </button>
                    <button
                      class="button secondary"
                      type="button"
                      disabled={actionBusy}
                      onclick={() => void requestSkillCopy(agent)}
                    >
                      <Copy size={14} aria-hidden="true" /> Copiar para {agentName(agent)}
                    </button>
                  </div>
                </div>
              {/each}
            </div>
            <div class="action-buttons" style="margin-top: 12px;">
              <button class="button secondary" type="button" disabled={actionBusy} onclick={() => void requestSkillCopy()}>
                <FolderOpen size={14} aria-hidden="true" /> Copiar para pasta…
              </button>
            </div>
          </article>
        {/if}

        {#if notesHtml}
          <article class="action-card">
            <h3>Notas da ficha</h3>
            <div class="inline-markdown">{@html notesHtml}</div>
          </article>
        {/if}

        {#if !hasAnyAction && !notesHtml}
          <article class="action-card empty-actions">
            <h3>Sem ações declaradas</h3>
            <p class="muted">
              Esta ficha não declara ações de abrir, rodar, instalar, MCP ou skill. Você ainda pode consultar a Documentação, usar os atalhos de pasta/editor/terminal ou organizar notas na aba Organização.
            </p>
          </article>
        {/if}
      </div>
    {:else if activeTab === 'docs'}
      <div class="doc-panel">
        {#if docLoading}
          <div class="loading"><LoaderCircle size={18} class="spin" /> Carregando documentação…</div>
        {:else if docError}
          <div class="inline-error" role="alert"><CircleAlert size={17} />{docError}<button type="button" onclick={loadDoc}>Tentar novamente</button></div>
        {:else if docSource === 'none' || !docHtml.trim()}
          <article class="action-card empty-actions" aria-label="Documentação vazia">
            <h3>Sem documentação disponível</h3>
            <p class="muted">
              Esta ferramenta não possui <code>README.md</code>, <code>SKILL.md</code> nem notas na ficha.
            </p>
          </article>
        {:else}
          <div class="doc-source">
            <span>Fonte: {docSource === 'readme' ? 'README.md' : docSource === 'skill' ? 'SKILL.md' : 'Notas da ficha'}</span>
          </div>
          <article class="markdown" aria-label="Documentação da ferramenta">{@html docHtml}</article>
        {/if}
      </div>
    {:else if activeTab === 'org'}
      <ToolOrganization
        {tool}
        entry={orgEntry}
        organization={orgView}
        {tools}
        {bindings}
        {onOpenTool}
        {onToast}
        {onOrgChange}
      />
    {:else if activeTab === 'logs'}
      <ToolLogsPanel
        {run}
        {runs}
        {logs}
        {runError}
        {runBusy}
        {hasRunAction}
        runLabel={tool.actions.run?.label || 'Rodar'}
        onRun={() => requestRunAction('run')}
        onStop={stopRun}
        onSelectRun={selectHistoryRun}
        {onToast}
      />
    {/if}
  </section>
</div>

{#if editCardOpen}
  <AddToolDialog
    {bindings}
    editingTool={tool}
    onClose={() => (editCardOpen = false)}
    onSaved={() => {
      editCardOpen = false;
      onToolUpdated();
      void loadDoc();
      void loadActivations();
    }}
  />
{/if}

{#if confirmModal}
  <ModalFrame title={confirmTitle(confirmModal)} closeDisabled={actionBusy} onClose={cancelConfirm}>
    <div class="confirm-content">
      {#if confirmModal.kind === 'run'}
        <p class="confirm-lead">Confirme o comando e o diretório de trabalho antes de executar:</p>
        <div class="confirm-info"><span>Executável</span><code>{confirmModal.command[0]}</code></div>
        <div class="args-editor">
          <div class="args-editor-head">
            <label for="confirm-args-input">Argumentos (opcional)</label>
            {#if runArgsText.trim() !== confirmModal.defaultArgsText.trim()}
              <button
                type="button"
                class="restore-btn"
                disabled={actionBusy}
                onclick={() => (runArgsText = confirmModal?.kind === 'run' ? confirmModal.defaultArgsText : '')}
              >
                <RotateCcw size={12} aria-hidden="true" /> Restaurar padrão
              </button>
            {/if}
          </div>
          <input
            id="confirm-args-input"
            type="text"
            bind:value={runArgsText}
            aria-label="Argumentos do comando"
            placeholder="Sem argumentos adicionais"
          />
          {#if recentArgPresets.length > 0}
            <div class="recent-args" aria-label="Últimos argumentos usados">
              <span class="recent-args-label">Recentes:</span>
              {#each recentArgPresets as preset (preset)}
                <button
                  type="button"
                  class="recent-arg-chip"
                  disabled={actionBusy}
                  onclick={() => (runArgsText = preset)}
                ><code>{preset}</code></button>
              {/each}
            </div>
          {/if}
        </div>
        <div class="confirm-info"><span>Comando</span><code>{resolvedRunPreview}</code></div>
        <div class="confirm-info"><span>Diretório</span><code>{confirmModal.cwd}</code></div>
        <p class="confirm-note">O comando será executado diretamente, sem uso de shell.</p>
      {:else if confirmModal.kind === 'mcp-apply'}
        <p class="confirm-lead">Esta ação vai adicionar a entrada MCP com merge seguro, preservando chaves e comentários existentes.</p>
        <div class="confirm-info"><span>Arquivo alvo</span><code>{confirmModal.targetPath}</code></div>
        <div class="confirm-info"><span>Chave</span><code>{confirmModal.entryKey}</code></div>
        {#if confirmModal.snippet}
          <pre class="confirm-pre"><code>{confirmModal.snippet}</code></pre>
        {/if}
      {:else if confirmModal.kind === 'mcp-remove'}
        <p class="confirm-lead">Remover a entrada MCP criada pelo JysNexus?</p>
        <div class="confirm-info"><span>Arquivo alvo</span><code>{confirmModal.targetPath}</code></div>
        <div class="confirm-info"><span>Chave</span><code>{confirmModal.entryKey}</code></div>
      {:else if confirmModal.kind === 'skill-install'}
        <p class="confirm-lead">Criar link da pasta desta skill para o {agentName(confirmModal.agent)}?</p>
        <div class="confirm-info"><span>Destino</span><code>{confirmModal.targetPath}</code></div>
        <p class="confirm-note">Se já existir uma entrada no destino, nada será sobrescrito.</p>
      {:else if confirmModal.kind === 'skill-remove'}
        <p class="confirm-lead">Remover o link da skill criado pelo JysNexus?</p>
        <div class="confirm-info"><span>Destino</span><code>{confirmModal.targetPath}</code></div>
      {:else if confirmModal.kind === 'skill-copy'}
        <p class="confirm-lead">Copiar os arquivos desta skill para o destino abaixo?</p>
        <div class="confirm-info"><span>Pasta de destino</span><code>{confirmModal.targetDir}</code></div>
        <p class="confirm-note">Se a pasta da skill já existir no destino, nada será sobrescrito.</p>
      {:else if confirmModal.kind === 'remove-tool'}
        <p class="confirm-lead">Remover <strong>{tool.name}</strong> do catálogo do JysNexus?</p>
        <p class="confirm-note">Esta ação remove apenas o registro no catálogo. A pasta <code>{tool.dir}</code> no disco não será apagada.</p>
        {#if activeIntegrations.length > 0}
          <div class="remove-integrations-warning">
            <p>
              <TriangleAlert size={14} aria-hidden="true" />
              Esta ferramenta possui <strong>{activeIntegrations.length}</strong>
              {activeIntegrations.length === 1 ? ' integração ativa' : ' integrações ativas'} neste projeto.
            </p>
            <label class="remove-integrations-check">
              <input type="checkbox" bind:checked={deactivateOnRemove} disabled={actionBusy} />
              <span>Desativar integrações ativas antes de remover do catálogo</span>
            </label>
          </div>
        {/if}
      {/if}

      {#if runError}<p class="run-error" role="alert">{runError}</p>{/if}

      <footer class="form-actions">
        <button type="button" class="button secondary" onclick={cancelConfirm} disabled={actionBusy}>Cancelar</button>
        <button
          type="button"
          class={confirmModal.kind === 'remove-tool' ? 'button danger' : 'button primary'}
          onclick={executeConfirmed}
          disabled={actionBusy}
        >
          {#if actionBusy}Aguarde…{:else if confirmModal.kind === 'remove-tool'}Confirmar remoção{:else}Confirmar{/if}
        </button>
      </footer>
    </div>
  </ModalFrame>
{/if}

<style>
  .detail { width: min(100%, 1200px); margin: 0 auto; padding: clamp(18px, 3vw, 30px) clamp(18px, 4vw, 48px) 52px; }
  .detail-top { display: none; margin-bottom: 12px; }
  .back-button { display: inline-flex; align-items: center; gap: 7px; min-height: 32px; padding: 4px 8px 4px 0; border: 0; background: none; color: var(--color-text-muted); font-size: 12px; }
  .back-button:hover { color: var(--color-text); }
  .tool-header { padding: clamp(18px, 3vw, 26px); border: 1px solid var(--color-border); border-radius: 16px; background: radial-gradient(600px 200px at 100% 0, rgba(139,92,246,.07), transparent 70%), var(--color-surface); }
  .header-layout { display: flex; align-items: flex-start; justify-content: space-between; gap: 20px; }
  .tool-heading { display: flex; align-items: flex-start; gap: 16px; min-width: 0; flex: 1; }
  .tool-heading-copy { min-width: 0; flex: 1; }
  .tool-mark { display: grid; place-items: center; width: 54px; height: 54px; flex: 0 0 auto; border: 1px solid rgba(167,139,250,.18); border-radius: 14px; background: linear-gradient(145deg, rgba(139,92,246,.2), rgba(96,165,250,.08)); color: var(--color-accent-hover); font-size: 22px; font-weight: 700; }
  .tool-id-row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .tool-id { color: var(--color-text-muted); font: 11px var(--font-mono); letter-spacing: .01em; }
  .copy-chip { display: inline-flex; align-items: center; gap: 4px; padding: 2px 7px; border: 1px solid var(--color-border); border-radius: var(--radius-full); background: var(--color-bg-elevated); color: var(--color-text-muted); font-size: 11px; }
  .copy-chip:hover { border-color: var(--color-border-strong); color: var(--color-text); }
  h2 { margin-top: 3px; font-size: clamp(22px, 3vw, 27px); letter-spacing: -.035em; }
  h2 > span { color: var(--color-text-muted); font-size: 12px; font-weight: 400; margin-left: 6px; }
  .badges { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin-top: 8px; }
  .badge { padding: 3px 9px; border: 1px solid var(--color-border); border-radius: var(--radius-full); color: var(--color-text-muted); font-size: 11px; }
  .type-badge { border-color: rgba(139,92,246,.32); background: var(--color-accent-soft); color: var(--color-accent-hover); font-weight: 600; }
  .user-badge { border-color: transparent; padding-left: 2px; padding-right: 2px; color: var(--color-text-muted); }
  .status-badge[data-status='development'], .status-badge[data-status='idea'] { color: var(--color-info); border-color: rgba(96,165,250,.28); background: var(--color-info-soft); }
  .status-badge[data-status='ready'] { border-color: rgba(52,211,153,.28); background: var(--color-success-soft); color: var(--color-success); }
  .status-badge[data-status='archived'] { border-color: rgba(251,191,36,.28); background: var(--color-warning-soft); color: var(--color-warning); }
  .tool-description { max-width: 68ch; margin-top: 10px; color: var(--color-text-muted); font-size: 13px; line-height: 1.55; }
  .tool-env { display: flex; flex-direction: column; gap: 8px; margin-top: 12px; }
  .tool-path { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .tool-path code { padding: 3px 7px; border-radius: 6px; background: var(--color-bg-elevated); color: var(--color-text-muted); font: 11px var(--font-mono); overflow-wrap: anywhere; }
  .env-shortcuts { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; }
  .env-action { display: inline-flex; align-items: center; gap: 5px; min-height: 28px; padding: 2px 6px; border: 0; border-radius: 6px; background: none; color: var(--color-text-muted); font-size: 11px; transition: background var(--transition-fast), color var(--transition-fast); }
  .env-action:hover { background: var(--color-surface-2); color: var(--color-text); }
  .env-action:disabled { opacity: .45; cursor: not-allowed; }
  .tool-link { display: inline-flex; align-items: center; gap: 5px; color: var(--color-accent-hover); font-size: 11px; text-decoration: none; overflow-wrap: anywhere; }
  .tool-link:hover { text-decoration: underline; }
  .header-actions { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 8px; flex: 0 0 auto; }
  .icon-action { display: inline-flex; align-items: center; justify-content: center; width: 36px; height: 36px; border: 1px solid var(--color-border); border-radius: 9px; background: var(--color-surface-2); color: var(--color-text-muted); transition: border-color var(--transition-fast), background var(--transition-fast), color var(--transition-fast); }
  .icon-action:hover { border-color: rgba(167,139,250,.45); background: var(--color-surface-3); color: var(--color-text); }
  .icon-action:disabled { opacity: .45; cursor: not-allowed; }
  .icon-action[aria-pressed='true'] { color: var(--color-accent-hover); border-color: rgba(139,92,246,.4); background: var(--color-accent-soft); }
  .menu-wrapper { position: relative; }
  .options-menu { position: absolute; top: calc(100% + 6px); right: 0; z-index: 30; min-width: 196px; padding: 5px; border: 1px solid var(--color-border-strong); border-radius: 10px; background: var(--color-surface-2); box-shadow: var(--shadow-md); display: grid; gap: 2px; }
  .menu-item { display: flex; align-items: center; gap: 8px; width: 100%; min-height: 34px; padding: 0 10px; border: 0; border-radius: 7px; background: none; color: var(--color-text); font-size: 12px; text-align: left; }
  .menu-item:hover { background: var(--color-surface-3); }
  .menu-item-remove { color: var(--color-text-muted); }
  .menu-item-remove:hover { background: var(--color-danger-soft); color: var(--color-danger); }
  .archived-notice { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 12px; margin: 14px 0 0 70px; padding: 10px 12px; border-radius: 9px; background: var(--color-warning-soft); color: var(--color-warning); font-size: 12px; }
  .missing-notice > span { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 7px; }
  .archived-notice code { font: 11px var(--font-mono); }
  .tabs { display: flex; gap: 5px; margin-top: 20px; border-bottom: 1px solid var(--color-border); overflow-x: auto; scrollbar-width: none; }
  .tabs::-webkit-scrollbar { display: none; }
  .tabs button { position: relative; min-height: 44px; flex: 0 0 auto; padding: 10px 16px; border: 0; border-radius: 9px 9px 0 0; background: none; color: var(--color-text-muted); font-size: 12px; font-weight: 500; }
  .tabs button:hover { background: rgba(30,34,48,.62); color: var(--color-text); }
  .tabs button.active { color: var(--color-accent-hover); }
  .tabs button.active::after { position: absolute; right: 10px; bottom: -1px; left: 10px; height: 2px; border-radius: 2px 2px 0 0; background: var(--color-accent); content: ''; }
  .tab-panel { min-height: 360px; padding-top: 20px; }
  .overview-grid { display: grid; gap: 16px; }
  .workspace-strip { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; padding: 10px 14px; border: 1px solid var(--color-border); border-radius: 10px; background: var(--color-bg-elevated); }
  .workspace-strip-copy { display: grid; gap: 2px; min-width: 0; flex: 1; }
  .workspace-strip-label { color: var(--color-text-muted); font-size: 11px; font-weight: 600; }
  .workspace-strip-copy code { color: var(--color-text); font: 11px var(--font-mono); overflow-wrap: anywhere; }
  .workspace-strip-actions { display: flex; flex-wrap: wrap; gap: 6px; }
  .remove-integrations-warning { display: grid; gap: 8px; padding: 10px 12px; border: 1px solid rgba(251,191,36,.3); border-radius: 9px; background: var(--color-warning-soft); color: var(--color-warning); font-size: 12px; }
  .remove-integrations-warning p { display: flex; align-items: center; gap: 6px; margin: 0; }
  .remove-integrations-check { display: flex; align-items: center; gap: 7px; color: var(--color-text); cursor: pointer; }
  .recent-args { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin-top: 6px; }
  .recent-args-label { color: var(--color-text-muted); font-size: 11px; }
  .recent-arg-chip { max-width: 100%; padding: 2px 8px; border: 1px solid var(--color-border); border-radius: var(--radius-full); background: var(--color-surface); color: var(--color-text-muted); font-size: 11px; }
  .recent-arg-chip:hover:not(:disabled) { border-color: rgba(167,139,250,.45); background: var(--color-accent-soft); color: var(--color-text); }
  .recent-arg-chip code { font: 11px var(--font-mono); overflow-wrap: anywhere; }
  .action-card { padding: clamp(16px, 2.5vw, 24px); border: 1px solid var(--color-border); border-radius: 14px; background: var(--color-surface); }
  .action-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 15px; }
  h3 { font-size: 16px; letter-spacing: -.01em; }
  .muted { margin-top: 3px; color: var(--color-text-muted); font-size: 12px; line-height: 1.55; }
  .action-buttons { display: flex; flex-wrap: wrap; gap: 9px; margin-top: 14px; }
  .command-preview { margin-top: 11px; padding: 9px 11px; border-radius: 8px; background: #0b0d12; font: 11px var(--font-mono); color: var(--color-text-muted); overflow-x: auto; }
  .inline-markdown { margin-top: 12px; color: var(--color-text-muted); font-size: 13px; line-height: 1.65; }
  .inline-markdown :global(p) { margin: 6px 0; max-width: 68ch; }
  .inline-markdown :global(code) { padding: 2px 4px; border-radius: 4px; background: var(--color-surface-2); font: 11px var(--font-mono); }
  .inline-markdown :global(pre) { overflow: auto; padding: 11px; border-radius: 8px; background: #0b0d12; }
  .inline-markdown :global(pre code) { padding: 0; background: none; }
  .inline-markdown :global(a) { color: var(--color-accent-hover); }
  .snippet-block { margin-top: 14px; border-radius: 10px; overflow: hidden; background: #0b0d12; }
  .snippet-bar { display: flex; align-items: center; justify-content: space-between; padding: 8px 12px; background: var(--color-bg-elevated); font-size: 11px; color: var(--color-text-muted); }
  .snippet-block pre { margin: 0; padding: 12px; overflow: auto; font: 11px/1.55 var(--font-mono); color: var(--color-stdout); }
  .small-button { display: inline-flex; align-items: center; gap: 6px; padding: 5px 9px; border: 1px solid var(--color-border); border-radius: 6px; background: var(--color-surface-2); color: var(--color-text); font-size: 11px; }
  .small-button:hover { border-color: rgba(167,139,250,.45); background: var(--color-surface-3); }
  .agent-actions { display: grid; gap: 8px; margin-top: 14px; }
  .agent-row { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 12px; padding: 13px 15px; border-radius: 10px; background: var(--color-bg-elevated); }
  .agent-row strong { margin-right: 8px; font-size: 13px; }
  .agent-path { margin-top: 4px; color: var(--color-text-muted); font: 11px var(--font-mono); overflow-wrap: anywhere; }
  .agent-message { margin-top: 4px; color: var(--color-text-muted); font-size: 11px; }
  .agent-row[data-state='modified'] .agent-message { color: var(--color-warning); }
  .agent-row[data-state='conflict'] .agent-message, .agent-row[data-state='error'] .agent-message { color: var(--color-danger); }
  .agent-row-buttons { display: flex; flex-wrap: wrap; gap: 8px; }
  .run-status, .state-pill { display: inline-flex; align-items: center; gap: 6px; padding: 3px 9px; border: 1px solid var(--color-border); border-radius: var(--radius-full); color: var(--color-text-muted); font-size: 11px; white-space: nowrap; }
  .run-status i, .state-pill i { width: 6px; height: 6px; border-radius: 50%; background: var(--color-text-muted); }
  [data-status='running'] i, [data-state='active'] i { background: var(--color-success); }
  [data-status='failed'] i, [data-state='error'] i, [data-state='conflict'] i { background: var(--color-danger); }
  [data-status='exited'] i { background: var(--color-info); }
  [data-status='stopped'] i, [data-status='interrupted'] i, [data-state='modified'] i { background: var(--color-warning); }
  .state-pill[data-state='active'] { color: var(--color-success); border-color: rgba(52,211,153,.28); }
  .state-pill[data-state='conflict'], .state-pill[data-state='error'] { color: var(--color-danger); border-color: rgba(248,113,113,.28); }
  .state-pill[data-state='modified'] { color: var(--color-warning); border-color: rgba(251,191,36,.28); }
  .empty-actions { border-style: dashed; }
  .doc-source { display: flex; justify-content: flex-end; margin-bottom: 9px; color: var(--color-text-muted); font-size: 11px; }
  .markdown { width: 100%; padding: clamp(20px, 3vw, 32px); border: 1px solid var(--color-border); border-radius: 14px; background: var(--color-surface); line-height: 1.7; }
  .markdown :global(h1), .markdown :global(h2), .markdown :global(h3) { margin: 1.2em 0 .45em; }
  .markdown :global(h1) { margin-top: 0; font-size: 25px; }
  .markdown :global(h2) { font-size: 19px; }
  .markdown :global(p), .markdown :global(li), .markdown :global(blockquote) { max-width: 68ch; color: var(--color-text-muted); font-size: 13px; }
  .markdown :global(p) { margin: 9px 0; }
  .markdown :global(ul), .markdown :global(ol) { padding-left: 22px; }
  .markdown :global(code) { padding: 2px 4px; border-radius: 4px; background: var(--color-surface-2); font: 12px var(--font-mono); }
  .markdown :global(pre) { width: 100%; overflow: auto; padding: 13px; border-radius: 8px; background: #10121a; }
  .markdown :global(pre code) { padding: 0; background: none; }
  .markdown :global(a) { color: var(--color-accent-hover); }
  .loading { display: flex; align-items: center; justify-content: center; gap: 9px; min-height: 190px; color: var(--color-text-muted); }
  :global(.spin) { animation: spin .8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  .inline-error { display: flex; align-items: center; flex-wrap: wrap; gap: 9px; padding: 13px; border: 1px solid rgba(248,113,113,.25); border-radius: var(--radius-md); background: var(--color-danger-soft); color: var(--color-danger); }
  .inline-error button { margin-left: auto; border: 0; background: none; color: var(--color-text); text-decoration: underline; }
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 7px; min-height: 36px; padding: 0 13px; border: 1px solid var(--color-border); border-radius: 9px; font-size: 12px; font-weight: 600; transition: background var(--transition-fast), border-color var(--transition-fast), color var(--transition-fast); }
  .button:disabled { cursor: not-allowed; opacity: .45; }
  .primary { border-color: var(--color-accent-strong); background: var(--color-accent-strong); color: white; }
  .primary:hover:not(:disabled) { border-color: var(--color-accent); background: var(--color-accent); }
  .secondary { background: var(--color-surface-2); color: var(--color-text); }
  .secondary:hover:not(:disabled) { border-color: rgba(167,139,250,.45); background: var(--color-surface-3); }
  .danger { border-color: rgba(248,113,113,.4); background: var(--color-danger-soft); color: var(--color-danger); }
  .run-error { margin-top: 11px; color: var(--color-danger); font-size: 12px; }
  .confirm-content { padding: 20px 24px 24px; }
  .confirm-lead { margin-bottom: 14px; color: var(--color-text-muted); font-size: 13px; line-height: 1.55; }
  .confirm-lead strong { color: var(--color-text); }
  .confirm-info { display: grid; grid-template-columns: 120px minmax(0, 1fr); gap: 10px; padding: 9px 0; border-bottom: 1px solid var(--color-border); color: var(--color-text-muted); font-size: 12px; }
  .confirm-info > span:first-child { color: var(--color-text-muted); }
  .confirm-info code { color: var(--color-text); font: 11px var(--font-mono); overflow-wrap: anywhere; }
  .args-editor { display: grid; gap: 6px; padding: 10px 0; border-bottom: 1px solid var(--color-border); }
  .args-editor-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .args-editor-head label { color: var(--color-text-muted); font-size: 12px; }
  .args-editor input { width: 100%; min-height: 36px; padding: 6px 9px; border: 1px solid var(--color-border-strong); border-radius: 7px; background: var(--color-bg-elevated); color: var(--color-text); font: 11px var(--font-mono); }
  .restore-btn { display: inline-flex; align-items: center; gap: 5px; padding: 3px 8px; border: 1px solid var(--color-border); border-radius: 6px; background: var(--color-surface-2); color: var(--color-text-muted); font-size: 11px; }
  .restore-btn:hover:not(:disabled) { border-color: var(--color-border-strong); color: var(--color-text); }
  .confirm-pre { margin-top: 12px; padding: 10px 12px; border-radius: 8px; background: #0b0d12; overflow: auto; font: 11px/1.5 var(--font-mono); color: var(--color-stdout); }
  .confirm-note { margin-top: 12px; color: var(--color-warning); font-size: 11px; line-height: 1.5; }
  .confirm-note code { font: 11px var(--font-mono); }
  .form-actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 18px; }
  @media(max-width: 700px) {
    .detail { padding: 18px 14px 34px; }
    .detail-top { display: block; }
    .header-layout { flex-direction: column; }
    .header-actions { width: 100%; justify-content: flex-start; }
    .archived-notice { margin-left: 0; }
    .tabs { margin-right: -14px; }
    .tab-panel { padding-top: 14px; }
    .action-head { align-items: flex-start; flex-direction: column; }
    .confirm-info { grid-template-columns: 1fr; gap: 3px; }
  }
</style>
