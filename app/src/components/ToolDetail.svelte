<script lang="ts">
  import { onMount } from 'svelte';
  import { marked } from 'marked';
  import DOMPurify from 'dompurify';
  import { ArrowLeft, Check, CircleAlert, ExternalLink, FolderOpen, LoaderCircle, Play, RefreshCw, Square, SquareTerminal, Star, TriangleAlert } from 'lucide-svelte';
  import type {
    ApprovalRequest,
    ActivationStatus,
    ArgsInput,
    InterfaceKind,
    LogEntry,
    OrganizationView,
    RunRecord,
    RunRequest,
    Tool,
    ToolOrganizationView,
  } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import { errorMessage } from '../lib/api';
  import { interfaceLabels, trapFocus } from '../lib/presentation';
  import ModalFrame from './ModalFrame.svelte';
  import ToolOrganization from './ToolOrganization.svelte';

  let {
    tool,
    organization,
    tools,
    bindings,
    onBack,
    onToast,
    onOrgChange,
  }: {
    tool: Tool;
    organization: OrganizationView | null;
    tools: Tool[];
    bindings: AppBindings;
    onBack: () => void;
    onToast: (message: string, kind?: 'success' | 'error' | 'info') => void;
    onOrgChange: (view: OrganizationView) => void;
  } = $props();

  type DetailTab = 'docs' | 'app' | 'run' | 'agents' | 'org';
  let activeTab = $state<DetailTab>('docs');
  let favoriteBusy = $state(false);
  let shortcutBusy = $state('');

  const statusLabels: Record<ToolOrganizationView['status'], string> = {
    idea: 'Ideia',
    development: 'Em desenvolvimento',
    ready: 'Pronta',
    archived: 'Arquivada',
  };
  const defaultOrgEntry = (toolId: string): ToolOrganizationView => ({
    toolId,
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
    usedBy: [],
  });
  const orgView = $derived<OrganizationView>(
    organization ?? { collections: [], tools: {}, orphans: [], error: null },
  );
  const orgEntry = $derived(organization?.tools[tool.id] ?? defaultOrgEntry(tool.id));
  const isArchived = $derived(orgEntry.status === 'archived');
  let docHtml = $state('');
  let docSource = $state('');
  let docLoading = $state(false);
  let docError = $state('');
  let appUrl = $state('');
  let appLoading = $state(false);
  let appError = $state('');
  let appReload = $state(0);
  let args = $state<ArgsInput>({});
  let pendingRequest = $state<RunRequest | null>(null);
  let run = $state<RunRecord | null>(null);
  let logs = $state<LogEntry[]>([]);
  let runError = $state('');
  let runBusy = $state(false);
  let approval = $state<ApprovalRequest | null>(null);
  let approvalDialog = $state<HTMLElement | null>(null);
  let activationList = $state<ActivationStatus[]>([]);
  let activationLoading = $state(false);
  let activationBusy = $state('');
  let scrollContainer = $state<HTMLDivElement>();
  let followLogs = $state(true);
  let visibleLogs = $derived(logs.slice(-2000));

  const currentCommands = $derived(
    typeof navigator !== 'undefined' && /win/i.test(navigator.userAgent)
      ? tool.commands.windows
      : tool.commands.linux,
  );
  const commandAvailable = $derived(Boolean(currentCommands?.run?.length));
  const tabs = $derived([
    { id: 'docs' as const, label: 'Documentação', available: true },
    { id: 'app' as const, label: 'Tela', available: Boolean(tool.interfaces.app) },
    { id: 'run' as const, label: 'Executar', available: Boolean(tool.interfaces.cli || currentCommands?.run?.length) },
    { id: 'agents' as const, label: 'Agentes', available: Boolean((tool.interfaces.mcp || tool.interfaces.skill) && tool.users.includes('agent')) },
    { id: 'org' as const, label: 'Organização', available: true },
  ].filter((tab) => tab.available));

  onMount(() => {
    initializeArgs();
    void loadDoc();
    void loadLatestRun();
    if ((tool.interfaces.mcp || tool.interfaces.skill) && tool.users.includes('agent')) void loadActivations();
    let unlisten: (() => void) | undefined;
    bindings.events.subscribe({
      onRunLog: (entry) => {
        if (run?.id === entry.runId) {
          logs = [...logs, entry].slice(-2000);
        }
      },
      onRunStatus: (next) => {
        if (next.toolId === tool.id) run = next;
      },
    }).then((stop) => (unlisten = stop)).catch((error) => onToast(`Não foi possível acompanhar eventos: ${errorMessage(error)}`, 'error'));
    return () => unlisten?.();
  });

  $effect(() => {
    if (!followLogs || !scrollContainer) return;
    void visibleLogs;
    requestAnimationFrame(() => {
      if (scrollContainer) scrollContainer.scrollTop = scrollContainer.scrollHeight;
    });
  });

  function initializeArgs(): void {
    const initial: ArgsInput = {};
    for (const spec of tool.interfaces.cli?.args ?? []) {
      initial[spec.name] = spec.default ?? (spec.kind === 'boolean' ? false : '');
    }
    args = initial;
  }

  async function loadDoc(): Promise<void> {
    docLoading = true;
    docError = '';
    try {
      const doc = await bindings.api.readToolDoc(tool.id);
      const rendered = await marked.parse(doc.content);
      docHtml = DOMPurify.sanitize(rendered);
      docSource = doc.source;
    } catch (error) {
      docError = errorMessage(error);
    } finally {
      docLoading = false;
    }
  }

  async function loadApp(): Promise<void> {
    appLoading = true;
    appError = '';
    try {
      appUrl = await bindings.api.getAppUrl(tool.id);
    } catch (error) {
      appUrl = '';
      appError = errorMessage(error);
    } finally {
      appLoading = false;
    }
  }

  async function loadLatestRun(): Promise<void> {
    if (!tool.interfaces.cli && !currentCommands?.run?.length) return;
    try {
      const latest = await bindings.api.getLatestRun(tool.id);
      if (!latest) return;
      run = latest;
      logs = mergeLogs(
        await bindings.api.getRunLogs(latest.id),
        logs.filter((entry) => entry.runId === latest.id),
      ).slice(-2000);
    } catch (error) {
      onToast(`Não foi possível carregar a última execução: ${errorMessage(error)}`, 'error');
    }
  }

  async function loadActivations(): Promise<void> {
    activationLoading = true;
    try {
      activationList = await bindings.api.listActivations(tool.id);
    } catch (error) {
      activationList = [];
      onToast(`Não foi possível carregar as integrações: ${errorMessage(error)}`, 'error');
    } finally {
      activationLoading = false;
    }
  }

  function buildRequest(): RunRequest {
    return { toolId: tool.id, args: { ...args } };
  }

  function mergeLogs(...entries: LogEntry[][]): LogEntry[] {
    const unique = new Map<string, LogEntry>();
    for (const entry of entries.flat()) unique.set(`${entry.runId}:${entry.seq}`, entry);
    return [...unique.values()].sort((left, right) => left.seq - right.seq);
  }

  async function startRun(): Promise<void> {
    runBusy = true;
    runError = '';
    const request = buildRequest();
    pendingRequest = request;
    try {
      const outcome = await bindings.api.startRun(request);
      if (outcome.status === 'approvalRequired') {
        approval = outcome.approval;
      } else {
        run = outcome.run;
        pendingRequest = null;
        logs = mergeLogs(
          await bindings.api.getRunLogs(outcome.run.id),
          logs.filter((entry) => entry.runId === outcome.run.id),
        ).slice(-2000);
      }
    } catch (error) {
      pendingRequest = null;
      runError = errorMessage(error);
      onToast(`Não foi possível iniciar a execução: ${runError}`, 'error');
    } finally {
      runBusy = false;
    }
  }

  async function confirmRun(): Promise<void> {
    if (!approval || !pendingRequest) return;
    runBusy = true;
    runError = '';
    try {
      const started = await bindings.api.confirmAndStartRun(pendingRequest);
      run = started;
      logs = mergeLogs(
        await bindings.api.getRunLogs(started.id),
        logs.filter((entry) => entry.runId === started.id),
      ).slice(-2000);
      approval = null;
      pendingRequest = null;
      onToast('Execução iniciada.', 'success');
    } catch (error) {
      runError = errorMessage(error);
      onToast(`Não foi possível iniciar a execução: ${runError}`, 'error');
    } finally {
      runBusy = false;
    }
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

  async function toggleActivation(status: ActivationStatus): Promise<void> {
    const key = `${status.agent}:${status.kind}`;
    activationBusy = key;
    try {
      const updated = await bindings.api.setActivation(
        tool.id,
        status.agent,
        status.kind,
        status.state !== 'active',
      );
      activationList = activationList.map((item) =>
        item.agent === updated.agent && item.kind === updated.kind ? updated : item,
      );
      if (updated.state === 'conflict') {
        onToast(updated.message || 'Conflito de integração; nenhuma configuração foi alterada.', 'error');
      } else {
        onToast(updated.state === 'active' ? 'Integração ativada.' : 'Integração desativada.', 'success');
      }
    } catch (error) {
      const message = errorMessage(error);
      activationList = activationList.map((item) =>
        item.agent === status.agent && item.kind === status.kind
          ? { ...item, state: 'error', message }
          : item,
      );
      onToast(`Falha na integração: ${message}`, 'error');
    } finally {
      activationBusy = '';
    }
  }

  function handleApprovalKeys(event: KeyboardEvent): void {
    trapFocus(event, approvalDialog);
    if (event.key === 'Escape') cancelApproval();
  }

  function cancelApproval(): void {
    if (runBusy) return;
    approval = null;
    pendingRequest = null;
  }

  function onLogScroll(): void {
    if (!scrollContainer) return;
    const atBottom = scrollContainer.scrollHeight - scrollContainer.scrollTop - scrollContainer.clientHeight < 40;
    if (atBottom) followLogs = true;
    else followLogs = false;
  }

  function statusLabel(status: RunRecord['status'] | undefined): string {
    const labels: Record<RunRecord['status'], string> = {
      running: 'Em execução',
      exited: 'Concluída',
      failed: 'Falhou',
      stopped: 'Parada',
      interrupted: 'Interrompida',
    };
    return status ? labels[status] : 'Aguardando execução';
  }

  function activationLabel(status: ActivationStatus['state']): string {
    return {
      active: 'Ativa',
      inactive: 'Inativa',
      modified: 'Modificada',
      conflict: 'Conflito',
      error: 'Erro',
    }[status];
  }

  function activationTarget(status: ActivationStatus): string {
    const path = status.targetPath || 'destino não informado';
    return status.kind === 'mcp'
      ? `${path} · entrada ${status.entryKey || `jysnexus-${tool.id}`}`
      : path;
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
      onToast(errorMessage(error), 'error');
    } finally {
      shortcutBusy = '';
    }
  }

  function selectTab(tab: DetailTab): void {
    activeTab = tab;
    if (tab === 'app' && !appUrl && !appLoading) void loadApp();
    if (tab === 'agents' && !activationList.length) void loadActivations();
  }

  function navigateTabs(event: KeyboardEvent): void {
    if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
    const tabButtons = [...(event.currentTarget as HTMLElement).parentElement!.querySelectorAll<HTMLButtonElement>('[role="tab"]')];
    const currentIndex = tabButtons.indexOf(event.currentTarget as HTMLButtonElement);
    const nextIndex =
      event.key === 'Home'
        ? 0
        : event.key === 'End'
          ? tabButtons.length - 1
          : (currentIndex + (event.key === 'ArrowRight' ? 1 : -1) + tabButtons.length) % tabButtons.length;
    event.preventDefault();
    tabButtons[nextIndex]?.focus();
    tabButtons[nextIndex]?.click();
  }
