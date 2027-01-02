<script lang="ts">
  import { untrack } from 'svelte';
  import {
    FolderOpen,
    FolderPlus,
    Package,
    Plus,
    RotateCcw,
    Search,
    SlidersHorizontal,
    Star,
    TriangleAlert,
  } from 'lucide-svelte';
  import type {
    OrganizationView,
    RecentTool,
    Tool,
    ToolIssue,
    ToolStatus,
    UserType,
  } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import { errorMessage } from '../lib/api';
  import {
    normalizeText,
    searchableToolText,
    toolStatusLabels,
    toolStatusValues,
    toolTypeLabels,
    type CatalogView,
  } from '../lib/presentation';

  let {
    tools,
    issues,
    organization,
    recents,
    bindings,
    view = { kind: 'all' },
    filterState,
    onFilterStateChange,
    activeIntegrationCounts = {},
    onOpen,
    onAddTool,
    onOpenOfficial,
    onOpenBatchImport,
    onManageCollections,
    onOrgChange,
    onToast,
  }: {
    tools: Tool[];
    issues: ToolIssue[];
    organization: OrganizationView | null;
    recents: RecentTool[];
    bindings: AppBindings;
    view?: CatalogView;
    filterState?: {
      query: string;
      userFilter: UserType | 'all';
      statusFilter: ToolStatus | 'all';
      tagFilter: string;
      showArchived: boolean;
      sortBy: 'name' | 'status' | 'type' | 'recents';
      filtersOpen: boolean;
    };
    onFilterStateChange?: (next: {
      query: string;
      userFilter: UserType | 'all';
      statusFilter: ToolStatus | 'all';
      tagFilter: string;
      showArchived: boolean;
      sortBy: 'name' | 'status' | 'type' | 'recents';
      filtersOpen: boolean;
    }) => void;
    activeIntegrationCounts?: Record<string, number>;
    onOpen: (id: string) => void;
    onAddTool: () => void;
    onOpenOfficial?: () => void;
    onOpenBatchImport?: () => void;
    onManageCollections?: () => void;
    onOrgChange: (view: OrganizationView) => void;
    onToast: (message: string, kind?: 'success' | 'error' | 'info') => void;
  } = $props();

  type SortBy = 'name' | 'status' | 'type' | 'recents';

  const initialFilter = untrack(() => filterState);
  let query = $state(initialFilter?.query ?? '');
  let userFilter = $state<UserType | 'all'>(initialFilter?.userFilter ?? 'all');
  let statusFilter = $state<ToolStatus | 'all'>(initialFilter?.statusFilter ?? 'all');
  let tagFilter = $state(initialFilter?.tagFilter ?? 'all');
  let showArchived = $state(initialFilter?.showArchived ?? false);
  let sortBy = $state<SortBy>(initialFilter?.sortBy ?? 'name');
  let filtersOpen = $state(initialFilter?.filtersOpen ?? false);
  let favoriteBusy = $state('');

  $effect(() => {
    onFilterStateChange?.({
      query,
      userFilter,
      statusFilter,
      tagFilter,
      showArchived,
      sortBy,
      filtersOpen,
    });
  });

  const entryFor = (id: string) => organization?.tools[id];
  const statusFor = (tool: Tool): ToolStatus => entryFor(tool.id)?.status ?? tool.status ?? 'development';
  const tagsFor = (tool: Tool): string[] => entryFor(tool.id)?.tags ?? tool.tags ?? [];
  const isFavorite = (id: string): boolean => Boolean(entryFor(id)?.favorite);
  const collectionName = (id: string): string =>
    organization?.collections.find((collection) => collection.id === id)?.name ?? id;

  let viewTitle = $derived.by(() => {
    switch (view.kind) {
      case 'all':
        return 'Todas as ferramentas';
      case 'favorites':
        return 'Favoritas';
      case 'recents':
        return 'Recentes';
      case 'type':
        return toolTypeLabels[view.value];
      case 'collection':
        return collectionName(view.id);
    }
  });

  let recentIds = $derived(new Set(recents.map((item) => item.toolId)));
  let allTags = $derived(
    [
      ...new Set([
        ...tools.flatMap((tool) => tool.tags),
        ...Object.values(organization?.tools ?? {}).flatMap((entry) => entry.tags),
      ]),
    ].sort((a, b) => a.localeCompare(b)),
  );

  let activeFilterCount = $derived(
    (userFilter !== 'all' ? 1 : 0) +
      (statusFilter !== 'all' ? 1 : 0) +
      (tagFilter !== 'all' ? 1 : 0) +
      (showArchived ? 1 : 0),
  );
  let hasActiveFilters = $derived(activeFilterCount > 0);
  let hasQueryOrFilters = $derived(Boolean(query.trim()) || hasActiveFilters);

  function normalizedText(tool: Tool): string {
    const entry = entryFor(tool.id);
    return normalizeText(
      [
        searchableToolText(tool),
        ...tagsFor(tool),
        ...(entry?.collections ?? []).map(collectionName),
        entry?.purpose ?? '',
        entry?.howTo ?? '',
        entry?.examples ?? '',
        entry?.notes ?? '',
        ...(entry?.pending ?? []).map((item) => item.text),
      ].join(' '),
    );
  }

  let viewTools = $derived.by(() => {
    switch (view.kind) {
      case 'all':
        return tools;
      case 'favorites':
        return tools.filter((tool) => isFavorite(tool.id));
      case 'recents': {
        const byId = new Map(tools.map((tool) => [tool.id, tool]));
        return recents
          .map((item) => byId.get(item.toolId))
          .filter((tool): tool is Tool => Boolean(tool));
      }
      case 'type':
        return tools.filter((tool) => tool.type === view.value);
      case 'collection':
        return tools.filter((tool) => Boolean(entryFor(tool.id)?.collections.includes(view.id)));
    }
  });

  const statusSortRank: Record<ToolStatus, number> = {
    ready: 0,
    development: 1,
    idea: 2,
    archived: 3,
  };

  let filtered = $derived.by(() => {
    const needle = normalizeText(query);
    const list = viewTools.filter((tool) => {
      const status = statusFor(tool);
      if (!showArchived && status === 'archived') return false;
      const textMatches = !needle || normalizedText(tool).includes(needle);
      const userMatches = userFilter === 'all' || tool.users.includes(userFilter);
      const statusMatches = statusFilter === 'all' || status === statusFilter;
      const tagMatches = tagFilter === 'all' || tagsFor(tool).includes(tagFilter);
      return textMatches && userMatches && statusMatches && tagMatches;
    });

    const recentRank = new Map(recents.map((item, idx) => [item.toolId, idx]));
    return [...list].sort((a, b) => {
      if (sortBy === 'status') {
        const diff = statusSortRank[statusFor(a)] - statusSortRank[statusFor(b)];
        if (diff !== 0) return diff;
      } else if (sortBy === 'type') {
        const diff = toolTypeLabels[a.type].localeCompare(toolTypeLabels[b.type], 'pt-BR');
        if (diff !== 0) return diff;
      } else if (sortBy === 'recents') {
        const ra = recentRank.get(a.id) ?? Number.MAX_SAFE_INTEGER;
        const rb = recentRank.get(b.id) ?? Number.MAX_SAFE_INTEGER;
        if (ra !== rb) return ra - rb;
      }
      return a.name.localeCompare(b.name, 'pt-BR');
    });
  });

  let resumeItems = $derived.by(() => {
    const seen = new Set<string>();
    const items: Array<{ tool: Tool; favorite: boolean }> = [];
    for (const tool of filtered) {
      if (isFavorite(tool.id) && !seen.has(tool.id)) {
        seen.add(tool.id);
        items.push({ tool, favorite: true });
      }
    }
    for (const recent of recents) {
      if (seen.has(recent.toolId)) continue;
      const tool = filtered.find((item) => item.id === recent.toolId);
      if (tool) {
        seen.add(tool.id);
        items.push({ tool, favorite: false });
      }
    }
    return items;
  });

  let showResume = $derived(
    view.kind === 'all' &&
      !query.trim() &&
      userFilter === 'all' &&
      statusFilter === 'all' &&
      tagFilter === 'all' &&
      !showArchived &&
      resumeItems.length > 0,
  );

  let countLabel = $derived(
    filtered.length === tools.length
      ? `${tools.length} ${tools.length === 1 ? 'ferramenta' : 'ferramentas'}`
      : `${filtered.length} de ${tools.length} ferramentas`,
  );

  const users: Array<UserType | 'all'> = ['all', 'human', 'agent'];
  const userNames: Record<(typeof users)[number], string> = {
    all: 'Todos',
    human: 'Humano',
    agent: 'Agente',
  };

  function selectStatus(value: ToolStatus | 'all'): void {
    statusFilter = value;
    if (value === 'archived') showArchived = true;
  }

  function clearFilters(): void {
    query = '';
    userFilter = 'all';
    statusFilter = 'all';
    tagFilter = 'all';
    showArchived = false;
  }

  function handleCardKey(event: KeyboardEvent, id: string): void {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      onOpen(id);
    }
  }

  async function toggleFavorite(tool: Tool): Promise<void> {
    favoriteBusy = tool.id;
    try {
      const nextView = await bindings.api.updateToolMeta(tool.id, { favorite: !isFavorite(tool.id) });
      onOrgChange(nextView);
    } catch (error) {
      onToast(`Não foi possível alterar o favorito: ${errorMessage(error)}`, 'error');
    } finally {
      favoriteBusy = '';
    }
  }

  function toolHasWarning(tool: Tool): boolean {
    return tool.warnings.length > 0 || issues.some((issue) => issue.toolId === tool.id);
  }
