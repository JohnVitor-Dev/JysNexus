<script lang="ts">
  import { FolderOpen, Search, SlidersHorizontal, Star, TriangleAlert } from 'lucide-svelte';
  import type {
    OrganizationView,
    RecentTool,
    Tool,
    ToolIssue,
    ToolStatus,
    ToolType,
    UserType,
  } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import { errorMessage } from '../lib/api';
  import {
    searchableToolText,
    toolStatusLabels,
    toolStatusValues,
    toolTypeLabels,
    toolTypeValues,
  } from '../lib/presentation';
  import CollectionsDialog from './CollectionsDialog.svelte';

  let {
    tools,
    issues,
    organization,
    recents,
    bindings,
    onOpen,
    onOrgChange,
    onToast,
  }: {
    tools: Tool[];
    issues: ToolIssue[];
    organization: OrganizationView | null;
    recents: RecentTool[];
    bindings: AppBindings;
    onOpen: (id: string) => void;
    onOrgChange: (view: OrganizationView) => void;
    onToast: (message: string, kind?: 'success' | 'error' | 'info') => void;
  } = $props();

  let query = $state('');
  let typeFilter = $state<ToolType | 'all'>('all');
  let userFilter = $state<UserType | 'all'>('all');
  let categoryFilter = $state('all');
  let statusFilter = $state<ToolStatus | 'all'>('all');
  let collectionFilter = $state('all');
  let tagFilter = $state('all');
  let showArchived = $state(false);
  let collectionsOpen = $state(false);
  let favoriteBusy = $state('');

  const entryFor = (id: string) => organization?.tools[id];
  const statusFor = (tool: Tool): ToolStatus => entryFor(tool.id)?.status ?? tool.status ?? 'development';
  const tagsFor = (tool: Tool): string[] => entryFor(tool.id)?.tags ?? tool.tags ?? [];
  const isFavorite = (id: string): boolean => Boolean(entryFor(id)?.favorite);
  const collectionName = (id: string): string =>
    organization?.collections.find((collection) => collection.id === id)?.name ?? id;

  let categories = $derived(
    [...new Set(tools.map((tool) => tool.category.trim()).filter(Boolean))].sort((a, b) => a.localeCompare(b)),
  );
  let allTags = $derived(
    [
      ...new Set([
        ...tools.flatMap((tool) => tool.tags),
        ...Object.values(organization?.tools ?? {}).flatMap((entry) => entry.tags),
      ]),
    ].sort((a, b) => a.localeCompare(b)),
  );
  let collectionOptions = $derived(organization?.collections ?? []);

  function normalizedText(tool: Tool): string {
    const entry = entryFor(tool.id);
    return [
      searchableToolText(tool),
      ...tagsFor(tool),
      ...(entry?.collections ?? []).map(collectionName),
      entry?.purpose ?? '',
      entry?.howTo ?? '',
      entry?.examples ?? '',
      entry?.notes ?? '',
      ...(entry?.pending ?? []).map((item) => item.text),
    ]
      .join(' ')
      .normalize('NFD')
      .replace(/\p{Diacritic}/gu, '')
      .toLocaleLowerCase();
  }

  let filtered = $derived.by(() => {
    const needle = query.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLocaleLowerCase().trim();
    return tools.filter((tool) => {
      const entry = entryFor(tool.id);
      const status = statusFor(tool);
      if (!showArchived && status === 'archived') return false;
      const textMatches = !needle || normalizedText(tool).includes(needle);
      const typeMatches = typeFilter === 'all' || tool.type === typeFilter;
      const userMatches = userFilter === 'all' || tool.users.includes(userFilter);
      const statusMatches = statusFilter === 'all' || status === statusFilter;
      const collectionMatches =
        collectionFilter === 'all' || Boolean(entry?.collections.includes(collectionFilter));
      const tagMatches = tagFilter === 'all' || tagsFor(tool).includes(tagFilter);
      const categoryMatches = categoryFilter === 'all' || tool.category === categoryFilter;
      return (
        textMatches &&
        typeMatches &&
        userMatches &&
        statusMatches &&
        collectionMatches &&
        tagMatches &&
        categoryMatches
      );
    });
  });

  let favoriteTools = $derived(filtered.filter((tool) => isFavorite(tool.id)));
  let recentTools = $derived.by(() => {
    const visible = new Map(filtered.map((tool) => [tool.id, tool]));
    return recents
      .map((item) => visible.get(item.toolId))
      .filter((tool): tool is Tool => Boolean(tool));
  });

  const types: Array<ToolType | 'all'> = ['all', ...toolTypeValues];
  const users: Array<UserType | 'all'> = ['all', 'human', 'agent'];
  const typeNames: Record<(typeof types)[number], string> = { all: 'Todos', ...toolTypeLabels };
  const userNames: Record<(typeof users)[number], string> = { all: 'Todos', human: 'Humano', agent: 'Agente' };

  function selectStatus(value: ToolStatus | 'all'): void {
    statusFilter = value;
    if (value === 'archived') showArchived = true;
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
      const view = await bindings.api.updateToolMeta(tool.id, { favorite: !isFavorite(tool.id) });
      onOrgChange(view);
    } catch (error) {
      onToast(`Não foi possível alterar o favorito: ${errorMessage(error)}`, 'error');
    } finally {
      favoriteBusy = '';
    }
  }