</script>

<div class="detail">
  <div class="detail-top">
    <button class="back-button" type="button" onclick={onBack}><ArrowLeft size={16} aria-hidden="true" /> Voltar ao catálogo</button>
  </div>
  <header class="tool-header">
    <div class="tool-heading">
      <span class="tool-mark" aria-hidden="true">{tool.name.slice(0, 1).toLocaleUpperCase()}</span>
      <div>
        <p class="tool-id">{tool.id} · {tool.category}</p>
        <h2>{tool.name} <span>v{tool.version}</span></h2>
        <p class="tool-description">{tool.description}</p>
      </div>
    </div>
    <div class="tool-meta">
      <div class="badges" aria-label="Interfaces disponíveis">
        {#each Object.keys(tool.interfaces) as kind}<span class="badge">{interfaceLabels[kind as InterfaceKind]}</span>{/each}
        <span class="badge status-badge" data-status={orgEntry.status}>{statusLabels[orgEntry.status]}</span>
      </div>
      <div class="badges" aria-label="Usuários compatíveis">
        {#if tool.users.includes('human')}<span class="badge user-badge">Humano</span>{/if}
        {#if tool.users.includes('agent')}<span class="badge user-badge">Agente</span>{/if}
      </div>
      <div class="header-actions">
        <button
          class="icon-action"
          type="button"
          aria-label={orgEntry.favorite ? 'Remover dos favoritos' : 'Adicionar aos favoritos'}
          aria-pressed={orgEntry.favorite}
          title={orgEntry.favorite ? 'Remover dos favoritos' : 'Adicionar aos favoritos'}
          disabled={favoriteBusy}
          onclick={toggleFavorite}
        ><Star size={15} fill={orgEntry.favorite ? 'currentColor' : 'none'} /></button>
        <button class="icon-action with-label" type="button" disabled={shortcutBusy === 'folder'} onclick={() => void runShortcut('folder')}>
          <FolderOpen size={15} aria-hidden="true" /> Abrir pasta
        </button>
        <button class="icon-action with-label" type="button" disabled={shortcutBusy === 'editor'} onclick={() => void runShortcut('editor')}>
          <ExternalLink size={15} aria-hidden="true" /> Abrir no editor
        </button>
        <button class="icon-action with-label" type="button" disabled={shortcutBusy === 'terminal'} onclick={() => void runShortcut('terminal')}>
          <SquareTerminal size={15} aria-hidden="true" /> Abrir terminal
        </button>
      </div>
    </div>
    {#if isArchived}
      <p class="archived-notice" role="note">Ferramenta arquivada: oculta do catálogo por padrão. Ela continua acessível e executável por este detalhe.</p>
    {/if}
    {#if tool.permissions.length}
      <div class="requirements">
        <strong>Permissões declaradas</strong>
        {#each tool.permissions as permission}<span>{permission}</span>{/each}
      </div>
    {/if}
    {#if tool.requirements.length}
      <div class="requirements"><strong>Requisitos</strong>{#each tool.requirements as requirement}<span>{requirement}</span>{/each}</div>
    {/if}
  </header>

  <div class="tabs" role="tablist" aria-label="Detalhes da ferramenta">
    {#each tabs as tab}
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
    {#if activeTab === 'docs'}
      <div class="doc-panel">
        {#if docLoading}
          <div class="loading"><LoaderCircle size={18} class="spin" /> Carregando documentação…</div>
        {:else if docError}
          <div class="inline-error" role="alert"><CircleAlert size={17} />{docError}<button type="button" onclick={loadDoc}>Tentar novamente</button></div>
        {:else}
          <div class="doc-source"><span>Fonte: {docSource === 'readme' ? 'README.md' : docSource === 'skill' ? 'SKILL.md' : 'gerada'}</span></div>
          <article class="markdown" aria-label="Documentação da ferramenta">{@html docHtml}</article>
        {/if}
      </div>
    {:else if activeTab === 'app'}
      <div class="app-panel">
        <div class="app-toolbar"><strong>{tool.interfaces.app?.title || tool.name}</strong><button type="button" class="small-button" onclick={() => { appUrl = ''; appReload += 1; void loadApp(); }}><RefreshCw size={14} /> Recarregar</button></div>
        {#if appLoading}<div class="loading"><LoaderCircle size={18} class="spin" /> Abrindo tela…</div>
        {:else if appError}<div class="inline-error" role="alert"><CircleAlert size={17} />{appError}<button type="button" onclick={loadApp}>Tentar novamente</button></div>
        {:else if appUrl}{#key appReload}<iframe title={tool.interfaces.app?.title || `Tela de ${tool.name}`} src={appUrl} sandbox="allow-scripts" referrerpolicy="no-referrer"></iframe>{/key}
        {:else}<p class="muted">A URL da tela não está disponível neste ambiente.</p>{/if}
      </div>
    {:else if activeTab === 'run'}
      <div class="run-panel">
        <div class="run-controls">
          <div><h3>Executar ferramenta</h3><p class="muted">Os argumentos são enviados como valores separados, sem uso de shell.</p></div>
          <span class="run-status" data-status={run?.status || 'idle'}><i></i>{statusLabel(run?.status)}</span>
        </div>
        {#if !commandAvailable}
          <div class="notice" role="note"><TriangleAlert size={17} /> Sem comando para este sistema operacional. A execução está desabilitada.</div>
        {/if}
        {#if tool.interfaces.cli?.args.length}
          <form class="args-form" onsubmit={(event) => { event.preventDefault(); void startRun(); }}>
            {#each tool.interfaces.cli.args as spec (spec.name)}
              <label class="arg-field">
                {#if spec.kind === 'boolean'}
                  <span class="checkbox-line"><input type="checkbox" checked={Boolean(args[spec.name])} onchange={(event) => (args[spec.name] = event.currentTarget.checked)} /> <span>{spec.description || spec.name}</span></span>
                {:else}
                  <span>{spec.description || spec.name}{#if spec.required}<b aria-label="obrigatório"> *</b>{/if}</span>
                  <input
                    type="text"
                    name={spec.name}
                    aria-label={spec.description || spec.name}
                    required={spec.required}
                    value={String(args[spec.name] ?? '')}
                    oninput={(event) => (args[spec.name] = event.currentTarget.value)}
                  />
                {/if}
                {#if spec.default !== undefined && spec.default !== null}<small>Padrão: {String(spec.default)}</small>{/if}
              </label>
            {/each}
            <div class="run-actions">
              <button class="button primary" type="submit" disabled={!commandAvailable || runBusy || run?.status === 'running'}><Play size={15} /> {runBusy ? 'Aguarde…' : 'Executar'}</button>
              <button class="button secondary" type="button" onclick={stopRun} disabled={!run || run.status !== 'running' || runBusy}><Square size={14} /> Parar</button>
            </div>
          </form>
        {:else}
          <p class="muted no-args">Esta ferramenta não declara argumentos. A execução usará o comando definido no manifesto.</p>
          <div class="run-actions"><button class="button primary" type="button" onclick={startRun} disabled={!commandAvailable || runBusy || run?.status === 'running'}><Play size={15} /> {runBusy ? 'Aguarde…' : 'Executar'}</button><button class="button secondary" type="button" onclick={stopRun} disabled={!run || run.status !== 'running' || runBusy}><Square size={14} /> Parar</button></div>
        {/if}
        {#if runError}<p class="run-error" role="alert">{runError}</p>{/if}
        <div class="console-heading"><strong>Saída da execução</strong><span>{visibleLogs.length} linhas</span></div>
        <div bind:this={scrollContainer} class="console" role="log" aria-live="polite" aria-label="Logs da execução" onscroll={onLogScroll}>
          {#if visibleLogs.length}
            {#each visibleLogs as entry (`${entry.runId}-${entry.seq}`)}
              <p class="log-line" data-stream={entry.stream}><span class="stream-label">{entry.stream === 'stdout' ? 'OUT' : entry.stream === 'stderr' ? 'ERR' : 'SYS'}</span><span>{entry.text}</span></p>
            {/each}
          {:else}<p class="console-placeholder">A saída da execução aparecerá aqui.</p>{/if}
        </div>
        {#if !followLogs}<button class="jump-bottom" type="button" onclick={() => { followLogs = true; if (scrollContainer) scrollContainer.scrollTop = scrollContainer.scrollHeight; }}>Ir para o fim</button>{/if}
      </div>
    {:else if activeTab === 'agents'}
      <div class="agents-panel">
        <div class="agents-intro"><div><h3>Integrações com agentes</h3><p class="muted">Ative ferramentas e skills no escopo deste projeto.</p></div>{#if activationLoading}<LoaderCircle size={17} class="spin" aria-label="Carregando integrações" />{/if}</div>
        {#if !tool.users.includes('agent')}<p class="notice"><TriangleAlert size={17} /> Esta ferramenta não declara compatibilidade com agentes.</p>
        {:else}
          <div class="activation-list">
            {#each activationList.filter((item) => tool.interfaces[item.kind]) as status (`${status.agent}-${status.kind}`)}
              <article class="activation-card" data-state={status.state}>
                <div class="activation-main">
                  <div class="activation-title"><span>{status.agent === 'opencode' ? 'OpenCode' : 'GitHub Copilot'}</span><span class="kind-tag">{status.kind === 'mcp' ? 'Servidor MCP' : 'Skill'}</span></div>
                  <p class="activation-target">{activationTarget(status)}</p>
                  <p class="activation-description">
                    {#if status.kind === 'mcp'}
                      {status.agent === 'opencode' ? 'Entrada no arquivo de configuração MCP do OpenCode.' : 'Entrada jysnexus no .mcp.json do projeto.'}
                    {:else}
                      Link da pasta da ferramenta em {status.agent === 'opencode' ? '.opencode/skills/' : '.github/skills/'}.
                    {/if}
                  </p>
                  {#if status.message}<p class="activation-message" role={status.state === 'error' || status.state === 'conflict' ? 'alert' : undefined}>{status.message}</p>{/if}
                </div>
                <div class="activation-action">
                  <span class="state-pill" data-state={status.state}><i></i>{activationLabel(status.state)}</span>
                  <button
                    class="toggle"
                    type="button"
                    role="switch"
                    aria-checked={status.state === 'active'}
                    aria-label={`${status.state === 'active' ? 'Desativar' : 'Ativar'} ${status.kind} para ${status.agent === 'opencode' ? 'OpenCode' : 'GitHub Copilot'}`}
                    disabled={!status.interfaceAvailable || activationLoading || activationBusy === `${status.agent}:${status.kind}` || status.state === 'conflict' || status.state === 'modified'}
                    onclick={() => toggleActivation(status)}
                  ><span></span></button>
                </div>
              </article>
            {/each}
            {#if !activationLoading && !activationList.some((item) => tool.interfaces[item.kind])}<p class="muted">Nenhuma integração disponível para esta ferramenta.</p>{/if}
          </div>
        {/if}
      </div>
    {:else if activeTab === 'org'}
      <ToolOrganization
        {tool}
        entry={orgEntry}
        organization={orgView}
        tools={tools}
        {bindings}
        {onToast}
        {onOrgChange}
      />
    {/if}
  </section>
</div>

{#if approval}
  <div role="presentation" onkeydown={handleApprovalKeys}>
    <ModalFrame title="Autorizar primeira execução" onClose={cancelApproval}>
      <div bind:this={approvalDialog} class="approval-content" tabindex="-1">
        <p class="approval-lead"><strong>{approval.toolName}</strong> v{approval.toolVersion} ainda não foi aprovada para execução. Confirme o comando abaixo.</p>
        <div class="approval-info"><span>Fingerprint</span><code>{approval.fingerprint.slice(0, 16)}…</code></div>
        <div class="approval-info"><span>Programa</span><code>{approval.command.program}</code></div>
        <div class="approval-info"><span>Argumentos</span><code>{approval.command.args.length ? approval.command.args.join(' ') : '(nenhum)'}</code></div>
        <div class="approval-info"><span>Diretório de trabalho</span><code>{approval.command.cwd}</code></div>
        <div class="approval-info"><span>Interfaces</span><span>{approval.interfaces.map((kind) => interfaceLabels[kind]).join(', ')}</span></div>
        <div class="approval-info"><span>Permissões</span><span>{approval.permissions.length ? approval.permissions.join(', ') : 'Nenhuma declarada'}</span></div>
        <p class="approval-note">O comando será iniciado sem shell. Permissões são declarações e não substituem o isolamento do sistema operacional.</p>
        {#if runError}<p class="run-error" role="alert">{runError}</p>{/if}
        <footer class="form-actions"><button type="button" class="button secondary" onclick={cancelApproval} disabled={runBusy}>Cancelar</button><button type="button" class="button primary" onclick={confirmRun} disabled={runBusy}>{runBusy ? 'Iniciando…' : 'Confirmar e executar'}</button></footer>
      </div>
    </ModalFrame>
  </div>
{/if}

<style>
  .detail { width: min(100%, 1120px); margin: 0 auto; padding: 22px 36px 42px; }
  .detail-top { margin-bottom: 17px; }
  .back-button { display: inline-flex; align-items: center; gap: 7px; padding: 5px 0; border: 0; background: none; color: var(--color-text-muted); }
  .back-button:hover { color: var(--color-text); }
  .tool-header { padding: 18px 20px; border: 1px solid var(--color-border); border-radius: var(--radius-lg); background: linear-gradient(145deg, var(--color-surface), var(--color-bg-elevated)); }
  .tool-heading { display: flex; align-items: center; gap: 15px; }
  .tool-mark { display: grid; place-items: center; width: 54px; height: 54px; flex: 0 0 auto; border: 1px solid rgba(167,139,250,.2); border-radius: 14px; background: var(--color-accent-soft); color: var(--color-accent-hover); font-size: 22px; font-weight: 700; }
  .tool-id { color: var(--color-text-faint); font: 10px var(--font-mono); }
  h2 { margin-top: 3px; font-size: 21px; letter-spacing: -.02em; }
  h2 > span { color: var(--color-text-faint); font-size: 12px; font-weight: 400; }
  .tool-description { margin-top: 4px; color: var(--color-text-muted); font-size: 12px; }
  .tool-meta { display: flex; flex-wrap: wrap; gap: 16px; margin: 15px 0 0 69px; }
  .badges { display: flex; flex-wrap: wrap; gap: 6px; }
  .badge { padding: 3px 8px; border: 1px solid var(--color-border); border-radius: 5px; color: var(--color-text-muted); font-size: 10px; }
  .user-badge { border-color: transparent; padding-left: 0; color: var(--color-text-faint); }
  .status-badge[data-status='ready'] { color: var(--color-success); }
  .status-badge[data-status='archived'] { color: var(--color-warning); }
  .status-badge[data-status='idea'] { color: var(--color-info); }
  .header-actions { display: flex; flex-wrap: wrap; align-items: center; gap: 7px; margin-left: auto; }
  .icon-action { display: inline-flex; align-items: center; justify-content: center; gap: 6px; min-height: 30px; padding: 0 8px; border: 1px solid var(--color-border); border-radius: 7px; background: var(--color-surface-2); color: var(--color-text-muted); font-size: 10px; }
  .icon-action:hover { border-color: var(--color-border-strong); color: var(--color-text); }
  .icon-action:disabled { opacity: .45; cursor: not-allowed; }
  .icon-action[aria-pressed='true'] { color: var(--color-accent-hover); border-color: rgba(139,92,246,.4); }
  .archived-notice { margin: 12px 0 0 69px; padding: 8px 11px; border: 1px solid rgba(251,191,36,.22); border-radius: 7px; background: var(--color-warning-soft); color: var(--color-warning); font-size: 11px; }
  .requirements { display: flex; flex-wrap: wrap; align-items: center; gap: 7px; margin: 12px 0 0 69px; color: var(--color-text-faint); font-size: 10px; }
  .requirements strong { color: var(--color-text-muted); }
  .requirements span { padding: 2px 6px; border-radius: 4px; background: var(--color-surface-2); }
  .tabs { display: flex; gap: 4px; margin-top: 18px; border-bottom: 1px solid var(--color-border); }
  .tabs button { position: relative; padding: 10px 14px; border: 0; background: none; color: var(--color-text-muted); font-size: 12px; }
  .tabs button.active { color: var(--color-accent-hover); }
  .tabs button.active::after { position: absolute; right: 12px; bottom: -1px; left: 12px; height: 2px; background: var(--color-accent); content: ''; }
  .tab-panel { min-height: 330px; padding-top: 17px; }
  .doc-source { display: flex; justify-content: flex-end; margin-bottom: 9px; color: var(--color-text-faint); font-size: 10px; }
  .markdown { max-width: 850px; padding: 24px 28px; border: 1px solid var(--color-border); border-radius: var(--radius-lg); background: var(--color-surface); }
  .markdown :global(h1), .markdown :global(h2), .markdown :global(h3) { margin: 1.2em 0 .45em; }
  .markdown :global(h1) { margin-top: 0; font-size: 23px; }
  .markdown :global(h2) { font-size: 18px; }
  .markdown :global(p), .markdown :global(li) { color: var(--color-text-muted); }
  .markdown :global(p) { margin: 9px 0; }
  .markdown :global(ul), .markdown :global(ol) { padding-left: 22px; }
  .markdown :global(code) { padding: 2px 4px; border-radius: 4px; background: var(--color-surface-2); font: 12px var(--font-mono); }
  .markdown :global(pre) { overflow: auto; padding: 13px; border-radius: 8px; background: #10121a; }
  .markdown :global(pre code) { padding: 0; background: none; }
  .markdown :global(a) { color: var(--color-accent-hover); }
  .loading { display: flex; align-items: center; justify-content: center; gap: 9px; min-height: 190px; color: var(--color-text-muted); }
  :global(.spin) { animation: spin .8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  .inline-error { display: flex; align-items: center; flex-wrap: wrap; gap: 9px; padding: 13px; border: 1px solid rgba(248,113,113,.25); border-radius: var(--radius-md); background: var(--color-danger-soft); color: var(--color-danger); }
  .inline-error button { margin-left: auto; border: 0; background: none; color: var(--color-text); text-decoration: underline; }
  .app-panel { overflow: hidden; border: 1px solid var(--color-border); border-radius: var(--radius-lg); background: var(--color-surface); }
  .app-toolbar { display: flex; justify-content: space-between; align-items: center; padding: 10px 13px; border-bottom: 1px solid var(--color-border); font-size: 12px; }
  .small-button { display: inline-flex; align-items: center; gap: 6px; padding: 5px 9px; border: 1px solid var(--color-border); border-radius: 6px; background: var(--color-surface-2); color: var(--color-text-muted); font-size: 11px; }
  iframe { display: block; width: 100%; height: min(62vh, 620px); border: 0; background: white; }
  .muted { color: var(--color-text-muted); font-size: 12px; }
  .app-panel > .muted { padding: 30px; }
  .run-panel, .agents-panel { padding: 18px; border: 1px solid var(--color-border); border-radius: var(--radius-lg); background: var(--color-surface); }
  .run-controls, .agents-intro { display: flex; align-items: center; justify-content: space-between; gap: 15px; }
  h3 { font-size: 15px; }
  .run-controls .muted, .agents-intro .muted { margin-top: 3px; }
  .run-status, .state-pill { display: inline-flex; align-items: center; gap: 6px; padding: 4px 9px; border: 1px solid var(--color-border); border-radius: var(--radius-full); color: var(--color-text-muted); font-size: 10px; white-space: nowrap; }
  .run-status i, .state-pill i { width: 6px; height: 6px; border-radius: 50%; background: var(--color-text-faint); }
  [data-status='running'] i, [data-state='active'] i { background: var(--color-success); }
  [data-status='failed'] i, [data-state='error'] i, [data-state='conflict'] i { background: var(--color-danger); }
  [data-status='exited'] i { background: var(--color-info); }
  [data-status='stopped'] i, [data-status='interrupted'] i { background: var(--color-warning); }
  .notice { display: flex; align-items: center; gap: 8px; margin-top: 14px; padding: 10px 12px; border: 1px solid rgba(251,191,36,.22); border-radius: 8px; background: var(--color-warning-soft); color: var(--color-warning); font-size: 11px; }
  .args-form { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px 15px; margin-top: 17px; }
  .arg-field { display: grid; align-content: start; gap: 6px; color: var(--color-text-muted); font-size: 11px; }
  .arg-field input[type='text'] { width: 100%; min-height: 35px; padding: 7px 9px; border: 1px solid var(--color-border); border-radius: 6px; background: var(--color-bg-elevated); color: var(--color-text); }
  .arg-field small { color: var(--color-text-faint); font-size: 10px; }
  .checkbox-line { display: inline-flex; align-items: center; gap: 8px; min-height: 35px; }
  .checkbox-line input { accent-color: var(--color-accent); }
  .run-actions { display: flex; gap: 8px; align-items: center; grid-column: 1 / -1; }
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 7px; min-height: 36px; padding: 0 12px; border: 1px solid var(--color-border); border-radius: 7px; font-size: 11px; font-weight: 600; }
  .button:disabled { cursor: not-allowed; opacity: .45; }
  .primary { border-color: var(--color-accent); background: var(--color-accent); color: white; }
  .secondary { background: var(--color-surface-2); color: var(--color-text); }
  .no-args { margin-top: 16px; }
  .no-args + .run-actions { margin-top: 12px; }
  .run-error { margin-top: 11px; color: var(--color-danger); font-size: 11px; }
  .console-heading { display: flex; justify-content: space-between; margin-top: 21px; margin-bottom: 7px; color: var(--color-text-muted); font-size: 11px; }
  .console-heading span { color: var(--color-text-faint); }
  .console { height: 230px; overflow: auto; padding: 10px 12px; border: 1px solid var(--color-border); border-radius: 8px; background: #0b0d12; font: 11px/1.55 var(--font-mono); }
  .log-line { display: flex; gap: 9px; margin: 0; white-space: pre-wrap; overflow-wrap: anywhere; color: var(--color-stdout); }
  .log-line[data-stream='stderr'] { color: var(--color-stderr); }
  .log-line[data-stream='system'] { color: var(--color-system); }
  .stream-label { flex: 0 0 25px; opacity: .75; }
  .console-placeholder { color: var(--color-text-faint); }
  .jump-bottom { display: block; margin: 7px 0 0 auto; padding: 5px 9px; border: 1px solid var(--color-border); border-radius: 6px; background: var(--color-surface-2); color: var(--color-accent-hover); font-size: 10px; }
  .agents-intro { margin-bottom: 15px; }
  .activation-list { display: grid; gap: 9px; }
  .activation-card { display: flex; align-items: center; justify-content: space-between; gap: 20px; padding: 13px; border: 1px solid var(--color-border); border-radius: 9px; background: var(--color-bg-elevated); }
  .activation-main { min-width: 0; }
  .activation-title { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; font-size: 12px; font-weight: 600; }
  .kind-tag { padding: 2px 6px; border-radius: 4px; background: var(--color-accent-soft); color: var(--color-accent-hover); font-size: 9px; font-weight: 500; }
  .activation-target { margin-top: 6px; color: var(--color-text-muted); font: 10px var(--font-mono); overflow-wrap: anywhere; }
  .activation-description, .activation-message { margin-top: 4px; color: var(--color-text-faint); font-size: 10px; }
  .activation-message { color: var(--color-warning); }
  .activation-card[data-state='error'] .activation-message, .activation-card[data-state='conflict'] .activation-message { color: var(--color-danger); }
  .activation-action { display: grid; justify-items: end; gap: 8px; flex: 0 0 auto; }
  .state-pill[data-state='active'] { color: var(--color-success); }
  .state-pill[data-state='conflict'], .state-pill[data-state='error'] { color: var(--color-danger); }
  .state-pill[data-state='modified'] { color: var(--color-warning); }
  .toggle { position: relative; width: 37px; height: 21px; padding: 2px; border: 1px solid var(--color-border-strong); border-radius: var(--radius-full); background: var(--color-surface-2); }
  .toggle span { display: block; width: 15px; height: 15px; border-radius: 50%; background: var(--color-text-faint); transition: transform var(--transition-fast); }
  .toggle[aria-checked='true'] { border-color: var(--color-accent); background: var(--color-accent); }
  .toggle[aria-checked='true'] span { transform: translateX(15px); background: white; }
  .toggle:disabled { cursor: not-allowed; opacity: .45; }
  .approval-content { padding: 19px 22px 22px; }
  .approval-lead { margin-bottom: 15px; color: var(--color-text-muted); font-size: 12px; }
  .approval-lead strong { color: var(--color-text); }
  .approval-info { display: grid; grid-template-columns: 150px minmax(0, 1fr); gap: 10px; padding: 8px 0; border-bottom: 1px solid var(--color-border); color: var(--color-text-muted); font-size: 11px; }
  .approval-info > span:first-child { color: var(--color-text-faint); }
  .approval-info code { color: var(--color-text); font: 10px var(--font-mono); overflow-wrap: anywhere; }
  .approval-note { margin-top: 13px; color: var(--color-warning); font-size: 10px; }
  .form-actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 18px; }
  @media(max-width: 700px) { .detail { padding: 18px; } .tool-meta, .requirements { margin-left: 0; } .args-form { grid-template-columns: 1fr; } .run-actions { grid-column: auto; } .approval-info { grid-template-columns: 1fr; gap: 3px; } }
  .detail { width: min(100%, 1200px); padding: clamp(18px, 3vw, 30px) clamp(18px, 4vw, 48px) 52px; }
  .detail-top { margin-bottom: 14px; }
  .back-button { min-height: 32px; padding: 4px 8px 4px 0; font-size: 12px; }
  .tool-header { padding: clamp(18px, 3vw, 26px); border-color: rgba(58,64,84,.9); border-radius: 16px; background: radial-gradient(600px 200px at 100% 0, rgba(139,92,246,.08), transparent 70%), linear-gradient(145deg, var(--color-surface), var(--color-bg-elevated)); box-shadow: var(--shadow-sm); }
  .tool-heading { align-items: flex-start; gap: 17px; }
  .tool-mark { width: 58px; height: 58px; border-radius: 16px; background: linear-gradient(145deg, rgba(139,92,246,.2), rgba(96,165,250,.08)); font-size: 24px; }
  .tool-id { font-size: 10px; letter-spacing: .02em; }
  h2 { margin-top: 4px; font-size: clamp(22px, 3vw, 27px); letter-spacing: -.035em; }
  .tool-description { max-width: 740px; margin-top: 7px; font-size: 13px; line-height: 1.55; }
  .tool-meta { align-items: center; gap: 10px 18px; margin-top: 19px; }
  .badges { align-items: center; gap: 6px; }
  .badge { padding: 4px 9px; border-radius: var(--radius-full); font-size: 10px; }
  .status-badge[data-status='development'] { color: var(--color-info); }
  .status-badge[data-status='ready'] { background: var(--color-success-soft); }
  .status-badge[data-status='archived'] { background: var(--color-warning-soft); }
  .header-actions { gap: 7px; }
  .icon-action { min-height: 34px; padding: 0 10px; border-radius: 9px; background: rgba(30,34,48,.76); font-size: 11px; }
  .icon-action:hover { border-color: rgba(167,139,250,.45); background: var(--color-surface-3); }
  .archived-notice { margin-top: 14px; padding: 10px 12px; border-radius: 9px; font-size: 12px; }
  .requirements { margin-top: 14px; font-size: 11px; }
  .requirements span { padding: 4px 8px; border-radius: var(--radius-full); }
  .tabs { gap: 5px; margin-top: 20px; overflow-x: auto; scrollbar-width: none; }
  .tabs::-webkit-scrollbar { display: none; }
  .tabs button { min-height: 45px; flex: 0 0 auto; padding: 10px 16px; border-radius: 9px 9px 0 0; font-size: 12px; font-weight: 500; }
  .tabs button:hover { background: rgba(30,34,48,.62); color: var(--color-text); }
  .tabs button.active { color: var(--color-accent-hover); }
  .tabs button.active::after { right: 10px; left: 10px; height: 2px; border-radius: 2px 2px 0 0; }
  .tab-panel { min-height: 360px; padding-top: 20px; }
  .markdown { padding: clamp(20px, 3vw, 32px); border-radius: 14px; line-height: 1.7; }
  .markdown :global(h1) { font-size: 25px; }
  .markdown :global(h2) { font-size: 19px; }
  .markdown :global(p), .markdown :global(li) { font-size: 13px; }
  .run-panel, .agents-panel { padding: clamp(16px, 2.5vw, 24px); border-radius: 14px; background: linear-gradient(145deg, rgba(23,26,34,.95), rgba(19,22,32,.92)); }
  .run-controls, .agents-intro { align-items: flex-start; }
  h3 { font-size: 16px; letter-spacing: -.01em; }
  .muted { font-size: 12px; line-height: 1.55; }
  .args-form { gap: 15px 18px; }
  .arg-field { font-size: 12px; }
  .arg-field input[type='text'] { min-height: 39px; border-radius: 8px; }
  .button { min-height: 38px; border-radius: 9px; font-size: 12px; }
  .console { height: min(36vh, 310px); min-height: 190px; border-color: #252a37; border-radius: 10px; background: #0b0d12; font-size: 11px; }
  .activation-card { padding: 16px; border-radius: 11px; }
  .activation-title { font-size: 13px; }
  .activation-target { font-size: 11px; }
  .activation-description, .activation-message { font-size: 11px; line-height: 1.5; }
  .toggle { width: 40px; height: 23px; }
  .toggle span { width: 17px; height: 17px; }
  .toggle[aria-checked='true'] span { transform: translateX(16px); }
  .approval-content { padding: 20px 24px 24px; }
  .approval-lead { font-size: 13px; line-height: 1.6; }
  .approval-info { padding: 10px 0; font-size: 12px; }
  .approval-info code { font-size: 11px; }
  @media(max-width: 700px) {
    .detail { padding: 18px 14px 34px; }
    .tool-meta { gap: 12px; }
    .header-actions { width: 100%; margin-left: 0; }
    .header-actions .with-label { flex: 1; }
    .tabs { margin-right: -14px; }
    .tab-panel { padding-top: 14px; }
    .run-controls, .agents-intro { align-items: flex-start; flex-direction: column; }
    .run-status { align-self: flex-start; }
    .activation-card { align-items: flex-start; }
    .activation-action { justify-items: center; }
  }
</style>
