<script lang="ts">
  import { onMount } from 'svelte';
  import {
    ArrowDownToLine,
    ArrowUpRight,
    Folder,
    FolderPlus,
    Package,
    Plug,
    RotateCw,
    Search,
    Settings,
    Wrench,
  } from 'lucide-svelte';
  import type { Collection, OrganizationView, SearchHit, Tool } from '../lib/api';
  import { normalizeText, searchableToolText, toolTypeLabels, trapFocus } from '../lib/presentation';

  type Action = {
    id: string;
    title: string;
    detail: string;
    run: () => void;
    icon: 'rescan' | 'new' | 'problems' | 'update' | 'store' | 'integrations' | 'batch' | 'prefs';
  };
  let {
    tools,
    organization,
    searchCatalog,
    onClose,
    onOpenTool,
    onOpenToolFolder,
    onSelectCollection,
    actions,
  }: {
    tools: Tool[];
    organization: OrganizationView | null;
    searchCatalog?: (query: string, includeArchived: boolean) => Promise<SearchHit[]>;
    onClose: () => void;
    onOpenTool: (id: string) => void;
    onOpenToolFolder?: (id: string) => void;
    onSelectCollection?: (collectionId: string) => void;
    actions: Action[];
  } = $props();

  let query = $state('');
  let activeIndex = $state(0);
  let includeArchived = $state(false);
  let hits = $state<SearchHit[]>([]);
  let searchFailed = $state(false);
  let searching = $state(false);
  let requestSeq = 0;
  let input: HTMLInputElement;
  const archived = (tool: Tool) => (organization?.tools[tool.id]?.status ?? tool.status) === 'archived';

  let localTools = $derived(
    tools
      .filter((tool) => includeArchived || !archived(tool))
      .map((tool) => {
        const text = searchableToolText(tool);
        const needle = normalizeText(query);
        const index = needle ? text.indexOf(needle) : 0;
        return {
          tool,
          score: index < 0 ? 0 : tool.name.toLocaleLowerCase().includes(needle) || tool.id.includes(needle) ? 3 : 1,
        };
      })
      .filter(({ tool }) => !query || searchableToolText(tool).includes(normalizeText(query)))
      .sort((a, b) => b.score - a.score || a.tool.name.localeCompare(b.tool.name))
      .map(({ tool }) => tool),
  );

  type ToolResult = { tool: Tool; hit?: SearchHit };
  let toolResults = $derived.by<ToolResult[]>(() => {
    if (!query.trim() || !searchCatalog || searchFailed) {
      return localTools.map((tool) => ({ tool }));
    }
    const byId = new Map(tools.map((tool) => [tool.id, tool]));
    return hits
      .map((hit) => ({ hit, tool: byId.get(hit.toolId) }))
      .filter((item): item is { hit: SearchHit; tool: Tool } => Boolean(item.tool))
      .map(({ tool, hit }) => ({ tool, hit }));
  });

  let matchingCollections = $derived<Collection[]>(
    onSelectCollection && organization?.collections.length
      ? organization.collections.filter(
          (col) =>
            !query ||
            normalizeText(`${col.name} ${col.description} ${col.id}`).includes(normalizeText(query)),
        )
      : [],
  );

  let matchingActions = $derived(
    actions.filter((action) => !query || normalizeText(`${action.title} ${action.detail}`).includes(normalizeText(query))),
  );
  let resultCount = $derived(toolResults.length + matchingCollections.length + matchingActions.length);

  $effect(() => {
    const currentQuery = query.trim();
    includeArchived;
    const seq = ++requestSeq;
    if (!currentQuery) {
      hits = [];
      searchFailed = false;
      searching = false;
      return;
    }
    if (!searchCatalog) return;
    searching = true;
    searchFailed = false;
    const timer = setTimeout(async () => {
      try {
        const found = await searchCatalog(currentQuery, includeArchived);
        if (seq === requestSeq) hits = found;
      } catch {
        if (seq === requestSeq) {
          hits = [];
          searchFailed = true;
        }
      } finally {
        if (seq === requestSeq) searching = false;
      }
    }, 120);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    query;
    includeArchived;
    hits;
    activeIndex = 0;
  });

  onMount(() => input?.focus());

  function originLabel(hit: SearchHit): string {
    if (hit.origin === 'tag') return hit.field;
    if (hit.origin === 'page') return hit.field;
    if (hit.origin === 'docs') return 'Documentação';
    return 'Metadados';
  }

  function choose(index: number): void {
    if (index < toolResults.length) {
      onOpenTool(toolResults[index].tool.id);
    } else if (index < toolResults.length + matchingCollections.length) {
      const col = matchingCollections[index - toolResults.length];
      if (col) onSelectCollection?.(col.id);
    } else {
      matchingActions[index - toolResults.length - matchingCollections.length]?.run();
    }
  }

  function handleKeydown(event: KeyboardEvent): void {
    trapFocus(event, event.currentTarget instanceof HTMLElement ? event.currentTarget : null);
    if ((event.ctrlKey || event.metaKey) && event.key.toLocaleLowerCase() === 'o') {
      if (activeIndex < toolResults.length && onOpenToolFolder) {
        event.preventDefault();
        onOpenToolFolder(toolResults[activeIndex].tool.id);
        onClose();
      }
      return;
    }
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      activeIndex = resultCount ? (activeIndex + 1) % resultCount : 0;
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      activeIndex = resultCount ? (activeIndex - 1 + resultCount) % resultCount : 0;
    } else if (event.key === 'Enter' && resultCount) {
      event.preventDefault();
      choose(activeIndex);
    } else if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      onClose();
    }
  }

  function chooseAndClose(index: number): void {
    choose(index);
  }
