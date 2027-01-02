<script lang="ts">
  import { onMount } from 'svelte';
  import {
    AppWindow,
    ArchiveRestore,
    ArrowDownToLine,
    Box,
    Boxes,
    ChevronRight,
    CircleHelp,
    Clock,
    Command,
    Folder,
    Layers,
    LayoutGrid,
    Package,
    PanelLeftClose,
    PanelLeftOpen,
    Plug,
    Plus,
    Search,
    Settings,
    Sparkles,
    Star,
    Terminal,
    TriangleAlert,
  } from 'lucide-svelte';
  import type {
    OrganizationView,
    PreferenceMap,
    RecentTool,
    Tool,
    ToolSnapshot,
    ToolStatus,
    ToolType,
    UpdateInfo,
    UserType,
  } from './lib/api';
  import { errorMessage } from './lib/api';
  import { defaultBindings, type AppBindings } from './lib/bindings';
  import { safeHexColor, toolTypeLabels, toolTypeValues, type CatalogView } from './lib/presentation';
  import AddToolDialog from './components/AddToolDialog.svelte';
  import BatchImportDialog from './components/BatchImportDialog.svelte';
  import Catalog from './components/Catalog.svelte';
  import CollectionsDialog from './components/CollectionsDialog.svelte';
  import CommandPalette from './components/CommandPalette.svelte';
  import IntegrationsView from './components/IntegrationsView.svelte';
  import KeyboardHelp from './components/KeyboardHelp.svelte';
  import OfficialStore from './components/OfficialStore.svelte';
  import Orphans from './components/Orphans.svelte';
  import PreferencesDialog from './components/PreferencesDialog.svelte';
  import Problems from './components/Problems.svelte';
  import ToolDetail from './components/ToolDetail.svelte';
  import UpdateDialog from './components/UpdateDialog.svelte';

  let { bindings = defaultBindings }: { bindings?: AppBindings } = $props();
  type Page = 'catalog' | 'official' | 'integrations' | 'problems' | 'orphans';
  type ModalKind = 'palette' | 'help' | 'add-tool' | 'batch-import' | 'preferences' | 'collections' | 'update';
  type Toast = { id: number; message: string; kind: 'success' | 'error' | 'info' };

  let snapshot = $state<ToolSnapshot | null>(null);
  let organization = $state<OrganizationView | null>(null);
  let recents = $state<RecentTool[]>([]);
  let availableUpdate = $state<UpdateInfo | null>(null);
  let appVersion = $state('');
  let loading = $state(true);
  let loadError = $state('');
  let scanning = $state(false);
  let page = $state<Page>('catalog');
  let catalogView = $state<CatalogView>({ kind: 'all' });
  let catalogFilterState = $state<{
    query: string;
    userFilter: UserType | 'all';
    statusFilter: ToolStatus | 'all';
    tagFilter: string;
    showArchived: boolean;
    sortBy: 'name' | 'status' | 'type' | 'recents';
    filtersOpen: boolean;
  }>({
    query: '',
    userFilter: 'all',
    statusFilter: 'all',
    tagFilter: 'all',
    showArchived: false,
    sortBy: 'name',
    filtersOpen: false,
  });
  let activeIntegrationCounts = $state<Record<string, number>>({});
  let selectedId = $state<string | null>(null);
  let sidebarCollapsed = $state(false);
  let activeModal = $state<ModalKind | null>(null);
  let droppedFolderPath = $state<string | null>(null);
  let toasts = $state<Toast[]>([]);
  let nextToastId = 0;
  let pendingG = false;
  let pendingGTimer: ReturnType<typeof setTimeout> | undefined;
  let restoreFocus: HTMLElement | null = null;

  let tools = $derived(snapshot?.tools ?? []);
  let activeTool = $derived(tools.find((tool) => tool.id === selectedId) ?? null);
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
  let collections = $derived(organization?.collections ?? []);

  let toolIds = $derived(new Set(tools.map((tool) => tool.id)));
  let favoriteCount = $derived(
    tools.filter((tool) => Boolean(organization?.tools[tool.id]?.favorite)).length,
  );
  let recentCount = $derived(
    recents.filter((item) => toolIds.has(item.toolId)).length,
  );
  let typeCounts = $derived.by(() => {
    const counts: Record<ToolType, number> = {
      app: 0,
      cli: 0,
      mcp: 0,
      skill: 0,
      other: 0,
    };
    for (const tool of tools) {
      counts[tool.type] += 1;
    }
    return counts;
  });
  let collectionCounts = $derived.by(() => {
    const counts: Record<string, number> = {};
    for (const tool of tools) {
      const assigned = organization?.tools[tool.id]?.collections ?? [];
      for (const id of assigned) {
        counts[id] = (counts[id] ?? 0) + 1;
      }
    }
    return counts;
  });

  function isViewActive(next: CatalogView): boolean {
    if (selectedId || page !== 'catalog') return false;
    if (catalogView.kind !== next.kind) return false;
    if (catalogView.kind === 'type' && next.kind === 'type') return catalogView.value === next.value;
    if (catalogView.kind === 'collection' && next.kind === 'collection') return catalogView.id === next.id;
    return true;
  }

  onMount(() => {
    void initialize();
    let disposed = false;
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
      onDragDrop: (paths) => {
        if (activeModal !== null || paths.length === 0) return;
        droppedFolderPath = paths[0];
        if (paths.length > 1) {
          addToast(
            `${paths.length} itens soltos: abrindo o primeiro para catalogação (use Importar em lote para uma pasta pai).`,
            'info',
          );
        }
        openModal('add-tool');
      },
    }).then((stop) => {
      if (disposed) stop();
      else unlisten = stop;
    }).catch((error) => {
      if (!disposed) {
        addToast(`Atualização automática indisponível: ${errorMessage(error)}`, 'info');
      }
    });
    return () => {
      disposed = true;
      unlisten?.();
      if (pendingGTimer) clearTimeout(pendingGTimer);
    };
  });

  async function initialize(): Promise<void> {
    try {
      const [preferences, current, org, recentList, version] = await Promise.all([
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
        bindings.api.getAppVersion().catch(() => ''),
      ]);
      sidebarCollapsed = preferences['sidebar.collapsed'] === 'true';
      snapshot = current;
      organization = org;
      recents = recentList;
      appVersion = version;
      loadError = '';
      void refreshActiveIntegrationCounts();
      void checkUpdatesSilently();
    } catch (error) {
      loadError = errorMessage(error);
    } finally {
      loading = false;
    }
  }

  async function checkUpdatesSilently(): Promise<void> {
    try {
      const update = await bindings.api.checkForUpdate();
      if (update) availableUpdate = update;
    } catch {
      // Falha de rede na checagem inicial é silenciosa para não interromper o uso.
    }
  }

  async function checkUpdatesManually(): Promise<void> {
    try {
      const update = await bindings.api.checkForUpdate();
      availableUpdate = update;
      if (update) {
        openModal('update');
      } else {
        addToast('Você já está na versão mais recente do JysNexus.', 'info');
      }
    } catch (error) {
      addToast(`Não foi possível verificar atualizações: ${errorMessage(error)}`, 'error');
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

  async function refreshActiveIntegrationCounts(): Promise<void> {
    try {
      const summaries = await bindings.api.listAllActivations();
      const next: Record<string, number> = {};
      for (const summary of summaries) {
        if (!summary.inCatalog) continue;
        const count = summary.activations.filter((item) => item.state === 'active').length;
        if (count > 0) next[summary.toolId] = count;
      }
      activeIntegrationCounts = next;
    } catch {
      // Indicador discreto; falha não interrompe a UI.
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

  function rememberFocus(): void {
    restoreFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  }

  function restoreLastFocus(): void {
    const target = restoreFocus;
    restoreFocus = null;
    queueMicrotask(() => {
      if (target?.isConnected && !document.querySelector('dialog[open]')) {
        target.focus();
      }
    });
  }

  function openModal(kind: ModalKind): void {
    if (!activeModal) rememberFocus();
    activeModal = kind;
  }

  function closeModal(): void {
    activeModal = null;
    droppedFolderPath = null;
    restoreLastFocus();
  }

  async function handleToolAdded(added: Tool): Promise<void> {
    activeModal = null;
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

  async function refreshCatalogAfterMutation(): Promise<void> {
    try {
      snapshot = await bindings.api.listTools();
      await refreshOrganization();
      await refreshRecents();
    } catch (error) {
      addToast(`Não foi possível atualizar o catálogo: ${errorMessage(error)}`, 'error');
    }
  }

  async function handleOfficialInstalled(_installed: Tool): Promise<void> {
    await refreshCatalogAfterMutation();
  }

  async function handleBatchImported(created: Tool[]): Promise<void> {
    activeModal = null;
    await refreshCatalogAfterMutation();
    page = 'catalog';
    selectedId = null;
    restoreLastFocus();
    addToast(
      `${created.length} ${created.length === 1 ? 'ferramenta importada' : 'ferramentas importadas'} para o catálogo.`,
      'success',
    );
  }

  function openTool(id: string): void {
    selectedId = id;
    page = 'catalog';
    void bindings.api.markToolOpened(id).then(refreshRecents).catch(() => {
      // Recentes são opcionais; não bloquear a abertura.
    });
  }

  function selectCatalogView(next: CatalogView): void {
    catalogView = next;
    selectedId = null;
    page = 'catalog';
  }

  function goCatalog(): void {
    selectedId = null;
    page = 'catalog';
    void refreshActiveIntegrationCounts();
  }

  function handleGlobalKeydown(event: KeyboardEvent): void {
    const target = event.target;
    const isTyping =
      target instanceof HTMLElement &&
      (target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName));
    const hasOpenDialog = activeModal !== null || Boolean(document.querySelector('dialog[open]'));
    if ((event.ctrlKey || event.metaKey) && event.key.toLocaleLowerCase() === 'k') {
      if (hasOpenDialog && activeModal !== 'palette') return;
      event.preventDefault();
      if (activeModal === 'palette') closeModal();
      else openModal('palette');
      return;
    }
    if ((event.ctrlKey || event.metaKey) && event.key === ',') {
      if (hasOpenDialog && activeModal !== 'preferences') return;
      event.preventDefault();
      if (activeModal === 'preferences') closeModal();
      else openModal('preferences');
      return;
    }
    if (hasOpenDialog) return;
    if ((event.ctrlKey || event.metaKey) && event.shiftKey && event.key.toLocaleLowerCase() === 'r') {
      event.preventDefault();
      void rescan();
      return;
    }
    if (!isTyping && event.key === '?') {
      event.preventDefault();
      openModal('help');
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
      <span class="brand-mark" aria-hidden="true"><Boxes size={18} /></span>
      {#if !sidebarCollapsed}<span class="brand-name">JysNexus</span>{/if}
    </div>

    <div class="sidebar-scroll">
      <nav class="side-section" aria-label="Visões">
        {#if !sidebarCollapsed}<p class="side-label">Visões</p>{/if}
        <button
          class={isViewActive({ kind: 'all' }) ? 'nav-item active' : 'nav-item'}
          type="button"
          aria-current={isViewActive({ kind: 'all' }) ? 'page' : undefined}
          onclick={() => selectCatalogView({ kind: 'all' })}
          title={sidebarCollapsed ? 'Todas' : undefined}
        >
          <LayoutGrid size={16} aria-hidden="true" />
          {#if !sidebarCollapsed}
            <span class="nav-text">Todas</span>
            <span class="nav-count">{tools.length}</span>
          {/if}
        </button>
        <button
          class={isViewActive({ kind: 'favorites' }) ? 'nav-item active' : 'nav-item'}
          type="button"
          aria-current={isViewActive({ kind: 'favorites' }) ? 'page' : undefined}
          onclick={() => selectCatalogView({ kind: 'favorites' })}
          title={sidebarCollapsed ? 'Favoritas' : undefined}
        >
          <Star size={16} aria-hidden="true" />
          {#if !sidebarCollapsed}
            <span class="nav-text">Favoritas</span>
            <span class="nav-count">{favoriteCount}</span>
          {/if}
        </button>
        <button
          class={isViewActive({ kind: 'recents' }) ? 'nav-item active' : 'nav-item'}
          type="button"
          aria-current={isViewActive({ kind: 'recents' }) ? 'page' : undefined}
          onclick={() => selectCatalogView({ kind: 'recents' })}
          title={sidebarCollapsed ? 'Recentes' : undefined}
        >
          <Clock size={16} aria-hidden="true" />
          {#if !sidebarCollapsed}
            <span class="nav-text">Recentes</span>
            <span class="nav-count">{recentCount}</span>
          {/if}
        </button>
        <button
          class={page === 'official' && !selectedId ? 'nav-item active' : 'nav-item'}
          type="button"
          aria-current={page === 'official' && !selectedId ? 'page' : undefined}
          onclick={() => { selectedId = null; page = 'official'; }}
          title={sidebarCollapsed ? 'Catálogo Oficial' : undefined}
        >
          <Package size={16} aria-hidden="true" />
          {#if !sidebarCollapsed}<span class="nav-text">Catálogo Oficial</span>{/if}
        </button>
        <button
          class={page === 'integrations' && !selectedId ? 'nav-item active' : 'nav-item'}
          type="button"
          aria-current={page === 'integrations' && !selectedId ? 'page' : undefined}
          onclick={() => { selectedId = null; page = 'integrations'; }}
          title={sidebarCollapsed ? 'Onde está ativo' : undefined}
        >
          <Layers size={16} aria-hidden="true" />
          {#if !sidebarCollapsed}<span class="nav-text">Onde está ativo</span>{/if}
        </button>
      </nav>

      <nav class="side-section" aria-label="Tipos">
        {#if !sidebarCollapsed}<p class="side-label">Tipos</p>{/if}
        {#each toolTypeValues as toolType (toolType)}
          <button
            class={isViewActive({ kind: 'type', value: toolType }) ? 'nav-item active' : 'nav-item'}
            type="button"
            aria-current={isViewActive({ kind: 'type', value: toolType }) ? 'page' : undefined}
            onclick={() => selectCatalogView({ kind: 'type', value: toolType })}
            title={sidebarCollapsed ? toolTypeLabels[toolType] : undefined}
          >
            {#if toolType === 'app'}
              <AppWindow size={16} aria-hidden="true" />
            {:else if toolType === 'cli'}
              <Terminal size={16} aria-hidden="true" />
            {:else if toolType === 'mcp'}
              <Plug size={16} aria-hidden="true" />
            {:else if toolType === 'skill'}
              <Sparkles size={16} aria-hidden="true" />
            {:else}
              <Box size={16} aria-hidden="true" />
            {/if}
            {#if !sidebarCollapsed}
              <span class="nav-text">{toolTypeLabels[toolType]}</span>
              <span class="nav-count">{typeCounts[toolType]}</span>
            {/if}
          </button>
        {/each}
      </nav>

      <nav class="side-section" aria-label="Coleções">
        {#if !sidebarCollapsed}
          <div class="side-label-row">
            <p class="side-label">Coleções</p>
            <button
              class="side-add-btn"
              type="button"
              aria-label="Gerenciar coleções"
              title="Gerenciar coleções"
              onclick={() => openModal('collections')}
              disabled={!organization}
            >
              <Plus size={14} aria-hidden="true" />
            </button>
          </div>
        {/if}
        {#each collections as collection (collection.id)}
          <button
            class={isViewActive({ kind: 'collection', id: collection.id }) ? 'nav-item active' : 'nav-item'}
            type="button"
            aria-current={isViewActive({ kind: 'collection', id: collection.id }) ? 'page' : undefined}
            onclick={() => selectCatalogView({ kind: 'collection', id: collection.id })}
            title={sidebarCollapsed ? collection.name : undefined}
          >
            <span
              class="collection-dot"
              style:background={safeHexColor(collection.color) ?? 'var(--color-accent)'}
              aria-hidden="true"
            ></span>
            {#if !sidebarCollapsed}
              <span class="nav-text">{collection.name}</span>
              <span class="nav-count">{collectionCounts[collection.id] ?? 0}</span>
            {/if}
          </button>
        {/each}
        {#if sidebarCollapsed}
          <button
            class="nav-item"
            type="button"
            aria-label="Gerenciar coleções"
            title="Gerenciar coleções"
            onclick={() => openModal('collections')}
            disabled={!organization}
          >
            <Folder size={16} aria-hidden="true" />
          </button>
        {:else if !collections.length}
          <button
            class="nav-empty-action"
            type="button"
            onclick={() => openModal('collections')}
            disabled={!organization}
          >
            Criar coleção…
          </button>
        {/if}
      </nav>
    </div>

    <div class="sidebar-bottom" aria-label="Manutenção">
      {#if availableUpdate}
        <button
          class="nav-item update-nav-item"
          type="button"
          onclick={() => openModal('update')}
          aria-label={`Atualização disponível: v${availableUpdate.version}`}
          title={sidebarCollapsed ? `Atualização disponível: v${availableUpdate.version}` : undefined}
        >
          <ArrowDownToLine size={16} aria-hidden="true" />
          {#if !sidebarCollapsed}
            <span class="nav-text">Atualizar</span>
            <span class="issue-count update-count">v{availableUpdate.version}</span>
          {:else}
            <span class="issue-count update-count" aria-hidden="true">!</span>
          {/if}
        </button>
      {/if}
      <button
        class={page === 'problems' && !selectedId ? 'nav-item active' : 'nav-item'}
        type="button"
        aria-current={page === 'problems' && !selectedId ? 'page' : undefined}
        onclick={() => { selectedId = null; page = 'problems'; }}
        title={sidebarCollapsed ? 'Problemas' : undefined}
      >
        <TriangleAlert size={16} aria-hidden="true" />
        {#if !sidebarCollapsed}<span class="nav-text">Problemas</span>{/if}
        {#if issueCount > 0}
          <span class="issue-count" aria-label={`${issueCount} problemas`}>{issueCount}</span>
        {/if}
      </button>
      {#if orphanCount > 0}
        <button
          class={page === 'orphans' && !selectedId ? 'nav-item active' : 'nav-item'}
          type="button"
          aria-current={page === 'orphans' && !selectedId ? 'page' : undefined}
          onclick={() => { selectedId = null; page = 'orphans'; }}
          title={sidebarCollapsed ? 'Órfãos' : undefined}
        >
          <ArchiveRestore size={16} aria-hidden="true" />
          {#if !sidebarCollapsed}<span class="nav-text">Órfãos</span>{/if}
          <span class="issue-count orphan-count" aria-label={`${orphanCount} órfãos`}>{orphanCount}</span>
        </button>
      {/if}
      <button
        class="nav-item"
        type="button"
        onclick={() => openModal('preferences')}
        title={sidebarCollapsed ? 'Preferências' : undefined}
      >
        <Settings size={16} aria-hidden="true" />
        {#if !sidebarCollapsed}<span class="nav-text">Preferências</span>{/if}
      </button>
      <button
        class="nav-item"
        type="button"
        onclick={() => openModal('help')}
        title={sidebarCollapsed ? 'Atalhos de teclado' : undefined}
      >
        <CircleHelp size={16} aria-hidden="true" />
        {#if !sidebarCollapsed}<span class="nav-text">Atalhos de teclado</span>{/if}
      </button>
      <button
        class="nav-item collapse-control"
        type="button"
        onclick={changeSidebar}
        aria-label={sidebarCollapsed ? 'Expandir menu lateral' : 'Recolher menu lateral'}
        title={sidebarCollapsed ? 'Expandir menu' : undefined}
      >
        {#if sidebarCollapsed}
          <PanelLeftOpen size={16} aria-hidden="true" />
        {:else}
          <PanelLeftClose size={16} aria-hidden="true" />
          <span class="nav-text">Recolher menu</span>
        {/if}
      </button>
      {#if !sidebarCollapsed && appVersion}
        <p class="sidebar-version">v{appVersion}</p>
      {/if}
    </div>
  </aside>

  <div class="workspace">
    <header class="topbar">
      <div class="topbar-context">
        <span class="topbar-mark" aria-hidden="true"><Boxes size={15} /></span>
        {#if selectedId && activeTool}
          <nav class="breadcrumb" aria-label="Navegação de contexto">
            <button class="breadcrumb-link" type="button" onclick={goCatalog}>Catálogo</button>
            <ChevronRight size={14} aria-hidden="true" />
            <span class="breadcrumb-current" aria-current="page">{activeTool.name}</span>
          </nav>
        {:else}
          <span class="context-label">
            {page === 'official'
              ? 'Catálogo Oficial'
              : page === 'integrations'
                ? 'Onde está ativo'
                : page === 'problems'
                  ? 'Problemas'
                  : page === 'orphans'
                    ? 'Órfãos'
                    : 'Catálogo'}
          </span>
        {/if}
      </div>
      <div class="topbar-actions">
        <button class="search-trigger" type="button" onclick={() => openModal('palette')} aria-label="Buscar ferramentas e ações (Ctrl K)">
          <Search size={15} aria-hidden="true" /><span>Buscar ferramentas…</span><kbd><Command size={10} /> K</kbd>
        </button>
        <button class="button primary" type="button" onclick={() => openModal('add-tool')}>
          <Plus size={15} aria-hidden="true" /> Adicionar ferramenta
        </button>
      </div>
    </header>

    <main class="main-content">
      {#if loading}
        <div class="loading-state" role="status"><span class="spinner"></span><strong>Carregando catálogo…</strong><span>Preparando as ferramentas registradas.</span></div>
      {:else if loadError && !snapshot}
        <div class="error-state" role="alert"><CircleHelp size={28} /><h2>Não foi possível carregar o catálogo</h2><p>{loadError}</p><button class="button primary" type="button" onclick={initialize}>Tentar novamente</button></div>
      {:else if selectedId}
        {#if activeTool}
          {#key activeTool.id}
            <ToolDetail
              tool={activeTool}
              {organization}
              {tools}
              {bindings}
              onBack={goCatalog}
              onOpenTool={openTool}
              onOpenPreferences={() => openModal('preferences')}
              onToast={addToast}
              onOrgChange={applyOrganization}
              onToolUpdated={handleToolUpdated}
              onToolRemoved={handleToolRemoved}
            />
          {/key}
        {:else}
          <div class="error-state"><h2>Ferramenta não encontrada</h2><p>Ela pode ter sido removida do catálogo.</p><button type="button" class="button secondary" onclick={goCatalog}>Voltar ao catálogo</button></div>
        {/if}
      {:else if page === 'official'}
        <OfficialStore
          {bindings}
          onOpenTool={openTool}
          onInstalled={handleOfficialInstalled}
          onToast={addToast}
        />
      {:else if page === 'integrations'}
        <IntegrationsView
          {bindings}
          onOpenTool={openTool}
          onToast={addToast}
        />
      {:else if page === 'problems'}
        <Problems
          issues={allIssues}
          {tools}
          {bindings}
          busy={scanning}
          onRescan={rescan}
          onOpenTool={openTool}
          onCatalogChanged={refreshCatalogAfterMutation}
          onToast={addToast}
        />
      {:else if page === 'orphans'}
        <Orphans
          orphans={organization?.orphans ?? []}
          {tools}
          {bindings}
          onOrgChange={applyOrganization}
          onToast={addToast}
        />
      {:else}
        <Catalog
          {tools}
          issues={allIssues}
          {organization}
          {recents}
          {bindings}
          view={catalogView}
          filterState={catalogFilterState}
          onFilterStateChange={(next) => (catalogFilterState = next)}
          {activeIntegrationCounts}
          onOpen={openTool}
          onAddTool={() => openModal('add-tool')}
          onOpenOfficial={() => { selectedId = null; page = 'official'; }}
          onOpenBatchImport={() => openModal('batch-import')}
          onManageCollections={() => openModal('collections')}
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

{#if activeModal === 'palette' && snapshot}
  <CommandPalette
    tools={snapshot.tools}
    {organization}
    searchCatalog={(query, includeArchived) => bindings.api.searchCatalog(query, includeArchived)}
    onClose={closeModal}
    onOpenTool={(id) => { openTool(id); closeModal(); }}
    onOpenToolFolder={(id) => {
      void bindings.api.openToolFolder(id).catch((error) => {
        addToast(`Não foi possível abrir a pasta: ${errorMessage(error)}`, 'error');
      });
    }}
    onSelectCollection={(collectionId) => {
      selectCatalogView({ kind: 'collection', id: collectionId });
      closeModal();
    }}
    actions={[
      { id: 'rescan', title: 'Reescanear ferramentas', detail: 'Atualizar o catálogo local', icon: 'rescan', run: () => { closeModal(); void rescan(); } },
      { id: 'add-tool', title: 'Adicionar ferramenta', detail: 'Catalogar uma pasta existente no computador', icon: 'new', run: () => openModal('add-tool') },
      { id: 'batch-import', title: 'Importar ferramentas em lote', detail: 'Inspecionar e importar várias subpastas de uma vez', icon: 'batch', run: () => openModal('batch-import') },
      { id: 'official', title: 'Ir para Catálogo Oficial', detail: 'Instalar ferramentas e skills curadas', icon: 'store', run: () => { closeModal(); selectedId = null; page = 'official'; } },
      { id: 'integrations', title: 'Ir para Onde está ativo', detail: 'Ver integrações MCP e skills por agente', icon: 'integrations', run: () => { closeModal(); selectedId = null; page = 'integrations'; } },
      { id: 'problems', title: 'Ir para Problemas', detail: 'Ver erros e avisos do catálogo', icon: 'problems', run: () => { closeModal(); selectedId = null; page = 'problems'; } },
      { id: 'preferences', title: 'Abrir Preferências', detail: 'Pastas vigiadas, backup e atalhos', icon: 'prefs', run: () => openModal('preferences') },
      { id: 'check-updates', title: 'Verificar atualizações', detail: 'Buscar nova versão do JysNexus', icon: 'update', run: () => { closeModal(); void checkUpdatesManually(); } },
    ]}
  />
{/if}
{#if activeModal === 'collections' && organization}
  <CollectionsDialog
    {organization}
    {bindings}
    onClose={closeModal}
    onOrgChange={applyOrganization}
    onToast={addToast}
  />
{/if}
{#if activeModal === 'preferences'}
  <PreferencesDialog
    {bindings}
    {availableUpdate}
    onUpdateFound={(update) => { availableUpdate = update; }}
    onOpenUpdate={() => openModal('update')}
    onCatalogChanged={refreshCatalogAfterMutation}
    onClose={closeModal}
    onToast={addToast}
  />
{/if}
{#if activeModal === 'update' && availableUpdate}
  <UpdateDialog update={availableUpdate} {bindings} onClose={closeModal} />
{/if}
{#if activeModal === 'help'}<KeyboardHelp onClose={closeModal} />{/if}
{#if activeModal === 'add-tool'}
  <AddToolDialog
    {bindings}
    initialFolderPath={droppedFolderPath}
    onClose={closeModal}
    onSaved={handleToolAdded}
    onOpenBatchImport={() => {
      droppedFolderPath = null;
      openModal('batch-import');
    }}
  />
{/if}
{#if activeModal === 'batch-import'}
  <BatchImportDialog
    {bindings}
    onClose={closeModal}
    onImported={handleBatchImported}
  />
{/if}

<style>
  .shell {
    display: flex;
    width: 100%;
    height: 100vh;
    overflow: hidden;
    background: radial-gradient(1000px 450px at 80% -15%, rgba(139, 92, 246, 0.1), transparent 60%), var(--color-bg);
  }

  .sidebar {
    z-index: 2;
    display: flex;
    width: var(--sidebar-width);
    flex: 0 0 auto;
    flex-direction: column;
    padding: 16px 12px 12px;
    border-right: 1px solid var(--color-border);
    background: linear-gradient(180deg, rgba(139, 92, 246, 0.035), transparent 190px), var(--color-bg-elevated);
    transition: width var(--transition-base);
  }

  .shell.collapsed .sidebar {
    width: var(--sidebar-width-collapsed);
    padding-right: 9px;
    padding-left: 9px;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 40px;
    padding: 0 5px;
    margin-bottom: 18px;
    white-space: nowrap;
  }

  .brand-mark {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    flex: 0 0 auto;
    border-radius: 9px;
    background: linear-gradient(135deg, var(--color-accent-hover), var(--color-accent-strong));
    color: white;
    box-shadow: var(--shadow-accent);
  }

  .brand-name {
    font-size: 15px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  .sidebar-scroll {
    display: flex;
    flex: 1;
    min-height: 0;
    flex-direction: column;
    gap: 18px;
    overflow-y: auto;
    padding-right: 2px;
  }

  .side-section {
    display: grid;
    gap: 2px;
  }

  .side-label-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-right: 4px;
  }

  .side-label {
    padding: 0 10px 4px;
    color: var(--color-text-muted);
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  .side-add-btn {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    margin-bottom: 2px;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--color-text-muted);
  }

  .side-add-btn:hover:not(:disabled) {
    border-color: var(--color-border);
    background: var(--color-surface);
    color: var(--color-text);
  }

  .side-add-btn:disabled {
    opacity: 0.45;
  }

  .nav-item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 36px;
    padding: 0 10px;
    border: 1px solid transparent;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--color-text-muted);
    text-align: left;
    font-size: 13px;
    font-weight: 500;
    white-space: nowrap;
  }

  .nav-item:hover:not(:disabled) {
    background: var(--color-surface);
    color: var(--color-text);
  }

  .nav-item.active {
    border-color: rgba(139, 92, 246, 0.22);
    background: var(--color-accent-soft);
    color: var(--color-text);
    box-shadow: inset 2px 0 var(--color-accent);
  }

  .nav-item:focus-visible {
    outline-offset: 1px;
  }

  :global(.nav-item > svg) {
    flex: 0 0 auto;
  }

  .nav-text {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nav-count {
    margin-left: auto;
    color: var(--color-text-muted);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }

  .nav-item.active .nav-count {
    color: var(--color-accent-hover);
  }

  .collection-dot {
    width: 8px;
    height: 8px;
    margin: 0 4px;
    flex: 0 0 auto;
    border-radius: var(--radius-full);
  }

  .nav-empty-action {
    margin: 2px 4px 0;
    padding: 6px 8px;
    border: 1px dashed var(--color-border);
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--color-text-muted);
    text-align: left;
    font-size: 12px;
  }

  .nav-empty-action:hover:not(:disabled) {
    border-color: var(--color-border-strong);
    color: var(--color-text);
  }

  .issue-count {
    display: grid;
    place-items: center;
    min-width: 18px;
    height: 18px;
    margin-left: auto;
    padding: 0 5px;
    border-radius: var(--radius-full);
    background: var(--color-warning-soft);
    color: var(--color-warning);
    font-size: 10px;
    font-weight: 600;
  }

  .orphan-count {
    background: var(--color-accent-soft);
    color: var(--color-accent-hover);
  }

  .update-nav-item {
    border-color: rgba(139, 92, 246, 0.28);
    background: var(--color-accent-soft);
    color: var(--color-text);
  }

  .update-nav-item:hover:not(:disabled) {
    border-color: rgba(139, 92, 246, 0.48);
    background: rgba(139, 92, 246, 0.22);
    color: var(--color-text);
  }

  .update-count {
    background: rgba(139, 92, 246, 0.22);
    color: var(--color-accent-hover);
  }

  .sidebar-bottom {
    display: grid;
    gap: 2px;
    margin-top: 12px;
    padding-top: 12px;
    border-top: 1px solid var(--color-border);
  }

  .sidebar-version {
    margin: 6px 10px 0;
    color: var(--color-text-muted);
    font: 11px var(--font-mono);
  }

  .shell.collapsed .brand {
    justify-content: center;
    padding: 0;
  }

  .shell.collapsed .nav-item {
    justify-content: center;
    padding: 0;
  }

  .shell.collapsed .issue-count {
    position: absolute;
    transform: translate(11px, -10px);
    margin: 0;
    min-width: 16px;
    height: 16px;
    padding: 0 4px;
    font-size: 9px;
  }

  .workspace {
    display: flex;
    min-width: 0;
    flex: 1;
    flex-direction: column;
  }

  .topbar {
    z-index: 1;
    display: flex;
    height: var(--topbar-height);
    flex: 0 0 auto;
    align-items: center;
    justify-content: space-between;
    gap: 15px;
    padding: 0 clamp(18px, 3vw, 36px);
    border-bottom: 1px solid var(--color-border);
    background: rgba(15, 17, 23, 0.78);
    backdrop-filter: blur(8px);
  }

  .topbar-context {
    display: flex;
    min-width: 0;
    align-items: center;
    gap: 9px;
    color: var(--color-text);
    font-size: 13px;
    font-weight: 500;
  }

  .topbar-mark {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    flex: 0 0 auto;
    border: 1px solid rgba(139, 92, 246, 0.2);
    border-radius: 7px;
    background: var(--color-accent-soft);
    color: var(--color-accent-hover);
  }

  .breadcrumb {
    display: flex;
    min-width: 0;
    align-items: center;
    gap: 6px;
  }

  :global(.breadcrumb > svg) {
    flex: 0 0 auto;
    color: var(--color-text-muted);
  }

  .breadcrumb-link {
    padding: 3px 6px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--color-text-muted);
    font-size: 13px;
    font-weight: 500;
  }

  .breadcrumb-link:hover {
    background: var(--color-surface);
    color: var(--color-text);
  }

  .breadcrumb-current,
  .context-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .topbar-actions {
    display: flex;
    flex: 0 0 auto;
    align-items: center;
    gap: 9px;
  }

  .search-trigger {
    display: flex;
    align-items: center;
    gap: 9px;
    width: clamp(180px, 26vw, 330px);
    min-height: 38px;
    padding: 0 11px;
    border: 1px solid var(--color-border);
    border-radius: 9px;
    background: rgba(23, 26, 34, 0.86);
    color: var(--color-text-muted);
    text-align: left;
    font-size: 12px;
  }

  .search-trigger:hover {
    border-color: var(--color-border-strong);
    background: var(--color-surface-2);
    color: var(--color-text);
  }

  .search-trigger span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  kbd {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 2px 5px;
    border: 1px solid var(--color-border-strong);
    border-radius: 4px;
    color: var(--color-text-muted);
    font-size: 10px;
  }

  .button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    min-height: 38px;
    padding: 0 13px;
    border: 1px solid var(--color-border);
    border-radius: 9px;
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
  }

  .button.primary {
    border-color: var(--color-accent-strong);
    background: var(--color-accent-strong);
    color: #ffffff;
    box-shadow: 0 3px 12px rgba(124, 58, 237, 0.28);
  }

  .button.primary:hover:not(:disabled) {
    filter: brightness(1.1);
  }

  .button.secondary {
    background: var(--color-surface);
    color: var(--color-text);
  }

  .button.secondary:hover:not(:disabled) {
    border-color: var(--color-border-strong);
    background: var(--color-surface-2);
  }

  .main-content {
    min-height: 0;
    flex: 1;
    overflow: auto;
  }

  .loading-state,
  .error-state {
    display: grid;
    justify-items: center;
    gap: 10px;
    max-width: 500px;
    margin: 13vh auto 0;
    padding: 42px;
    border: 1px solid var(--color-border);
    border-radius: 18px;
    background: rgba(23, 26, 34, 0.72);
    color: var(--color-text-muted);
    text-align: center;
  }

  .loading-state strong,
  .error-state h2 {
    color: var(--color-text);
    font-size: 17px;
  }

  .loading-state > span:last-child,
  .error-state p {
    color: var(--color-text-muted);
    font-size: 12px;
  }

  :global(.error-state > svg) {
    color: var(--color-danger);
  }

  .spinner {
    width: 24px;
    height: 24px;
    border: 2px solid var(--color-border-strong);
    border-top-color: var(--color-accent-hover);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  .toast-region {
    position: fixed;
    z-index: 70;
    right: 18px;
    bottom: 18px;
    display: grid;
    justify-items: end;
    gap: 8px;
    width: min(360px, calc(100vw - 36px));
    pointer-events: none;
  }

  .toast {
    width: fit-content;
    max-width: 100%;
    padding: 11px 14px;
    border: 1px solid var(--color-border-strong);
    border-radius: 11px;
    background: var(--color-surface-2);
    box-shadow: var(--shadow-md);
    color: var(--color-text);
    font-size: 12px;
    animation: toast-in 0.16s ease-out;
  }

  .toast[data-kind='success'] {
    border-color: rgba(52, 211, 153, 0.35);
  }

  .toast[data-kind='error'] {
    border-color: rgba(248, 113, 113, 0.4);
    color: #fecaca;
  }

  @keyframes toast-in {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @media (max-width: 960px) {
    .sidebar {
      width: var(--sidebar-width-collapsed);
      padding-right: 9px;
      padding-left: 9px;
    }

    .brand {
      justify-content: center;
      padding: 0;
    }

    .brand-name,
    .side-label,
    .side-label-row,
    .nav-text,
    .nav-count,
    .nav-empty-action {
      display: none;
    }

    .nav-item {
      justify-content: center;
      padding: 0;
    }

    .issue-count {
      position: absolute;
      transform: translate(11px, -10px);
      margin: 0;
    }

    .topbar {
      padding: 0 17px;
    }
  }

  @media (max-width: 620px) {
    .topbar {
      height: 56px;
      padding: 0 10px;
    }

    .topbar-context {
      font-size: 12px;
    }

    .topbar-mark,
    .search-trigger span,
    .search-trigger kbd,
    .topbar-actions > .button {
      display: none;
    }

    .search-trigger {
      justify-content: center;
      width: 38px;
      height: 36px;
      padding: 0;
    }

    .topbar-actions {
      gap: 6px;
    }

    .loading-state,
    .error-state {
      margin: 8vh 16px 0;
      padding: 28px 20px;
    }
  }
</style>