</script>

<section class="catalog" aria-labelledby="catalog-heading">
  <div class="section-heading">
    <div class="heading-copy">
      <h2 id="catalog-heading">{viewTitle}</h2>
      {#if view.kind === 'collection' && onManageCollections}
        <button class="manage-collections-link" type="button" onclick={onManageCollections}>
          <FolderOpen size={13} aria-hidden="true" /> Gerenciar coleções
        </button>
      {/if}
    </div>
    <span class="count">{countLabel}</span>
  </div>

  {#if organization?.error}
    <div class="org-error" role="alert">Arquivo de organização inválido: {organization.error}</div>
  {/if}

  {#if tools.length === 0}
    <div class="empty-state welcome">
      <span class="empty-icon" aria-hidden="true"><Plus size={22} /></span>
      <h3>Seu catálogo ainda está vazio</h3>
      <p>Adicione uma pasta local, importe várias de uma vez ou instale ferramentas do Catálogo Oficial.</p>
      <div class="empty-actions">
        <button class="empty-cta" type="button" onclick={onAddTool}>
          <Plus size={15} aria-hidden="true" /> Adicionar ferramenta
        </button>
        {#if onOpenOfficial}
          <button class="empty-secondary" type="button" onclick={onOpenOfficial}>
            <Package size={15} aria-hidden="true" /> Explorar Catálogo Oficial
          </button>
        {/if}
        {#if onOpenBatchImport}
          <button class="empty-secondary" type="button" onclick={onOpenBatchImport}>
            <FolderPlus size={15} aria-hidden="true" /> Importar em lote
          </button>
        {/if}
      </div>
    </div>
  {:else}
    {#if showResume}
      <section class="resume-strip" aria-labelledby="resume-heading">
        <span id="resume-heading" class="resume-label">Retomar</span>
        <div class="resume-list">
          {#each resumeItems as item (item.tool.id)}
            <button
              class="resume-pill"
              type="button"
              aria-label={`Abrir ${item.tool.name}${item.favorite ? ' (favorito)' : recentIds.has(item.tool.id) ? ' (recente)' : ''}`}
              onclick={() => onOpen(item.tool.id)}
            >
              {#if item.favorite}
                <Star size={12} fill="currentColor" aria-hidden="true" />
              {/if}
              <span>{item.tool.name}</span>
            </button>
          {/each}
        </div>
      </section>
    {/if}

    <div class="catalog-controls">
      <div class="catalog-toolbar">
        <label class="search-field">
          <Search size={15} aria-hidden="true" />
          <span class="sr-only">Filtrar nesta visão</span>
          <input bind:value={query} type="search" placeholder="Filtrar nesta visão…" />
        </label>

        <label class="sort-select">
          <span class="sr-only">Ordenar ferramentas</span>
          <select bind:value={sortBy} aria-label="Ordenar por">
            <option value="name">Nome (A–Z)</option>
            <option value="status">Status</option>
            <option value="type">Tipo</option>
            <option value="recents">Recentes</option>
          </select>
        </label>

        <button
          class="filters-toggle"
          type="button"
          aria-expanded={filtersOpen}
          aria-controls="catalog-filters-panel"
          onclick={() => (filtersOpen = !filtersOpen)}
        >
          <SlidersHorizontal size={15} aria-hidden="true" />
          <span>Filtros</span>
          {#if activeFilterCount > 0}
            <span class="filter-count">{activeFilterCount}</span>
          {/if}
        </button>

        {#if hasQueryOrFilters}
          <button class="clear-filters" type="button" onclick={clearFilters}>
            <RotateCcw size={13} aria-hidden="true" />
            <span>Limpar filtros</span>
          </button>
        {/if}
      </div>

      {#if filtersOpen}
        <div id="catalog-filters-panel" class="filters-panel">
          <div class="filter-group" aria-label="Filtrar por usuário">
            <span class="filter-label">Usuário</span>
            {#each users as user}
              <button
                type="button"
                class="chip"
                aria-pressed={userFilter === user}
                onclick={() => (userFilter = user)}
              >{userNames[user]}</button>
            {/each}
          </div>

          <div class="filter-group" aria-label="Filtrar por status">
            <span class="filter-label">Status</span>
            <button
              type="button"
              class="chip"
              aria-pressed={statusFilter === 'all'}
              onclick={() => selectStatus('all')}
            >Todos</button>
            {#each toolStatusValues as value}
              <button
                type="button"
                class="chip"
                aria-pressed={statusFilter === value}
                onclick={() => selectStatus(value)}
              >{toolStatusLabels[value]}</button>
            {/each}
          </div>

          <div class="filters-secondary">
            {#if allTags.length > 0}
              <label class="tag-select">
                <span class="filter-label">Tag</span>
                <select bind:value={tagFilter} aria-label="Filtrar por tag">
                  <option value="all">Todas as tags</option>
                  {#each allTags as tag}
                    <option value={tag}>{tag}</option>
                  {/each}
                </select>
              </label>
            {/if}

            <label class="archived-toggle">
              <input type="checkbox" bind:checked={showArchived} />
              <span>Mostrar arquivadas</span>
            </label>
          </div>
        </div>
      {/if}
    </div>

    {#if filtered.length > 0}
      <div class="tool-grid">
        {#each filtered as tool (tool.id)}
          <div
            class="tool-card"
            role="button"
            tabindex="0"
            onclick={() => onOpen(tool.id)}
            onkeydown={(event) => handleCardKey(event, tool.id)}
            aria-label={`Abrir ${tool.name}`}
          >
            <div class="card-topline">
              <span class="tool-icon" aria-hidden="true">{tool.name.slice(0, 1).toLocaleUpperCase()}</span>
              <span class="card-top-actions">
                {#if !tool.pathExists}
                  <span class="missing-badge" title="A pasta cadastrada não foi encontrada no disco">
                    <TriangleAlert size={12} aria-hidden="true" /> Pasta ausente
                  </span>
                {:else if toolHasWarning(tool)}
                  <span class="warning-indicator" title="A ferramenta possui avisos">
                    <TriangleAlert size={15} aria-label="Possui avisos" />
                  </span>
                {/if}
                <button
                  class="favorite-button"
                  type="button"
                  aria-label={isFavorite(tool.id) ? `Remover dos favoritos ${tool.name}` : `Adicionar aos favoritos ${tool.name}`}
                  aria-pressed={isFavorite(tool.id)}
                  disabled={favoriteBusy === tool.id}
                  onclick={(event) => {
                    event.stopPropagation();
                    void toggleFavorite(tool);
                  }}
                ><Star size={15} fill={isFavorite(tool.id) ? 'currentColor' : 'none'} /></button>
              </span>
            </div>

            <span class="tool-name">{tool.name}</span>
            <span class="tool-description">{tool.description || 'Sem descrição informada.'}</span>

            <div class="card-footer">
              <span class="meta-text">{toolTypeLabels[tool.type]}</span>
              <span class="meta-dot" aria-hidden="true">·</span>
              <span class="status-badge" data-status={statusFor(tool)}>{toolStatusLabels[statusFor(tool)]}</span>
              {#if (activeIntegrationCounts[tool.id] ?? 0) > 0}
                <span
                  class="active-int-badge"
                  title={`${activeIntegrationCounts[tool.id]} integração(ões) ativa(s) no projeto atual`}
                >
                  Ativa ({activeIntegrationCounts[tool.id]})
                </span>
              {/if}
              {#if tagsFor(tool).length > 0}
                <span class="tag-list" aria-label="Tags">
                  {#each tagsFor(tool).slice(0, 3) as tag (tag)}
                    <span class="tag-chip">{tag}</span>
                  {/each}
                </span>
              {/if}
            </div>
          </div>
        {/each}
      </div>
    {:else}
      <div class="empty-state">
        <Search size={22} aria-hidden="true" />
        <h3>Nenhuma ferramenta encontrada</h3>
        <p>Nenhuma ferramenta corresponde aos filtros ou à visão atual.</p>
        {#if hasQueryOrFilters}
          <button class="clear-filters-cta" type="button" onclick={clearFilters}>
            <RotateCcw size={14} aria-hidden="true" /> Limpar filtros
          </button>
        {/if}
      </div>
    {/if}
  {/if}
</section>

<style>
  .catalog {
    width: min(100%, 1260px);
    margin: 0 auto;
    padding: clamp(22px, 3vw, 34px) clamp(18px, 3.5vw, 40px) 52px;
  }

  .section-heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-bottom: 18px;
  }

  .heading-copy {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 12px;
  }

  h2 {
    font-size: clamp(22px, 2.6vw, 26px);
    font-weight: 700;
    letter-spacing: -0.025em;
  }

  .manage-collections-link {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 4px 8px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--color-text-muted);
    font-size: 12px;
  }

  .manage-collections-link:hover {
    border-color: var(--color-border-strong);
    color: var(--color-text);
  }

  .count {
    padding: 5px 11px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-full);
    background: rgba(23, 26, 34, 0.58);
    color: var(--color-text-muted);
    white-space: nowrap;
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }

  .org-error {
    margin-bottom: 14px;
    padding: 10px 12px;
    border: 1px solid rgba(248, 113, 113, 0.25);
    border-radius: 8px;
    background: var(--color-danger-soft);
    color: var(--color-danger);
    font-size: 12px;
  }

  .resume-strip {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 14px;
    padding: 8px 12px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    background: rgba(23, 26, 34, 0.45);
  }

  .resume-label {
    flex: 0 0 auto;
    color: var(--color-text-muted);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  .resume-list {
    display: flex;
    flex-wrap: nowrap;
    gap: 7px;
    min-width: 0;
    overflow-x: auto;
    padding-bottom: 1px;
  }

  .resume-pill {
    display: inline-flex;
    flex: 0 0 auto;
    align-items: center;
    gap: 6px;
    min-height: 29px;
    padding: 0 11px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-full);
    background: var(--color-surface);
    color: var(--color-text);
    font-size: 12px;
    white-space: nowrap;
  }

  .resume-pill:hover {
    border-color: rgba(167, 139, 250, 0.5);
    background: var(--color-surface-2);
  }

  :global(.resume-pill svg) {
    color: var(--color-accent-hover);
  }

  .catalog-controls {
    display: grid;
    gap: 10px;
  }

  .catalog-toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .search-field {
    display: flex;
    flex: 1;
    min-width: min(100%, 240px);
    align-items: center;
    gap: 8px;
    min-height: 40px;
    padding: 0 12px;
    border: 1px solid var(--color-border);
    border-radius: 9px;
    background: var(--color-bg-elevated);
    color: var(--color-text-muted);
  }

  .search-field:focus-within {
    border-color: rgba(167, 139, 250, 0.64);
    box-shadow: 0 0 0 3px rgba(139, 92, 246, 0.1);
  }

  .search-field input {
    width: 100%;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    color: var(--color-text);
    font-size: 13px;
  }

  .search-field input::placeholder {
    color: var(--color-text-muted);
  }

  .filters-toggle,
  .clear-filters {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    min-height: 40px;
    padding: 0 13px;
    border: 1px solid var(--color-border);
    border-radius: 9px;
    background: var(--color-surface);
    color: var(--color-text);
    font-size: 12px;
    font-weight: 500;
    white-space: nowrap;
  }

  .sort-select select {
    min-height: 40px;
    padding: 0 12px;
    border: 1px solid var(--color-border);
    border-radius: 9px;
    background: var(--color-surface);
    color: var(--color-text);
    font-size: 12px;
    font-weight: 500;
  }

  .sort-select select:hover {
    border-color: var(--color-border-strong);
    background: var(--color-surface-2);
  }

  .filters-toggle:hover,
  .clear-filters:hover {
    border-color: var(--color-border-strong);
    background: var(--color-surface-2);
  }

  .filters-toggle[aria-expanded='true'] {
    border-color: rgba(139, 92, 246, 0.45);
    background: var(--color-accent-soft);
    color: var(--color-text);
  }

  .clear-filters {
    background: transparent;
    color: var(--color-text-muted);
  }

  .filter-count {
    display: grid;
    place-items: center;
    min-width: 18px;
    height: 18px;
    padding: 0 5px;
    border-radius: var(--radius-full);
    background: var(--color-accent-strong);
    color: #ffffff;
    font-size: 10px;
    font-weight: 700;
  }

  .filters-panel {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px 22px;
    padding: 13px 14px;
    border: 1px solid var(--color-border);
    border-radius: 12px;
    background: rgba(23, 26, 34, 0.65);
    box-shadow: var(--shadow-sm);
  }

  .filter-group {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }

  .filter-label {
    margin-right: 2px;
    color: var(--color-text-muted);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  .chip {
    min-height: 29px;
    padding: 4px 10px;
    border: 1px solid transparent;
    border-radius: var(--radius-full);
    background: rgba(30, 34, 48, 0.65);
    color: var(--color-text-muted);
    font-size: 12px;
  }

  .chip:hover {
    border-color: var(--color-border-strong);
    color: var(--color-text);
  }

  .chip[aria-pressed='true'] {
    border-color: rgba(139, 92, 246, 0.4);
    background: var(--color-accent-soft);
    color: var(--color-accent-hover);
  }

  .filters-secondary {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 14px;
    margin-left: auto;
  }

  .tag-select {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }

  .tag-select select {
    min-height: 32px;
    padding: 0 10px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-bg-elevated);
    color: var(--color-text);
    font-size: 12px;
  }

  .archived-toggle {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    color: var(--color-text-muted);
    font-size: 12px;
    cursor: pointer;
  }

  .archived-toggle input {
    width: 15px;
    height: 15px;
    accent-color: var(--color-accent);
  }

  .tool-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 275px), 1fr));
    gap: 14px;
    margin-top: 18px;
  }

  .tool-card {
    display: flex;
    min-height: 172px;
    flex-direction: column;
    align-items: stretch;
    padding: 16px 17px 14px;
    border: 1px solid var(--color-border);
    border-radius: 13px;
    background: var(--color-surface);
    color: inherit;
    text-align: left;
    cursor: pointer;
    transition: border-color var(--transition-fast), transform var(--transition-fast), box-shadow var(--transition-fast);
  }

  .tool-card:hover,
  .tool-card:focus-visible {
    border-color: rgba(167, 139, 250, 0.55);
    transform: translateY(-1px);
    box-shadow: var(--shadow-md);
  }

  .card-topline {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 11px;
  }

  .card-top-actions {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .tool-icon {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 10px;
    background: var(--color-accent-soft);
    color: var(--color-accent-hover);
    font-size: 15px;
    font-weight: 700;
  }

  .warning-indicator {
    color: var(--color-warning);
  }

  .missing-badge {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 7px;
    border-radius: var(--radius-full);
    background: var(--color-warning-soft);
    color: var(--color-warning);
    font-size: 10px;
    font-weight: 600;
  }

  .favorite-button {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border: 1px solid transparent;
    border-radius: 8px;
    background: transparent;
    color: var(--color-text-muted);
  }

  .favorite-button:hover {
    border-color: var(--color-border);
    color: var(--color-accent-hover);
  }

  .favorite-button[aria-pressed='true'] {
    background: var(--color-accent-soft);
    color: var(--color-accent-hover);
  }

  .tool-name {
    font-size: 15px;
    font-weight: 600;
    letter-spacing: -0.01em;
    color: var(--color-text);
  }

  .tool-description {
    display: -webkit-box;
    min-height: 38px;
    overflow: hidden;
    margin-top: 4px;
    color: var(--color-text-muted);
    font-size: 12.5px;
    line-height: 1.5;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  .card-footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin-top: auto;
    padding-top: 12px;
    font-size: 11px;
  }

  .meta-text {
    color: var(--color-text-muted);
    font-weight: 600;
  }

  .meta-dot {
    color: var(--color-text-muted);
  }

  .status-badge {
    font-weight: 500;
    color: var(--color-text-muted);
  }

  .status-badge[data-status='idea'],
  .status-badge[data-status='development'] {
    color: var(--color-info);
  }

  .status-badge[data-status='ready'] {
    color: var(--color-success);
  }

  .status-badge[data-status='archived'] {
    color: var(--color-warning);
  }

  .tag-list {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 5px;
    margin-left: auto;
  }

  .active-int-badge {
    padding: 2px 7px;
    border-radius: var(--radius-full);
    background: var(--color-success-soft);
    color: var(--color-success);
    font-size: 10px;
    font-weight: 600;
    white-space: nowrap;
  }

  .tag-chip {
    max-width: 110px;
    padding: 2px 7px;
    overflow: hidden;
    border-radius: var(--radius-full);
    background: var(--color-surface-2);
    color: var(--color-text-muted);
    font-size: 10.5px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .empty-state {
    display: grid;
    justify-items: center;
    gap: 10px;
    margin-top: 18px;
    padding: 64px 24px;
    border: 1px dashed var(--color-border-strong);
    border-radius: var(--radius-lg);
    background: rgba(23, 26, 34, 0.32);
    color: var(--color-text-muted);
    text-align: center;
  }

  .empty-state.welcome {
    margin-top: 10px;
    padding: 76px 24px;
  }

  .empty-icon {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border-radius: 12px;
    background: var(--color-accent-soft);
    color: var(--color-accent-hover);
  }

  .empty-state h3 {
    color: var(--color-text);
    font-size: 17px;
  }

  .empty-state p {
    max-width: 440px;
    color: var(--color-text-muted);
    font-size: 13px;
  }

  .empty-actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 9px;
    margin-top: 6px;
  }

  .empty-cta,
  .empty-secondary,
  .clear-filters-cta {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    min-height: 38px;
    padding: 0 15px;
    border-radius: 9px;
    font-size: 12px;
    font-weight: 600;
  }

  .empty-secondary {
    border: 1px solid var(--color-border);
    background: var(--color-surface-2);
    color: var(--color-text);
  }

  .empty-secondary:hover {
    border-color: var(--color-border-strong);
    background: var(--color-surface-3);
  }

  .empty-cta {
    border: 1px solid var(--color-accent-strong);
    background: var(--color-accent-strong);
    color: #ffffff;
    box-shadow: 0 3px 12px rgba(124, 58, 237, 0.28);
  }

  .empty-cta:hover {
    filter: brightness(1.1);
  }

  .clear-filters-cta {
    border: 1px solid var(--color-border);
    background: var(--color-surface);
    color: var(--color-text);
  }

  .clear-filters-cta:hover {
    border-color: var(--color-border-strong);
    background: var(--color-surface-2);
  }

  @media (max-width: 700px) {
    .catalog {
      padding: 20px 16px 36px;
    }

    .section-heading {
      align-items: flex-start;
      flex-direction: column;
      gap: 10px;
    }

    .catalog-toolbar {
      flex-direction: column;
      align-items: stretch;
    }

    .filters-secondary {
      margin-left: 0;
    }

    .tool-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
