<script lang="ts">
  import { onMount } from 'svelte';
  import {
    ArchiveRestore,
    Boxes,
    CircleHelp,
    Command,
    PanelLeftClose,
    PanelLeftOpen,
    Plus,
    Search,
    Settings,
    TriangleAlert,
    Wrench,
  } from 'lucide-svelte';
  import type { OrganizationView, PreferenceMap, RecentTool, Tool, ToolSnapshot } from './lib/api';
  import { errorMessage } from './lib/api';
  import { defaultBindings, type AppBindings } from './lib/bindings';
  import AddToolDialog from './components/AddToolDialog.svelte';
  import Catalog from './components/Catalog.svelte';
  import CommandPalette from './components/CommandPalette.svelte';
  import KeyboardHelp from './components/KeyboardHelp.svelte';
  import Orphans from './components/Orphans.svelte';
  import PreferencesDialog from './components/PreferencesDialog.svelte';
  import Problems from './components/Problems.svelte';
  import ToolDetail from './components/ToolDetail.svelte';

  let { bindings = defaultBindings }: { bindings?: AppBindings } = $props();
  type Page = 'catalog' | 'problems' | 'orphans';
  type Toast = { id: number; message: string; kind: 'success' | 'error' | 'info' };
  let snapshot = $state<ToolSnapshot | null>(null);
  let organization = $state<OrganizationView | null>(null);
  let recents = $state<RecentTool[]>([]);
  let loading = $state(true);
  let loadError = $state('');
  let scanning = $state(false);
  let page = $state<Page>('catalog');
  let selectedId = $state<string | null>(null);
  let sidebarCollapsed = $state(false);
  let paletteOpen = $state(false);
  let helpOpen = $state(false);
  let addToolOpen = $state(false);
  let preferencesOpen = $state(false);
  let toasts = $state<Toast[]>([]);
  let nextToastId = 0;
  let pendingG = false;
  let pendingGTimer: ReturnType<typeof setTimeout> | undefined;
  let restoreFocus: HTMLElement | null = null;
  let activeTool = $derived(snapshot?.tools.find((tool) => tool.id === selectedId) ?? null);
  let allIssues = $derived.by(() => {
    if (!snapshot) return [];
    const seen = new Set<string>();
    return [...snapshot.issues, ...snapshot.tools.flatMap((tool) => tool.warnings)].filter((issue) => {
      const key = [issue.severity, issue.code, issue.toolId, issue.path, issue.jsonPath, issue.message].join('|');
      if (seen.has(key)) return false;
      seen.add(key);
      return true;
    });
  });
  let issueCount = $derived(allIssues.length);
  let orphanCount = $derived(organization?.orphans.length ?? 0);

  onMount(() => {
    void initialize();
    let unlisten: (() => void) | undefined;
    bindings.events.subscribe({
      onWorkspaceChanged: (nextSnapshot) => {
        snapshot = nextSnapshot;
        loading = false;
        loadError = '';
        void refreshOrganization();
      },
      onOrganizationChanged: (nextOrganization) => {
        organization = nextOrganization;
        void refreshRecents();
      },
    }).then((stop) => (unlisten = stop)).catch((error) => {
      addToast(`Atualização automática indisponível: ${errorMessage(error)}`, 'info');
    });
    return () => {
      unlisten?.();
      if (pendingGTimer) clearTimeout(pendingGTimer);
    };
  });

  async function initialize(): Promise<void> {
    try {
      const [preferences, current, org, recentList] = await Promise.all([
        bindings.api.getPreferences().catch((error): PreferenceMap => {
          addToast(`Não foi possível carregar as preferências: ${errorMessage(error)}`, 'error');
          return {};
        }),
        bindings.api.listTools(),
        bindings.api.getOrganization().catch((error): OrganizationView | null => {
          addToast(`Não foi possível carregar a organização: ${errorMessage(error)}`, 'error');
          return null;
        }),
        bindings.api.getRecentTools().catch((): RecentTool[] => []),
      ]);
      sidebarCollapsed = preferences['sidebar.collapsed'] === 'true';
      snapshot = current;
      organization = org;
      recents = recentList;
      loadError = '';
    } catch (error) {
      loadError = errorMessage(error);
    } finally {
      loading = false;
    }
  }

  async function refreshOrganization(): Promise<void> {
    try {
      organization = await bindings.api.getOrganization();
    } catch (error) {
      addToast(`Não foi possível atualizar a organização: ${errorMessage(error)}`, 'error');
    }
  }

  async function refreshRecents(): Promise<void> {
    try {
      recents = await bindings.api.getRecentTools();
    } catch {
      // Recents são opcionais; falha não deve interromper a UI.
    }
  }

  function applyOrganization(view: OrganizationView): void {
    organization = view;
    void refreshRecents();
  }

  async function rescan(): Promise<void> {
    scanning = true;
    try {
      snapshot = await bindings.api.rescanTools();
      loadError = '';
      addToast('Catálogo atualizado.', 'success');
    } catch (error) {
      addToast(`Falha ao reescanear ferramentas: ${errorMessage(error)}`, 'error');
    } finally {
      scanning = false;
    }
  }

  function addToast(message: string, kind: Toast['kind'] = 'info'): void {
    const id = ++nextToastId;
    toasts = [...toasts, { id, message, kind }];
    setTimeout(() => (toasts = toasts.filter((toast) => toast.id !== id)), 5000);
  }

  function changeSidebar(): void {
    sidebarCollapsed = !sidebarCollapsed;
    void bindings.api.setPreference('sidebar.collapsed', String(sidebarCollapsed)).catch((error) => {
      addToast(`Não foi possível salvar a preferência: ${errorMessage(error)}`, 'error');
    });
  }

  function openPalette(): void {
    restoreFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    paletteOpen = true;
  }

  function closePalette(): void {
    paletteOpen = false;
    queueMicrotask(() => restoreFocus?.focus());
  }

  function openHelp(): void {
    restoreFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    helpOpen = true;
  }

  function closeHelp(): void {
    helpOpen = false;
    queueMicrotask(() => restoreFocus?.focus());
  }

  function openAddTool(): void {
    restoreFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    addToolOpen = true;
  }

  function closeAddTool(): void {
    addToolOpen = false;
    queueMicrotask(() => restoreFocus?.focus());
  }

  function openPreferences(): void {
    restoreFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    preferencesOpen = true;
  }

  function closePreferences(): void {
    preferencesOpen = false;
    queueMicrotask(() => restoreFocus?.focus());
  }

  async function handleToolAdded(added: Tool): Promise<void> {
    addToolOpen = false;
    try {
      snapshot = await bindings.api.listTools();
      await refreshOrganization();
      selectedId = added.id;
      page = 'catalog';
      addToast('Ferramenta adicionada ao catálogo.', 'success');
    } catch (error) {
      addToast(`Ferramenta adicionada, mas não foi possível atualizar o catálogo: ${errorMessage(error)}`, 'error');
      page = 'catalog';
    }
  }

  async function handleToolUpdated(): Promise<void> {
    try {
      snapshot = await bindings.api.listTools();
      await refreshOrganization();
      addToast('Ficha atualizada.', 'success');
    } catch (error) {
      addToast(`Não foi possível atualizar o catálogo: ${errorMessage(error)}`, 'error');
    }
  }

  async function handleToolRemoved(): Promise<void> {
    selectedId = null;
    page = 'catalog';
    try {
      snapshot = await bindings.api.listTools();
      await refreshOrganization();
      await refreshRecents();
      addToast('Ferramenta removida do catálogo.', 'success');
    } catch (error) {
      addToast(`Não foi possível atualizar o catálogo: ${errorMessage(error)}`, 'error');
    }
  }

  function openTool(id: string): void {
    selectedId = id;
    page = 'catalog';
    void bindings.api.markToolOpened(id).then(refreshRecents).catch(() => {
      // Recentes são opcionais; não bloquear a abertura.
    });
  }

  function goCatalog(): void {
    selectedId = null;
    page = 'catalog';
  }

  function handleGlobalKeydown(event: KeyboardEvent): void {
    const target = event.target;
    const isTyping =
      target instanceof HTMLElement &&
      (target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName));
    if ((event.ctrlKey || event.metaKey) && event.key.toLocaleLowerCase() === 'k') {
      event.preventDefault();
      if (paletteOpen) closePalette();
      else openPalette();
      return;
    }
    if (paletteOpen || helpOpen || addToolOpen || preferencesOpen) {
      if (event.key === 'Escape') {
        if (paletteOpen) closePalette();
        else if (helpOpen) closeHelp();
        else if (addToolOpen) closeAddTool();
        else closePreferences();
      }
      return;
    }
    if (!isTyping && event.key === '?') {
      event.preventDefault();
      openHelp();
      return;
    }
    if (isTyping) return;
    if (pendingG && event.key.toLocaleLowerCase() === 'h') {
      pendingG = false;
      if (pendingGTimer) clearTimeout(pendingGTimer);
      goCatalog();
      return;
    }
    if (event.key.toLocaleLowerCase() === 'g') {
      pendingG = true;
      if (pendingGTimer) clearTimeout(pendingGTimer);
      pendingGTimer = setTimeout(() => (pendingG = false), 900);
    } else {
      pendingG = false;
    }
  }
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