</script>

<div class="palette-backdrop" role="presentation" onclick={(event) => event.target === event.currentTarget && onClose()}>
  <dialog open class="palette" aria-modal="true" aria-label="Busca rápida" onkeydown={handleKeydown}>
    <label class="palette-search">
      <Search size={19} aria-hidden="true" />
      <span class="sr-only">Buscar ferramenta ou ação</span>
      <input bind:this={input} bind:value={query} oninput={() => (activeIndex = 0)} placeholder="Buscar ferramentas e ações." />
      <kbd>ESC</kbd>
    </label>
    <div class="palette-options">
      <label class="include-archived">
        <input type="checkbox" bind:checked={includeArchived} />
        <span>Incluir arquivadas</span>
      </label>
      {#if searching}<span class="searching">Buscando…</span>{/if}
    </div>
    <div class="results" role="listbox" aria-label="Resultados da busca">
      {#each toolResults as result, index (result.tool.id)}
        <button
          class={activeIndex === index ? 'result active' : 'result'}
          type="button"
          role="option"
          aria-selected={activeIndex === index}
          onclick={() => chooseAndClose(index)}
        >
          <span class="result-mark"><Wrench size={15} aria-hidden="true" /></span>
          <span class="result-copy">
            <strong>{result.tool.name}</strong>
            <small>{result.hit?.snippet || result.tool.description}</small>
          </span>
          {#if result.hit}
            <span class="result-kind" data-origin={result.hit.origin}>{originLabel(result.hit)}</span>
          {:else}
            <span class="result-kind">{result.tool.category || toolTypeLabels[result.tool.type]}</span>
          {/if}
          <ArrowUpRight size={14} aria-hidden="true" />
        </button>
      {/each}
      {#each matchingCollections as collection, index (collection.id)}
        <button
          class={activeIndex === toolResults.length + index ? 'result active' : 'result'}
          type="button"
          role="option"
          aria-selected={activeIndex === toolResults.length + index}
          onclick={() => chooseAndClose(toolResults.length + index)}
        >
          <span class="result-mark"><Folder size={15} aria-hidden="true" /></span>
          <span class="result-copy">
            <strong>{collection.name}</strong>
            <small>{collection.description || 'Abrir coleção no catálogo'}</small>
          </span>
          <span class="result-kind">Coleção</span>
          <ArrowUpRight size={14} aria-hidden="true" />
        </button>
      {/each}
      {#each matchingActions as action, index (action.id)}
        <button
          class={activeIndex === toolResults.length + matchingCollections.length + index ? 'result active' : 'result'}
          type="button"
          role="option"
          aria-selected={activeIndex === toolResults.length + matchingCollections.length + index}
          onclick={() => chooseAndClose(toolResults.length + matchingCollections.length + index)}
        >
          <span class="result-mark">
            {#if action.icon === 'rescan'}<RotateCw size={15} />
            {:else if action.icon === 'new'}<Wrench size={15} />
            {:else if action.icon === 'update'}<ArrowDownToLine size={15} />
            {:else if action.icon === 'store'}<Package size={15} />
            {:else if action.icon === 'integrations'}<Plug size={15} />
            {:else if action.icon === 'batch'}<FolderPlus size={15} />
            {:else if action.icon === 'prefs'}<Settings size={15} />
            {:else}<ArrowUpRight size={15} />{/if}
          </span>
          <span class="result-copy"><strong>{action.title}</strong><small>{action.detail}</small></span>
          <ArrowUpRight size={14} aria-hidden="true" />
        </button>
      {/each}
      {#if !resultCount && !searching}<p class="no-results">Nenhum resultado para "{query}".</p>{/if}
    </div>
    <footer class="palette-footer">
      <span><kbd>↑</kbd><kbd>↓</kbd> navegar</span>
      <span><kbd>Enter</kbd> abrir</span>
      {#if onOpenToolFolder}<span><kbd>Ctrl+O</kbd> pasta</span>{/if}
      <span><kbd>Esc</kbd> fechar</span>
    </footer>
  </dialog>
</div>

<style>
  .palette-backdrop { position: fixed; z-index: 40; inset: 0; display: flex; justify-content: center; align-items: flex-start; padding: clamp(48px, 12vh, 120px) 18px 20px; background: rgba(5,7,12,.78); backdrop-filter: blur(5px); }
  .palette { position: relative; width: min(100%, 680px); max-height: min(70vh, 620px); margin: 0; padding: 0; overflow: hidden; border: 1px solid rgba(87,95,120,.75); border-radius: 16px; background: rgba(19,22,32,.98); color: var(--color-text); box-shadow: 0 28px 80px rgba(0,0,0,.6), 0 0 0 1px rgba(139,92,246,.06); }
  .palette-search { display: flex; align-items: center; gap: 12px; height: 68px; padding: 0 21px; color: var(--color-accent-hover); border-bottom: 1px solid var(--color-border); }
  input { flex: 1; min-width: 0; border: 0; outline: 0; background: transparent; color: var(--color-text); font-size: 17px; }
  input::placeholder { color: var(--color-text-muted); }
  kbd { padding: 3px 6px; border: 1px solid var(--color-border); border-radius: 5px; color: var(--color-text-muted); font-size: 10px; }
  .palette-options { display: flex; align-items: center; justify-content: space-between; gap: 10px; min-height: 38px; padding: 7px 19px; border-bottom: 1px solid var(--color-border); color: var(--color-text-muted); font-size: 11px; }
  .include-archived { display: inline-flex; align-items: center; gap: 6px; }
  .include-archived input { flex: 0 0 auto; accent-color: var(--color-accent); }
  .results { max-height: calc(min(70vh, 620px) - 148px); overflow: auto; padding: 10px; }
  .result { display: flex; align-items: center; width: 100%; min-height: 58px; gap: 12px; padding: 9px 11px; border: 1px solid transparent; border-radius: 10px; background: transparent; color: var(--color-text-muted); text-align: left; }
  .result:hover, .result.active { border-color: rgba(167,139,250,.2); background: linear-gradient(90deg, rgba(139,92,246,.12), rgba(30,34,48,.78)); color: var(--color-text); }
  .result-mark { display: grid; place-items: center; width: 36px; height: 36px; flex: 0 0 auto; border: 1px solid rgba(139,92,246,.1); border-radius: 10px; background: var(--color-accent-soft); color: var(--color-accent-hover); }
  .result-copy { display: grid; min-width: 0; flex: 1; gap: 2px; }
  .result-copy strong { font-size: 13px; font-weight: 600; }
  .result-copy small { overflow: hidden; color: var(--color-text-muted); font-size: 11px; text-overflow: ellipsis; white-space: nowrap; }
  .result-kind { max-width: 130px; overflow: hidden; text-overflow: ellipsis; color: var(--color-text-muted); font-size: 10px; white-space: nowrap; }
  .result-kind[data-origin='tag'], .result-kind[data-origin='page'], .result-kind[data-origin='docs'] { color: var(--color-accent-hover); }
  .no-results { padding: 36px 14px; color: var(--color-text-muted); text-align: center; }
  .palette-footer { display: flex; justify-content: flex-end; min-height: 39px; gap: 15px; padding: 9px 17px; border-top: 1px solid var(--color-border); background: rgba(15,17,23,.38); color: var(--color-text-muted); font-size: 10px; }
  .palette-footer span { display: inline-flex; align-items: center; gap: 5px; }
  @media (max-width: 560px) {
    .palette-backdrop { align-items: flex-start; padding: 32px 10px 10px; }
    .palette { max-height: calc(100vh - 44px); border-radius: 13px; }
    .palette-search { height: 58px; padding: 0 14px; }
    .palette-options { padding-right: 13px; padding-left: 13px; }
    .results { max-height: calc(100vh - 190px); }
    .result { gap: 8px; padding: 8px; }
    .result-kind { display: none; }
    .palette-footer { justify-content: space-between; gap: 5px; padding-right: 10px; padding-left: 10px; }
  }
</style>