</script>

<section class="catalog" aria-labelledby="catalog-heading">
  <div class="section-heading">
    <div>
      <p class="eyebrow">Catálogo local</p>
      <h2 id="catalog-heading">Catálogo de ferramentas</h2>
      <p class="section-description">Organize, abra, rode ou integre suas ferramentas, skills e MCPs em um só lugar.</p>
    </div>
    <span class="count">{filtered.length} de {tools.length} ferramentas</span>
  </div>

  {#if organization?.error}
    <div class="org-error" role="alert">Arquivo de organização inválido: {organization.error}</div>
  {/if}

  {#if favoriteTools.length}
    <section class="quick-section" aria-labelledby="favorites-heading">
      <div class="quick-heading"><Star size={14} aria-hidden="true" /><h3 id="favorites-heading">Favoritos</h3></div>
      <div class="quick-list">
        {#each favoriteTools as tool (tool.id)}
          <button class="quick-card" type="button" aria-label={`Abrir ${tool.name} (favorito)`} onclick={() => onOpen(tool.id)}>
            <Star size={13} aria-hidden="true" /><span>{tool.name}</span>
            <small class="status-badge" data-status={statusFor(tool)}>{toolStatusLabels[statusFor(tool)]}</small>
          </button>
        {/each}
      </div>
    </section>
  {/if}

  {#if recentTools.length}
    <section class="quick-section" aria-labelledby="recents-heading">
      <div class="quick-heading"><h3 id="recents-heading">Recentes</h3></div>
      <div class="quick-list">
        {#each recentTools as tool (tool.id)}
          <button class="quick-card" type="button" aria-label={`Abrir ${tool.name} (recente)`} onclick={() => onOpen(tool.id)}>
            <span>{tool.name}</span>
            <small class="status-badge" data-status={statusFor(tool)}>{toolStatusLabels[statusFor(tool)]}</small>
          </button>
        {/each}
      </div>
    </section>
  {/if}

  <div class="catalog-controls">
    <div class="catalog-toolbar">
      <label class="search-field">
        <Search size={17} aria-hidden="true" />
        <span class="sr-only">Buscar ferramentas</span>
        <input bind:value={query} type="search" placeholder="Buscar por nome, descrição ou categoria" />
        <kbd>Ctrl K</kbd>
      </label>
      {#if categories.length}
        <label class="category-filter">
          <SlidersHorizontal size={16} aria-hidden="true" />
          <span class="sr-only">Filtrar por categoria</span>
          <select bind:value={categoryFilter} aria-label="Filtrar por categoria">
            <option value="all">Todas as categorias</option>
            {#each categories as category}
              <option value={category}>{category}</option>
            {/each}
          </select>
        </label>
      {/if}
      {#if collectionOptions.length}
        <label class="category-filter">
          <span class="sr-only">Filtrar por coleção</span>
          <select bind:value={collectionFilter} aria-label="Filtrar por coleção">
            <option value="all">Todas as coleções</option>
            {#each collectionOptions as collection (collection.id)}
              <option value={collection.id}>{collection.name}</option>
            {/each}
          </select>
        </label>
      {/if}
      {#if allTags.length}
        <label class="category-filter">
          <span class="sr-only">Filtrar por tag</span>
          <select bind:value={tagFilter} aria-label="Filtrar por tag">
            <option value="all">Todas as tags</option>
            {#each allTags as tag}
              <option value={tag}>{tag}</option>
            {/each}
          </select>
        </label>
      {/if}
      <button class="collection-button" type="button" onclick={() => (collectionsOpen = true)}>
        <FolderOpen size={15} aria-hidden="true" /> Coleções
      </button>
    </div>

    <div class="filter-groups">
      <div class="filter-group" aria-label="Filtrar por tipo">
        <span>Tipo</span>
        {#each types as item}
          <button
            type="button"
            class="chip"
            aria-pressed={typeFilter === item}
            onclick={() => (typeFilter = item)}
          >{typeNames[item]}</button>
        {/each}
      </div>
      <div class="filter-group" aria-label="Filtrar por usuário">
        <span>Usuário</span>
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
        <span>Status</span>
        <button type="button" class="chip" aria-pressed={statusFilter === 'all'} onclick={() => selectStatus('all')}>Todos</button>
        {#each toolStatusValues as value}
          <button type="button" class="chip" aria-pressed={statusFilter === value} onclick={() => selectStatus(value)}>
            {toolStatusLabels[value]}
          </button>
        {/each}
      </div>
      <label class="archived-toggle">
        <input type="checkbox" bind:checked={showArchived} />
        <span>Mostrar arquivadas</span>
      </label>
    </div>
  </div>

  {#if filtered.length}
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
                  <TriangleAlert size={13} aria-hidden="true" /> Pasta ausente
                </span>
              {:else if tool.warnings.length || issues.some((issue) => issue.toolId === tool.id)}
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
                onclick={(event) => { event.stopPropagation(); void toggleFavorite(tool); }}
              ><Star size={15} fill={isFavorite(tool.id) ? 'currentColor' : 'none'} /></button>
            </span>
          </div>
          <span class="tool-name">{tool.name}</span>
          <span class="tool-description">{tool.description || 'Sem descrição informada.'}</span>
          <div class="status-line">
            <span class="type-badge">{toolTypeLabels[tool.type]}</span>
            <span class="status-badge" data-status={statusFor(tool)}>{toolStatusLabels[statusFor(tool)]}</span>
            {#each entryFor(tool.id)?.collections ?? [] as id (id)}
              <span class="collection-chip">{collectionName(id)}</span>
            {/each}
          </div>
          {#if tagsFor(tool).length > 0}
            <div class="tag-line" aria-label="Tags">
              {#each tagsFor(tool) as tag (tag)}<span class="tag-chip">{tag}</span>{/each}
            </div>
          {/if}
          <div class="card-meta">
            <span class="category">{tool.category || (tool.source === 'external' ? 'Catálogo local' : '')}</span>
            {#if tool.version}<span>v{tool.version}</span>{/if}
          </div>
          {#if tool.users.length}
            <div class="users" aria-label="Usuários compatíveis">
              {#if tool.users.includes('human')}<span>Humano</span>{/if}
              {#if tool.users.includes('agent')}<span>Agente</span>{/if}
            </div>
          {/if}
        </div>
      {/each}
    </div>
  {:else}
    <div class="empty-state">
      <Search size={24} aria-hidden="true" />
      <h3>Nenhuma ferramenta encontrada</h3>
      <p>Altere a busca ou os filtros para ver outras ferramentas.</p>
    </div>
  {/if}
</section>

{#if collectionsOpen && organization}
  <CollectionsDialog
    {organization}
    {bindings}
    onClose={() => (collectionsOpen = false)}
    {onOrgChange}
    {onToast}
  />
{/if}

<style>
  .catalog { width: min(100%, 1260px); margin: 0 auto; padding: clamp(24px, 4vw, 44px) clamp(18px, 4vw, 48px) 56px; }
  .section-heading { display: flex; align-items: center; justify-content: space-between; gap: 24px; margin-bottom: 28px; }
  .eyebrow { color: var(--color-accent-hover); font-size: 10px; font-weight: 700; letter-spacing: .14em; text-transform: uppercase; }
  h2 { margin-top: 5px; font-size: clamp(24px, 3vw, 29px); letter-spacing: -.03em; }
  .section-description { max-width: 600px; margin-top: 5px; color: var(--color-text-muted); font-size: 13px; line-height: 1.6; }
  .count { padding: 7px 11px; color: var(--color-text-muted); border: 1px solid var(--color-border); border-radius: var(--radius-full); background: rgba(23,26,34,.58); white-space: nowrap; font-size: 11px; }
  .org-error { margin-bottom: 14px; padding: 10px 12px; border: 1px solid rgba(248,113,113,.25); border-radius: 8px; background: var(--color-danger-soft); color: var(--color-danger); font-size: 11px; }
  .quick-section { margin-bottom: 22px; }
  .quick-heading { display: flex; align-items: center; gap: 8px; margin-bottom: 10px; color: var(--color-text-muted); }
  .quick-heading h3 { color: var(--color-text); font-size: 11px; font-weight: 600; letter-spacing: .09em; text-transform: uppercase; }
  :global(.quick-heading svg) { color: var(--color-accent-hover); }
  .quick-list { display: flex; flex-wrap: wrap; gap: 8px; }
  .quick-card { display: inline-flex; align-items: center; gap: 7px; min-height: 37px; padding: 0 12px; border: 1px solid rgba(58,64,84,.75); border-radius: var(--radius-full); background: linear-gradient(145deg, var(--color-surface), rgba(19,22,32,.9)); color: var(--color-text); font-size: 12px; }
  .quick-card:hover { border-color: rgba(167,139,250,.5); background: var(--color-surface-2); }
  :global(.quick-card svg) { color: var(--color-accent-hover); }
  .quick-card .status-badge { margin: 0; }
  .catalog-controls { padding: 14px; border: 1px solid var(--color-border); border-radius: 14px; background: rgba(23,26,34,.6); box-shadow: var(--shadow-sm); }
  .catalog-toolbar { display: flex; flex-wrap: wrap; gap: 8px; }
  .search-field, .category-filter { display: flex; align-items: center; gap: 8px; min-height: 40px; padding: 0 12px; border: 1px solid var(--color-border); border-radius: 9px; background: var(--color-bg-elevated); color: var(--color-text-muted); }
  .search-field { flex: 1; min-width: min(100%, 250px); }
  .search-field:focus-within, .category-filter:focus-within { border-color: rgba(167,139,250,.64); box-shadow: 0 0 0 3px rgba(139,92,246,.1); }
  input, select { width: 100%; min-width: 0; border: 0; outline: 0; background: transparent; }
  .search-field input { font-size: 12px; }
  input::placeholder { color: var(--color-text-faint); }
  kbd { padding: 2px 6px; border: 1px solid var(--color-border-strong); border-radius: 4px; color: var(--color-text-faint); white-space: nowrap; font-size: 10px; }
  .category-filter select { width: auto; max-width: 190px; color: var(--color-text); font-size: 11px; }
  .collection-button { display: inline-flex; align-items: center; gap: 7px; min-height: 40px; padding: 0 12px; border: 1px solid var(--color-border); border-radius: 9px; background: var(--color-surface-2); color: var(--color-text); font-size: 12px; }
  .collection-button:hover { border-color: rgba(167,139,250,.5); background: var(--color-surface-3); }
  .filter-groups { display: flex; flex-wrap: wrap; justify-content: flex-start; align-items: center; gap: 12px 20px; margin: 13px 0 0; padding-top: 13px; border-top: 1px solid rgba(58,64,84,.58); }
  .filter-group { display: flex; align-items: center; flex-wrap: wrap; gap: 5px; }
  .filter-group > span { margin-right: 4px; color: var(--color-text-faint); font-size: 10px; font-weight: 600; letter-spacing: .06em; text-transform: uppercase; }
  .archived-toggle { display: inline-flex; align-items: center; gap: 7px; margin-left: auto; color: var(--color-text-muted); font-size: 11px; }
  .archived-toggle input { width: 15px; height: 15px; accent-color: var(--color-accent); }
  .chip { min-height: 29px; padding: 4px 10px; border: 1px solid transparent; border-radius: var(--radius-full); background: rgba(30,34,48,.55); color: var(--color-text-muted); font-size: 11px; }
  .chip:hover { border-color: var(--color-border-strong); color: var(--color-text); }
  .chip[aria-pressed='true'] { border-color: rgba(139,92,246,.38); background: var(--color-accent-soft); color: var(--color-accent-hover); }
  .tool-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 270px), 1fr)); gap: 16px; margin-top: 20px; }
  .tool-card { min-height: 244px; display: flex; flex-direction: column; align-items: stretch; padding: 18px 19px 16px; border: 1px solid rgba(58,64,84,.8); border-radius: 14px; background: linear-gradient(150deg, rgba(30,34,48,.74), rgba(19,22,32,.9)); color: inherit; text-align: left; cursor: pointer; transition: border-color var(--transition-fast), transform var(--transition-fast), box-shadow var(--transition-fast); }
  .tool-card:hover, .tool-card:focus-visible { border-color: rgba(167,139,250,.58); transform: translateY(-2px); box-shadow: var(--shadow-md), 0 0 0 1px rgba(139,92,246,.08); }
  .card-topline { display: flex; justify-content: space-between; align-items: center; margin-bottom: 12px; }
  .card-top-actions { display: flex; align-items: center; gap: 5px; }
  .tool-icon { display: grid; place-items: center; width: 40px; height: 40px; border: 1px solid rgba(167,139,250,.2); border-radius: 12px; background: linear-gradient(145deg, rgba(139,92,246,.18), rgba(96,165,250,.08)); color: var(--color-accent-hover); font-size: 16px; font-weight: 700; }
  .warning-indicator { color: var(--color-warning); }
  .missing-badge { display: inline-flex; align-items: center; gap: 4px; padding: 2px 7px; border-radius: var(--radius-full); background: var(--color-warning-soft); color: var(--color-warning); font-size: 10px; font-weight: 600; }
  .favorite-button { display: grid; place-items: center; width: 32px; height: 32px; border: 1px solid transparent; border-radius: 9px; background: transparent; color: var(--color-text-faint); }
  .favorite-button:hover { border-color: var(--color-border); color: var(--color-accent-hover); }
  .favorite-button[aria-pressed='true'] { border-color: rgba(139,92,246,.28); background: var(--color-accent-soft); color: var(--color-accent-hover); }
  .tool-name { font-size: 16px; font-weight: 600; letter-spacing: -.015em; }
  .tool-description { display: -webkit-box; min-height: 39px; overflow: hidden; margin-top: 5px; color: var(--color-text-muted); font-size: 12px; line-height: 1.55; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; }
  .status-line, .tag-line { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin-top: 9px; }
  .type-badge { padding: 3px 8px; border: 1px solid rgba(139,92,246,.32); border-radius: var(--radius-full); background: var(--color-accent-soft); color: var(--color-accent-hover); font-size: 10px; font-weight: 600; }
  .status-badge { padding: 3px 8px; border: 1px solid var(--color-border); border-radius: var(--radius-full); background: rgba(30,34,48,.78); color: var(--color-text-muted); font-size: 10px; }
  .status-badge[data-status='idea'] { color: var(--color-info); }
  .status-badge[data-status='development'] { color: var(--color-info); }
  .status-badge[data-status='ready'] { background: var(--color-success-soft); color: var(--color-success); }
  .status-badge[data-status='archived'] { background: var(--color-warning-soft); color: var(--color-warning); }
  .collection-chip, .tag-chip { max-width: 100%; padding: 3px 8px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 10px; }
  .collection-chip { border-radius: 5px; background: var(--color-surface-2); color: var(--color-text-muted); }
  .tag-chip { border-radius: var(--radius-full); background: rgba(139,92,246,.11); color: var(--color-accent-hover); }
  .card-meta { display: flex; justify-content: space-between; margin-top: auto; padding-top: 13px; color: var(--color-text-faint); font-size: 10px; }
  .category { color: var(--color-accent-hover); }
  .users { display: flex; flex-wrap: wrap; gap: 5px; margin-top: 5px; }
  .users span { padding: 3px 8px 3px 0; color: var(--color-text-faint); font-size: 10px; }
  .empty-state { display: grid; justify-items: center; gap: 8px; margin-top: 20px; padding: 68px 20px; border: 1px dashed var(--color-border-strong); border-radius: var(--radius-lg); background: rgba(23,26,34,.32); color: var(--color-text-muted); text-align: center; }
  .empty-state h3 { color: var(--color-text); font-size: 16px; }
  .empty-state p { font-size: 12px; }
  @media (max-width: 700px) {
    .catalog { padding: 24px 18px 36px; }
    .section-heading { align-items: start; flex-direction: column; gap: 12px; }
    .catalog-controls { padding: 11px; }
    .catalog-toolbar { flex-direction: column; }
    .search-field, .category-filter, .collection-button { width: 100%; }
    .category-filter select { max-width: none; flex: 1; }
    .filter-groups { align-items: flex-start; flex-direction: column; gap: 11px; }
    .filter-group { width: 100%; }
    .archived-toggle { margin-left: 0; }
    .tool-grid { grid-template-columns: 1fr; gap: 12px; }
  }
</style>
