<script lang="ts">
  import { Search, SlidersHorizontal, TriangleAlert } from 'lucide-svelte';
  import type { InterfaceKind, Tool, ToolIssue, UserType } from '../lib/api';
  import { interfaceLabels, searchableToolText } from '../lib/presentation';

  let {
    tools,
    issues,
    onOpen,
  }: {
    tools: Tool[];
    issues: ToolIssue[];
    onOpen: (id: string) => void;
  } = $props();

  let query = $state('');
  let kindFilter = $state<InterfaceKind | 'all'>('all');
  let userFilter = $state<UserType | 'all'>('all');
  let categoryFilter = $state('all');
  let categories = $derived([...new Set(tools.map((tool) => tool.category))].sort());
  let filtered = $derived(
    tools.filter((tool) => {
      const textMatches = searchableToolText(tool).includes(
        query.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLocaleLowerCase(),
      );
      const kindMatches = kindFilter === 'all' || Boolean(tool.interfaces[kindFilter]);
      const userMatches = userFilter === 'all' || tool.users.includes(userFilter);
      return textMatches && kindMatches && userMatches && (categoryFilter === 'all' || tool.category === categoryFilter);
    }),
  );

  const kinds: Array<InterfaceKind | 'all'> = ['all', 'app', 'cli', 'mcp', 'skill'];
  const users: Array<UserType | 'all'> = ['all', 'human', 'agent'];
  const kindNames: Record<(typeof kinds)[number], string> = { all: 'Todos', ...interfaceLabels };
  const userNames: Record<(typeof users)[number], string> = { all: 'Todos', human: 'Humano', agent: 'Agente' };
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
  </div>

  {#if filtered.length}
    <div class="tool-grid">
      {#each filtered as tool (tool.id)}
        <button class="tool-card" type="button" onclick={() => onOpen(tool.id)} aria-label={`Abrir ${tool.name}`}>
          <div class="card-topline">
            <span class="tool-icon" aria-hidden="true">{tool.name.slice(0, 1).toLocaleUpperCase()}</span>
            {#if tool.warnings.length || issues.some((issue) => issue.toolId === tool.id)}
              <span class="warning-indicator" title="A ferramenta possui avisos">
                <TriangleAlert size={15} aria-label="Possui avisos" />
              </span>
            {/if}
          </div>
          <span class="tool-name">{tool.name}</span>
          <span class="tool-description">{tool.description}</span>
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
        </button>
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

<style>
  .catalog { width: min(100%, 1180px); margin: 0 auto; padding: 32px 36px 48px; }
  .section-heading { display: flex; align-items: end; justify-content: space-between; gap: 24px; margin-bottom: 24px; }
  .eyebrow { color: var(--color-accent-hover); font-size: 11px; font-weight: 700; letter-spacing: .11em; text-transform: uppercase; }
  h2 { margin-top: 5px; font-size: 25px; letter-spacing: -.03em; }
  .section-description { margin-top: 5px; color: var(--color-text-muted); }
  .count { padding: 6px 10px; color: var(--color-text-muted); border: 1px solid var(--color-border); border-radius: var(--radius-full); white-space: nowrap; font-size: 12px; }
  .catalog-toolbar { display: flex; gap: 12px; }
  .search-field, .category-filter { display: flex; align-items: center; gap: 10px; min-height: 42px; padding: 0 12px; border: 1px solid var(--color-border); border-radius: var(--radius-md); background: var(--color-surface); color: var(--color-text-muted); }
  .search-field { flex: 1; min-width: 180px; }
  input, select { width: 100%; min-width: 0; border: 0; outline: 0; background: transparent; }
  input::placeholder { color: var(--color-text-faint); }
  kbd { padding: 2px 6px; border: 1px solid var(--color-border-strong); border-radius: 4px; color: var(--color-text-faint); white-space: nowrap; font-size: 10px; }
  .category-filter select { width: auto; color: var(--color-text); }
  .filter-groups { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 12px 24px; margin: 18px 0 22px; }
  .filter-group { display: flex; align-items: center; flex-wrap: wrap; gap: 7px; }
  .filter-group > span { margin-right: 4px; color: var(--color-text-faint); font-size: 12px; }
  .chip { padding: 5px 11px; border: 1px solid var(--color-border); border-radius: var(--radius-full); background: transparent; color: var(--color-text-muted); font-size: 12px; }
  .chip[aria-pressed='true'] { border-color: rgba(139,92,246,.52); background: var(--color-accent-soft); color: var(--color-text); }
  .tool-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(245px, 1fr)); gap: 14px; }
  .tool-card { min-height: 230px; display: flex; flex-direction: column; align-items: stretch; padding: 18px; border: 1px solid var(--color-border); border-radius: var(--radius-lg); background: linear-gradient(145deg, var(--color-surface), var(--color-bg-elevated)); color: inherit; text-align: left; transition: border-color var(--transition-fast), transform var(--transition-fast), box-shadow var(--transition-fast); }
  .tool-card:hover { border-color: var(--color-border-strong); transform: translateY(-2px); box-shadow: var(--shadow-md); }
  .card-topline { display: flex; justify-content: space-between; align-items: center; margin-bottom: 14px; }
  .tool-icon { display: grid; place-items: center; width: 38px; height: 38px; border: 1px solid rgba(167,139,250,.2); border-radius: 11px; background: var(--color-accent-soft); color: var(--color-accent-hover); font-weight: 700; }
  .warning-indicator { color: var(--color-warning); }
  .tool-name { font-size: 16px; font-weight: 600; }
  .tool-description { display: -webkit-box; min-height: 42px; overflow: hidden; margin-top: 5px; color: var(--color-text-muted); font-size: 12px; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; }
  .card-meta { display: flex; justify-content: space-between; margin-top: 15px; color: var(--color-text-faint); font-size: 11px; }
  .category { color: var(--color-accent-hover); }
  .badges, .users { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 12px; }
  .badge, .users span { padding: 2px 7px; border: 1px solid var(--color-border); border-radius: 5px; color: var(--color-text-muted); font-size: 10px; }
  .users { margin-top: 8px; }
  .users span { border: 0; padding-left: 0; color: var(--color-text-faint); }
  .empty-state { display: grid; justify-items: center; gap: 8px; padding: 60px 16px; border: 1px dashed var(--color-border-strong); border-radius: var(--radius-lg); color: var(--color-text-muted); text-align: center; }
  .empty-state h3 { color: var(--color-text); font-size: 16px; }
  .empty-state p { font-size: 12px; }
  @media (max-width: 700px) { .catalog { padding: 24px 18px; } .section-heading { align-items: start; flex-direction: column; } .catalog-toolbar { flex-direction: column; } .category-filter select { flex: 1; } }
</style>
