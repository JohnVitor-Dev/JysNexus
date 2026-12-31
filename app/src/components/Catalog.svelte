<script lang="ts">
  import { FolderOpen, Search, SlidersHorizontal, Star, TriangleAlert } from 'lucide-svelte';
  import type {
    InterfaceKind,
    OrganizationView,
    RecentTool,
    Tool,
    ToolIssue,
    ToolStatus,
    UserType,
  } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import { errorMessage } from '../lib/api';
  import { interfaceLabels, searchableToolText } from '../lib/presentation';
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

  const statusLabels: Record<ToolStatus, string> = {
    idea: 'Ideia',
    development: 'Em desenvolvimento',
    ready: 'Pronta',
    archived: 'Arquivada',
  };
  const statusValues: ToolStatus[] = ['idea', 'development', 'ready', 'archived'];

  let query = $state('');
  let kindFilter = $state<InterfaceKind | 'all'>('all');
  let userFilter = $state<UserType | 'all'>('all');
  let categoryFilter = $state('all');
  let statusFilter = $state<ToolStatus | 'all'>('all');
  let collectionFilter = $state('all');
  let tagFilter = $state('all');
  let showArchived = $state(false);
  let collectionsOpen = $state(false);
  let favoriteBusy = $state('');

  const entryFor = (id: string) => organization?.tools[id];
  const statusFor = (id: string): ToolStatus => entryFor(id)?.status ?? 'development';
  const isArchived = (id: string): boolean => statusFor(id) === 'archived';
  const isFavorite = (id: string): boolean => Boolean(entryFor(id)?.favorite);
  const collectionName = (id: string): string =>
    organization?.collections.find((collection) => collection.id === id)?.name ?? id;

  let categories = $derived([...new Set(tools.map((tool) => tool.category))].sort());
  let allTags = $derived(
    [...new Set(Object.values(organization?.tools ?? {}).flatMap((entry) => entry.tags))].sort((a, b) =>
      a.localeCompare(b),
    ),
  );
  let collectionOptions = $derived(organization?.collections ?? []);

  function normalizedText(tool: Tool): string {
    const entry = entryFor(tool.id);
    return [
      searchableToolText(tool),
      ...(entry?.tags ?? []),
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
      const status = entry?.status ?? 'development';
      if (!showArchived && status === 'archived') return false;
      const textMatches = !needle || normalizedText(tool).includes(needle);
      const kindMatches = kindFilter === 'all' || Boolean(tool.interfaces[kindFilter]);
      const userMatches = userFilter === 'all' || tool.users.includes(userFilter);
      const statusMatches = statusFilter === 'all' || status === statusFilter;
      const collectionMatches =
        collectionFilter === 'all' || Boolean(entry?.collections.includes(collectionFilter));
      const tagMatches = tagFilter === 'all' || Boolean(entry?.tags.includes(tagFilter));
      return (
        textMatches &&
        kindMatches &&
        userMatches &&
        statusMatches &&
        collectionMatches &&
        tagMatches &&
        (categoryFilter === 'all' || tool.category === categoryFilter)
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

  const kinds: Array<InterfaceKind | 'all'> = ['all', 'app', 'cli', 'mcp', 'skill'];
  const users: Array<UserType | 'all'> = ['all', 'human', 'agent'];
  const kindNames: Record<(typeof kinds)[number], string> = { all: 'Todos', ...interfaceLabels };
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
      <p class="eyebrow">Espaço de trabalho</p>
      <h2 id="catalog-heading">Catálogo de ferramentas</h2>
      <p class="section-description">Descubra e abra as ferramentas disponíveis neste projeto.</p>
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
            <small class="status-badge" data-status={statusFor(tool.id)}>{statusLabels[statusFor(tool.id)]}</small>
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
            <small class="status-badge" data-status={statusFor(tool.id)}>{statusLabels[statusFor(tool.id)]}</small>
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
      <div class="filter-group" aria-label="Filtrar por tipo de interface">
        <span>Tipo</span>
        {#each kinds as kind}
          <button
            type="button"
            class="chip"
            aria-pressed={kindFilter === kind}
            onclick={() => (kindFilter = kind)}
          >{kindNames[kind]}</button>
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
        {#each statusValues as value}
          <button type="button" class="chip" aria-pressed={statusFilter === value} onclick={() => selectStatus(value)}>
            {statusLabels[value]}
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
              {#if tool.warnings.length || issues.some((issue) => issue.toolId === tool.id)}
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
          <span class="tool-description">{tool.description}</span>
          <div class="status-line">
            <span class="status-badge" data-status={statusFor(tool.id)}>{statusLabels[statusFor(tool.id)]}</span>
            {#each entryFor(tool.id)?.collections ?? [] as id (id)}
              <span class="collection-chip">{collectionName(id)}</span>
            {/each}
          </div>
          {#if (entryFor(tool.id)?.tags.length ?? 0) > 0}
            <div class="tag-line" aria-label="Tags">
              {#each entryFor(tool.id)?.tags ?? [] as tag (tag)}<span class="tag-chip">{tag}</span>{/each}
            </div>
          {/if}
          <div class="card-meta">
            <span class="category">{tool.category}</span>
            <span>v{tool.version}</span>
          </div>
          <div class="badges" aria-label="Interfaces">
            {#each Object.keys(tool.interfaces) as kind}
              <span class="badge">{interfaceLabels[kind as InterfaceKind]}</span>
            {/each}
          </div>
          <div class="users" aria-label="Usuários compatíveis">
            {#if tool.users.includes('human')}<span>Humano</span>{/if}
            {#if tool.users.includes('agent')}<span>Agente</span>{/if}
          </div>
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
  .catalog { width: min(100%, 1180px); margin: 0 auto; padding: 32px 36px 48px; }
  .section-heading { display: flex; align-items: end; justify-content: space-between; gap: 24px; margin-bottom: 24px; }
  .eyebrow { color: var(--color-accent-hover); font-size: 11px; font-weight: 700; letter-spacing: .11em; text-transform: uppercase; }
  h2 { margin-top: 5px; font-size: 25px; letter-spacing: -.03em; }
  .section-description { margin-top: 5px; color: var(--color-text-muted); }
  .count { padding: 6px 10px; color: var(--color-text-muted); border: 1px solid var(--color-border); border-radius: var(--radius-full); white-space: nowrap; font-size: 12px; }
  .org-error { margin-bottom: 14px; padding: 10px 12px; border: 1px solid rgba(248,113,113,.25); border-radius: 8px; background: var(--color-danger-soft); color: var(--color-danger); font-size: 11px; }
  .quick-section { margin-bottom: 16px; }
  .quick-heading { display: flex; align-items: center; gap: 6px; margin-bottom: 8px; color: var(--color-text-muted); }
  .quick-heading h3 { font-size: 12px; font-weight: 600; letter-spacing: .04em; text-transform: uppercase; }
  :global(.quick-heading svg) { color: var(--color-accent-hover); }
  .quick-list { display: flex; flex-wrap: wrap; gap: 8px; }
  .quick-card { display: inline-flex; align-items: center; gap: 7px; min-height: 33px; padding: 0 11px; border: 1px solid var(--color-border); border-radius: var(--radius-full); background: var(--color-surface); color: var(--color-text-muted); font-size: 11px; }
  .quick-card:hover { border-color: var(--color-border-strong); color: var(--color-text); }
  :global(.quick-card svg) { color: var(--color-accent-hover); }
  .quick-card .status-badge { margin: 0; }
  .catalog-toolbar { display: flex; flex-wrap: wrap; gap: 10px; }
  .search-field, .category-filter { display: flex; align-items: center; gap: 10px; min-height: 42px; padding: 0 12px; border: 1px solid var(--color-border); border-radius: var(--radius-md); background: var(--color-surface); color: var(--color-text-muted); }
  .search-field { flex: 1; min-width: 180px; }
  input, select { width: 100%; min-width: 0; border: 0; outline: 0; background: transparent; }
  input::placeholder { color: var(--color-text-faint); }
  kbd { padding: 2px 6px; border: 1px solid var(--color-border-strong); border-radius: 4px; color: var(--color-text-faint); white-space: nowrap; font-size: 10px; }
  .category-filter select { width: auto; color: var(--color-text); }
  .collection-button { display: inline-flex; align-items: center; gap: 7px; min-height: 42px; padding: 0 12px; border: 1px solid var(--color-border); border-radius: var(--radius-md); background: var(--color-surface); color: var(--color-text-muted); font-size: 11px; }
  .collection-button:hover { border-color: var(--color-border-strong); color: var(--color-text); }
  .filter-groups { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 12px 24px; margin: 18px 0 22px; }
  .filter-group { display: flex; align-items: center; flex-wrap: wrap; gap: 7px; }
  .filter-group > span { margin-right: 4px; color: var(--color-text-faint); font-size: 12px; }
  .archived-toggle { display: inline-flex; align-items: center; gap: 7px; color: var(--color-text-muted); font-size: 11px; }
  .archived-toggle input { accent-color: var(--color-accent); }
  .chip { padding: 5px 11px; border: 1px solid var(--color-border); border-radius: var(--radius-full); background: transparent; color: var(--color-text-muted); font-size: 12px; }
  .chip[aria-pressed='true'] { border-color: rgba(139,92,246,.52); background: var(--color-accent-soft); color: var(--color-text); }
  .tool-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(245px, 1fr)); gap: 14px; }
  .tool-card { min-height: 230px; display: flex; flex-direction: column; align-items: stretch; padding: 18px; border: 1px solid var(--color-border); border-radius: var(--radius-lg); background: linear-gradient(145deg, var(--color-surface), var(--color-bg-elevated)); color: inherit; text-align: left; cursor: pointer; transition: border-color var(--transition-fast), transform var(--transition-fast), box-shadow var(--transition-fast); }
  .tool-card:hover, .tool-card:focus-visible { border-color: var(--color-border-strong); transform: translateY(-2px); box-shadow: var(--shadow-md); }
  .card-topline { display: flex; justify-content: space-between; align-items: center; margin-bottom: 14px; }
  .card-top-actions { display: flex; align-items: center; gap: 5px; }
  .tool-icon { display: grid; place-items: center; width: 38px; height: 38px; border: 1px solid rgba(167,139,250,.2); border-radius: 11px; background: var(--color-accent-soft); color: var(--color-accent-hover); font-weight: 700; }
  .warning-indicator { color: var(--color-warning); }
  .favorite-button { display: grid; place-items: center; width: 28px; height: 28px; border: 1px solid transparent; border-radius: 7px; background: transparent; color: var(--color-text-faint); }
  .favorite-button:hover { border-color: var(--color-border); color: var(--color-accent-hover); }
  .favorite-button[aria-pressed='true'] { color: var(--color-accent-hover); }
  .tool-name { font-size: 16px; font-weight: 600; }
  .tool-description { display: -webkit-box; min-height: 42px; overflow: hidden; margin-top: 5px; color: var(--color-text-muted); font-size: 12px; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; }
  .status-line, .tag-line { display: flex; flex-wrap: wrap; align-items: center; gap: 5px; margin-top: 10px; }
  .status-badge { padding: 2px 7px; border: 1px solid var(--color-border); border-radius: 5px; color: var(--color-text-muted); font-size: 9px; }
  .status-badge[data-status='idea'] { color: var(--color-info); }
  .status-badge[data-status='ready'] { color: var(--color-success); }
  .status-badge[data-status='archived'] { color: var(--color-warning); }
  .collection-chip { padding: 2px 7px; border-radius: 5px; background: var(--color-surface-2); color: var(--color-text-muted); font-size: 9px; }
  .tag-chip { padding: 2px 7px; border-radius: var(--radius-full); background: var(--color-accent-soft); color: var(--color-accent-hover); font-size: 9px; }
  .card-meta { display: flex; justify-content: space-between; margin-top: 13px; color: var(--color-text-faint); font-size: 11px; }
  .category { color: var(--color-accent-hover); }
  .badges, .users { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; }
  .badge, .users span { padding: 2px 7px; border: 1px solid var(--color-border); border-radius: 5px; color: var(--color-text-muted); font-size: 10px; }
  .users { margin-top: 8px; }
  .users span { border: 0; padding-left: 0; color: var(--color-text-faint); }
  .empty-state { display: grid; justify-items: center; gap: 8px; padding: 60px 16px; border: 1px dashed var(--color-border-strong); border-radius: var(--radius-lg); color: var(--color-text-muted); text-align: center; }
  .empty-state h3 { color: var(--color-text); font-size: 16px; }
  .empty-state p { font-size: 12px; }
  @media (max-width: 700px) { .catalog { padding: 24px 18px; } .section-heading { align-items: start; flex-direction: column; } .catalog-toolbar { flex-direction: column; } .category-filter select { flex: 1; } }
  .catalog { width: min(100%, 1260px); padding: clamp(24px, 4vw, 44px) clamp(18px, 4vw, 48px) 56px; }
  .section-heading { align-items: center; margin-bottom: 28px; }
  .eyebrow { font-size: 10px; letter-spacing: .14em; }
  h2 { font-size: clamp(24px, 3vw, 29px); }
  .section-description { max-width: 600px; font-size: 13px; line-height: 1.6; }
  .count { padding: 7px 11px; border-color: var(--color-border); background: rgba(23,26,34,.58); font-size: 11px; }
  .quick-section { margin-bottom: 22px; }
  .quick-heading { gap: 8px; margin-bottom: 10px; }
  .quick-heading h3 { color: var(--color-text); font-size: 11px; letter-spacing: .09em; }
  .quick-card { min-height: 37px; padding: 0 12px; border-color: rgba(58,64,84,.75); background: linear-gradient(145deg, var(--color-surface), rgba(19,22,32,.9)); color: var(--color-text); font-size: 12px; }
  .quick-card:hover { border-color: rgba(167,139,250,.5); background: var(--color-surface-2); }
  .catalog-controls { padding: 14px; border: 1px solid var(--color-border); border-radius: 14px; background: rgba(23,26,34,.6); box-shadow: var(--shadow-sm); }
  .catalog-toolbar { gap: 8px; }
  .search-field, .category-filter { min-height: 40px; border-radius: 9px; background: var(--color-bg-elevated); }
  .search-field { min-width: min(100%, 250px); }
  .search-field:focus-within, .category-filter:focus-within { border-color: rgba(167,139,250,.64); box-shadow: 0 0 0 3px rgba(139,92,246,.1); }
  .search-field input { font-size: 12px; }
  .category-filter { gap: 8px; }
  .category-filter select { max-width: 190px; font-size: 11px; }
  .collection-button { min-height: 40px; border-radius: 9px; background: var(--color-surface-2); color: var(--color-text); font-size: 12px; }
  .collection-button:hover { border-color: rgba(167,139,250,.5); background: var(--color-surface-3); }
  .filter-groups { justify-content: flex-start; align-items: center; gap: 12px 20px; margin: 13px 0 0; padding-top: 13px; border-top: 1px solid rgba(58,64,84,.58); }
  .filter-group { gap: 5px; }
  .filter-group > span { color: var(--color-text-faint); font-size: 10px; font-weight: 600; letter-spacing: .06em; text-transform: uppercase; }
  .chip { min-height: 29px; padding: 4px 10px; border-color: transparent; background: rgba(30,34,48,.55); font-size: 11px; }
  .chip:hover { border-color: var(--color-border-strong); color: var(--color-text); }
  .chip[aria-pressed='true'] { border-color: rgba(139,92,246,.38); background: var(--color-accent-soft); color: var(--color-accent-hover); }
  .archived-toggle { margin-left: auto; font-size: 11px; }
  .archived-toggle input { width: 15px; height: 15px; }
  .tool-grid { grid-template-columns: repeat(auto-fill, minmax(min(100%, 270px), 1fr)); gap: 16px; margin-top: 20px; }
  .tool-card { min-height: 244px; padding: 18px 19px 16px; border-color: rgba(58,64,84,.8); border-radius: 14px; background: linear-gradient(150deg, rgba(30,34,48,.74), rgba(19,22,32,.9)); }
  .tool-card:hover, .tool-card:focus-visible { border-color: rgba(167,139,250,.58); transform: translateY(-2px); box-shadow: var(--shadow-md), 0 0 0 1px rgba(139,92,246,.08); }
  .card-topline { margin-bottom: 12px; }
  .tool-icon { width: 40px; height: 40px; border-radius: 12px; background: linear-gradient(145deg, rgba(139,92,246,.18), rgba(96,165,250,.08)); font-size: 16px; }
  .favorite-button { width: 32px; height: 32px; border-radius: 9px; }
  .favorite-button[aria-pressed='true'] { border-color: rgba(139,92,246,.28); background: var(--color-accent-soft); }
  .tool-name { font-size: 16px; letter-spacing: -.015em; }
  .tool-description { min-height: 39px; margin-top: 5px; font-size: 12px; line-height: 1.55; }
  .status-line, .tag-line { gap: 6px; margin-top: 9px; }
  .status-badge { padding: 3px 8px; border-radius: var(--radius-full); background: rgba(30,34,48,.78); font-size: 10px; }
  .status-badge[data-status='development'] { color: var(--color-info); }
  .status-badge[data-status='ready'] { background: var(--color-success-soft); }
  .status-badge[data-status='archived'] { background: var(--color-warning-soft); }
  .collection-chip, .tag-chip { max-width: 100%; padding: 3px 8px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 10px; }
  .tag-chip { background: rgba(139,92,246,.11); }
  .card-meta { margin-top: auto; padding-top: 13px; font-size: 10px; }
  .badges, .users { gap: 5px; margin-top: 8px; }
  .badge, .users span { padding: 3px 8px; border-radius: var(--radius-full); font-size: 10px; }
  .users { margin-top: 5px; }
  .empty-state { margin-top: 20px; padding: 68px 20px; background: rgba(23,26,34,.32); }
  @media (max-width: 700px) {
    .catalog { padding: 24px 18px 36px; }
    .section-heading { gap: 12px; }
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