<div class={sidebarCollapsed ? 'shell collapsed' : 'shell'}>
  <aside class="sidebar" aria-label="Navegação principal">
    <div class="brand">
      <span class="brand-mark" aria-hidden="true"><Boxes size={19} /></span>
      {#if !sidebarCollapsed}<span class="brand-name">JysNexus</span>{/if}
    </div>
    <nav class="side-nav" aria-label="Seções">
      <button class={!selectedId && page === 'catalog' ? 'nav-item active' : 'nav-item'} type="button" aria-current={!selectedId && page === 'catalog' ? 'page' : undefined} onclick={goCatalog} title={sidebarCollapsed ? 'Catálogo' : undefined}>
        <Wrench size={17} aria-hidden="true" />{#if !sidebarCollapsed}<span>Catálogo</span>{/if}
      </button>
      <button class={page === 'problems' && !selectedId ? 'nav-item active' : 'nav-item'} type="button" aria-current={page === 'problems' && !selectedId ? 'page' : undefined} onclick={() => { selectedId = null; page = 'problems'; }} title={sidebarCollapsed ? 'Problemas' : undefined}>
        <TriangleAlert size={17} aria-hidden="true" />{#if !sidebarCollapsed}<span>Problemas</span>{/if}
        {#if issueCount}<span class="issue-count" aria-label={`${issueCount} problemas`}>{issueCount}</span>{/if}
      </button>
      {#if orphanCount}
        <button class={page === 'orphans' && !selectedId ? 'nav-item active' : 'nav-item'} type="button" aria-current={page === 'orphans' && !selectedId ? 'page' : undefined} onclick={() => { selectedId = null; page = 'orphans'; }} title={sidebarCollapsed ? 'Órfãos' : undefined}>
          <ArchiveRestore size={17} aria-hidden="true" />{#if !sidebarCollapsed}<span>Órfãos</span>{/if}
          <span class="issue-count orphan-count" aria-label={`${orphanCount} órfãos`}>{orphanCount}</span>
        </button>
      {/if}
    </nav>
    <button class="nav-item add-tool" type="button" onclick={openAddTool} title={sidebarCollapsed ? 'Adicionar ferramenta' : undefined}>
      <Plus size={17} aria-hidden="true" />{#if !sidebarCollapsed}<span>Adicionar ferramenta</span>{/if}
    </button>
    <div class="sidebar-bottom">
      <button class="nav-item help-link" type="button" onclick={openPreferences} title={sidebarCollapsed ? 'Preferências' : undefined}>
        <Settings size={17} aria-hidden="true" />{#if !sidebarCollapsed}<span>Preferências</span>{/if}
      </button>
      <button class="nav-item help-link" type="button" onclick={openHelp} title={sidebarCollapsed ? 'Atalhos de teclado' : undefined}>
        <CircleHelp size={17} aria-hidden="true" />{#if !sidebarCollapsed}<span>Atalhos de teclado</span>{/if}
      </button>
      <button class="nav-item collapse-control" type="button" onclick={changeSidebar} aria-label={sidebarCollapsed ? 'Expandir menu lateral' : 'Recolher menu lateral'}>
        {#if sidebarCollapsed}<PanelLeftOpen size={17} aria-hidden="true" />{:else}<PanelLeftClose size={17} aria-hidden="true" />{/if}
        {#if !sidebarCollapsed}<span>Recolher menu</span>{/if}
      </button>
      {#if !sidebarCollapsed}<p class="sidebar-foot">JysNexus · v2</p>{/if}
    </div>
  </aside>

  <div class="workspace">
    <header class="topbar">
      <div class="topbar-context">
        <span class="topbar-mark"><Boxes size={15} aria-hidden="true" /></span>
        <span>{selectedId && activeTool ? activeTool.name : page === 'problems' ? 'Problemas' : page === 'orphans' ? 'Órfãos' : 'Catálogo'}</span>
      </div>
      <div class="topbar-actions">
        <button class="search-trigger" type="button" onclick={openPalette} aria-label="Buscar ferramentas e ações (Ctrl K)">
          <Search size={15} aria-hidden="true" /><span>Buscar ferramentas…</span><kbd><Command size={10} /> K</kbd>
        </button>
        <button class="help-trigger" type="button" aria-label="Atalhos de teclado" onclick={openHelp}>?</button>
        <button class="button primary" type="button" onclick={openAddTool}><Plus size={15} aria-hidden="true" /> Adicionar ferramenta</button>
      </div>
    </header>

    <main class="main-content">
      {#if loading}
        <div class="loading-state" role="status"><span class="spinner"></span><strong>Carregando catálogo…</strong><span>Preparando as ferramentas registradas.</span></div>
      {:else if loadError && !snapshot}
        <div class="error-state" role="alert"><CircleHelp size={28} /><h2>Não foi possível carregar o catálogo</h2><p>{loadError}</p><button class="button primary" type="button" onclick={initialize}>Tentar novamente</button></div>
      {:else if selectedId}
        {#if activeTool}
          <ToolDetail
            tool={activeTool}
            {organization}
            tools={snapshot?.tools ?? []}
            {bindings}
            onBack={goCatalog}
            onToast={addToast}
            onOrgChange={applyOrganization}
            onToolUpdated={handleToolUpdated}
            onToolRemoved={handleToolRemoved}
          />
        {:else}
          <div class="error-state"><h2>Ferramenta não encontrada</h2><p>Ela pode ter sido removida do catálogo.</p><button type="button" class="button secondary" onclick={goCatalog}>Voltar ao catálogo</button></div>
        {/if}
      {:else if page === 'problems'}
        <Problems issues={allIssues} busy={scanning} onRescan={rescan} />
      {:else if page === 'orphans'}
        <Orphans
          orphans={organization?.orphans ?? []}
          tools={snapshot?.tools ?? []}
          {bindings}
          onOrgChange={applyOrganization}
          onToast={addToast}
        />
      {:else}
        <Catalog
          tools={snapshot?.tools ?? []}
          issues={allIssues}
          {organization}
          {recents}
          {bindings}
          onOpen={openTool}
          onOrgChange={applyOrganization}
          onToast={addToast}
        />
      {/if}
    </main>
  </div>
</div>

<div class="toast-region" aria-live="polite" aria-relevant="additions text" aria-label="Notificações">
  {#each toasts as toast (toast.id)}
    <div class="toast" data-kind={toast.kind} role={toast.kind === 'error' ? 'alert' : 'status'}>{toast.message}</div>
  {/each}
</div>

{#if paletteOpen && snapshot}
  <CommandPalette
    tools={snapshot.tools}
    {organization}
    searchCatalog={(query, includeArchived) => bindings.api.searchCatalog(query, includeArchived)}
    onClose={closePalette}
    onOpenTool={(id) => { openTool(id); closePalette(); }}
    actions={[
      { id: 'rescan', title: 'Reescanear ferramentas', detail: 'Atualizar o catálogo local', icon: 'rescan', run: () => { closePalette(); void rescan(); } },
      { id: 'add-tool', title: 'Adicionar ferramenta', detail: 'Catalogar uma pasta existente no computador', icon: 'new', run: () => { closePalette(); openAddTool(); } },
      { id: 'problems', title: 'Ir para Problemas', detail: 'Ver erros e avisos do catálogo', icon: 'problems', run: () => { closePalette(); selectedId = null; page = 'problems'; } },
    ]}
  />
{/if}
{#if preferencesOpen}
  <PreferencesDialog {bindings} onClose={closePreferences} onToast={addToast} />
{/if}
{#if helpOpen}<KeyboardHelp onClose={closeHelp} />{/if}
{#if addToolOpen}
  <AddToolDialog {bindings} onClose={closeAddTool} onSaved={handleToolAdded} />
{/if}

<style>
  .shell { display: flex; width: 100%; height: 100vh; overflow: hidden; background: radial-gradient(1000px 450px at 80% -15%, rgba(139,92,246,.1), transparent 60%), var(--color-bg); }
  .sidebar { z-index: 2; display: flex; width: var(--sidebar-width); flex: 0 0 auto; flex-direction: column; padding: 16px 12px 12px; border-right: 1px solid var(--color-border); background: var(--color-bg-elevated); transition: width var(--transition-base); }
  .shell.collapsed .sidebar { width: var(--sidebar-width-collapsed); padding-right: 9px; padding-left: 9px; }
  .brand { display: flex; align-items: center; gap: 10px; min-height: 40px; padding: 0 5px; margin-bottom: 23px; white-space: nowrap; }
  .brand-mark { display: grid; place-items: center; width: 32px; height: 32px; flex: 0 0 auto; border-radius: 9px; background: linear-gradient(135deg, var(--color-accent-hover), var(--color-accent-strong)); color: white; box-shadow: 0 7px 20px rgba(124,58,237,.25); }
  .brand-name { font-size: 15px; font-weight: 700; letter-spacing: -.02em; }
  .side-nav { display: grid; gap: 5px; }
  .nav-item { display: flex; align-items: center; gap: 11px; width: 100%; min-height: 39px; padding: 0 10px; border: 1px solid transparent; border-radius: 8px; background: transparent; color: var(--color-text-muted); text-align: left; font-size: 12px; font-weight: 500; white-space: nowrap; }
  .nav-item:hover { background: var(--color-surface); color: var(--color-text); }
  .nav-item.active { border-color: rgba(139,92,246,.2); background: var(--color-accent-soft); color: var(--color-text); }
  :global(.nav-item > svg) { flex: 0 0 auto; }
  .nav-item span:not(.issue-count) { overflow: hidden; text-overflow: ellipsis; }
  .issue-count { display: grid; place-items: center; min-width: 18px; height: 18px; margin-left: auto; border-radius: 50%; background: var(--color-warning-soft); color: var(--color-warning); font-size: 9px; }
  .orphan-count { background: var(--color-accent-soft); color: var(--color-accent-hover); }
  .add-tool { margin-top: 14px; border-color: rgba(139,92,246,.18); color: var(--color-accent-hover); }
  .sidebar-bottom { display: grid; gap: 5px; margin-top: auto; }
  .sidebar-foot { padding: 9px 10px 2px; color: var(--color-text-faint); font-size: 10px; }
  .workspace { display: flex; min-width: 0; flex: 1; flex-direction: column; }
  .topbar { z-index: 1; display: flex; height: var(--topbar-height); flex: 0 0 auto; align-items: center; justify-content: space-between; gap: 15px; padding: 0 25px; border-bottom: 1px solid var(--color-border); background: rgba(15,17,23,.78); backdrop-filter: blur(8px); }
  .topbar-context { display: flex; align-items: center; gap: 9px; color: var(--color-text-muted); font-size: 12px; font-weight: 500; }
  .topbar-mark { display: grid; place-items: center; width: 25px; height: 25px; border: 1px solid var(--color-border); border-radius: 7px; color: var(--color-accent-hover); }
  .topbar-actions { display: flex; align-items: center; gap: 9px; }
  .search-trigger { display: flex; align-items: center; gap: 9px; width: clamp(180px, 26vw, 330px); min-height: 35px; padding: 0 10px; border: 1px solid var(--color-border); border-radius: 7px; background: var(--color-surface); color: var(--color-text-faint); text-align: left; font-size: 11px; }
  .search-trigger span { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  kbd { display: inline-flex; align-items: center; gap: 2px; padding: 3px 5px; border: 1px solid var(--color-border); border-radius: 4px; color: var(--color-text-faint); font-size: 9px; }
  .help-trigger { width: 32px; height: 32px; border: 1px solid var(--color-border); border-radius: 7px; background: transparent; color: var(--color-text-muted); }
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 7px; min-height: 35px; padding: 0 11px; border: 1px solid var(--color-border); border-radius: 7px; font-size: 11px; font-weight: 600; white-space: nowrap; }
  .button.primary { border-color: var(--color-accent); background: var(--color-accent); color: white; }
  .button.secondary { background: var(--color-surface); color: var(--color-text); }
  .button:hover:not(:disabled) { filter: brightness(1.08); }
  .main-content { min-height: 0; flex: 1; overflow: auto; }
  .loading-state, .error-state { display: grid; justify-items: center; gap: 10px; max-width: 500px; margin: 13vh auto 0; padding: 35px; color: var(--color-text-muted); text-align: center; }
  .loading-state strong, .error-state h2 { color: var(--color-text); font-size: 17px; }
  .loading-state > span:last-child, .error-state p { color: var(--color-text-faint); font-size: 12px; }
  :global(.error-state > svg) { color: var(--color-danger); }
  .spinner { width: 24px; height: 24px; border: 2px solid var(--color-border-strong); border-top-color: var(--color-accent-hover); border-radius: 50%; animation: spin .8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  .toast-region { position: fixed; z-index: 70; right: 18px; bottom: 18px; display: grid; justify-items: end; gap: 8px; width: min(360px, calc(100vw - 36px)); pointer-events: none; }
  .toast { width: fit-content; max-width: 100%; padding: 10px 13px; border: 1px solid var(--color-border-strong); border-radius: 9px; background: var(--color-surface-2); box-shadow: var(--shadow-md); color: var(--color-text); font-size: 11px; animation: toast-in .16s ease-out; }
  .toast[data-kind='success'] { border-color: rgba(52,211,153,.35); }
  .toast[data-kind='error'] { border-color: rgba(248,113,113,.4); color: #fecaca; }
  @keyframes toast-in { from { opacity: 0; transform: translateY(6px); } to { opacity: 1; transform: translateY(0); } }
  .sidebar { background: linear-gradient(180deg, rgba(139,92,246,.035), transparent 190px), var(--color-bg-elevated); }
  .brand { margin-bottom: 28px; }
  .brand-mark { box-shadow: var(--shadow-accent); }
  .nav-item { position: relative; min-height: 42px; border-radius: var(--radius-md); font-size: 13px; }
  .nav-item.active { box-shadow: inset 2px 0 var(--color-accent); }
  .nav-item:focus-visible { outline-offset: 1px; }
  .add-tool { min-height: 41px; margin-top: 18px; background: rgba(139,92,246,.07); }
  .add-tool:hover { border-color: rgba(139,92,246,.38); background: var(--color-accent-soft); color: var(--color-accent-hover); }
  .sidebar-bottom { gap: 4px; }
  .topbar { height: 68px; padding: 0 clamp(18px, 3vw, 36px); }
  .topbar-context { color: var(--color-text); font-size: 13px; }
  .topbar-mark { width: 28px; height: 28px; background: var(--color-accent-soft); border-color: rgba(139,92,246,.2); }
  .search-trigger { min-height: 38px; border-radius: 9px; background: rgba(23,26,34,.86); font-size: 12px; }
  .search-trigger:hover, .help-trigger:hover { border-color: var(--color-border-strong); background: var(--color-surface-2); color: var(--color-text); }
  .help-trigger { width: 36px; height: 36px; border-radius: 9px; }
  .button { min-height: 38px; border-radius: 9px; font-size: 12px; }
  .button.primary { box-shadow: 0 3px 12px rgba(139,92,246,.2); }
  .button.primary:hover:not(:disabled) { background: var(--color-accent-strong); filter: none; }
  .button.secondary:hover:not(:disabled) { border-color: var(--color-border-strong); background: var(--color-surface-2); }
  .loading-state, .error-state { padding: 42px; border: 1px solid var(--color-border); border-radius: 18px; background: rgba(23,26,34,.72); }
  .toast { padding: 11px 14px; border-radius: 11px; font-size: 12px; }
  @media(max-width: 960px) {
    .sidebar { width: var(--sidebar-width-collapsed); padding-right: 9px; padding-left: 9px; }
    .brand { justify-content: center; padding: 0; }
    .brand-name, .nav-item span:not(.issue-count), .sidebar-foot { display: none; }
    .nav-item { justify-content: center; padding: 0; }
    .issue-count { position: absolute; transform: translate(12px,-10px); margin: 0; }
    .topbar { padding: 0 17px; }
  }
  @media(max-width: 620px) {
    .topbar { height: 56px; padding: 0 10px; }
    .topbar-context { min-width: 0; overflow: hidden; font-size: 11px; text-overflow: ellipsis; white-space: nowrap; }
    .topbar-mark, .help-trigger, .search-trigger span, .search-trigger kbd, .topbar-actions > .button { display: none; }
    .search-trigger { justify-content: center; width: 38px; height: 36px; padding: 0; }
    :global(.search-trigger svg) { display: block; }
    .topbar-actions { gap: 6px; }
    .loading-state, .error-state { margin: 8vh 16px 0; padding: 28px 20px; }
  }
</style>
