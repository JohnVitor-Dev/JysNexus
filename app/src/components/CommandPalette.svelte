<script lang="ts">
  import { onMount } from 'svelte';
  import { ArrowUpRight, RotateCw, Search, Wrench } from 'lucide-svelte';
  import type { Tool } from '../lib/api';
  import { searchableToolText, trapFocus } from '../lib/presentation';
  import ModalFrame from './ModalFrame.svelte';

  type Action = { id: string; title: string; detail: string; run: () => void; icon: 'rescan' | 'new' | 'problems' };
  let {
    tools,
    onClose,
    onOpenTool,
    actions,
  }: {
    tools: Tool[];
    onClose: () => void;
    onOpenTool: (id: string) => void;
    actions: Action[];
  } = $props();

  let query = $state('');
  let activeIndex = $state(0);
  let input: HTMLInputElement;
  const normalized = (value: string) => value.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLocaleLowerCase().trim();
  let matchingTools = $derived(
    tools
      .map((tool) => {
        const text = searchableToolText(tool);
        const needle = normalized(query);
        const index = needle ? text.indexOf(needle) : 0;
        return { tool, score: index < 0 ? 0 : (tool.name.toLocaleLowerCase().includes(needle) || tool.id.includes(needle) ? 3 : 1) };
      })
      .filter(({ tool }) => !query || searchableToolText(tool).includes(normalized(query)))
      .sort((a, b) => b.score - a.score || a.tool.name.localeCompare(b.tool.name))
      .map(({ tool }) => tool),
  );
  let matchingActions = $derived(actions.filter((action) => !query || normalized(`${action.title} ${action.detail}`).includes(normalized(query))));
  let resultCount = $derived(matchingTools.length + matchingActions.length);

  onMount(() => input?.focus());

  function choose(index: number): void {
    if (index < matchingTools.length) onOpenTool(matchingTools[index].id);
    else matchingActions[index - matchingTools.length]?.run();
  }

  function handleKeydown(event: KeyboardEvent): void {
    trapFocus(event, event.currentTarget instanceof HTMLElement ? event.currentTarget : null);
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
      onClose();
    }
  }

  function chooseAndClose(index: number): void {
    choose(index);
    onClose();
  }
</script>

<div class="palette-backdrop" role="presentation" onclick={(event) => event.target === event.currentTarget && onClose()}>
  <dialog open class="palette" aria-modal="true" aria-label="Busca rápida" onkeydown={handleKeydown}>
    <label class="palette-search">
      <Search size={19} aria-hidden="true" />
      <span class="sr-only">Buscar ferramenta ou ação</span>
      <input bind:this={input} bind:value={query} oninput={() => (activeIndex = 0)} placeholder="Buscar ferramentas e ações…" />
      <kbd>ESC</kbd>
    </label>
    <div class="results" role="listbox" aria-label="Resultados da busca">
      {#each matchingTools as tool, index (tool.id)}
        <button
          class={activeIndex === index ? 'result active' : 'result'}
          type="button"
          role="option"
          aria-selected={activeIndex === index}
          onclick={() => chooseAndClose(index)}
        >
          <span class="result-mark"><Wrench size={15} aria-hidden="true" /></span>
          <span class="result-copy"><strong>{tool.name}</strong><small>{tool.description}</small></span>
          <span class="result-kind">{tool.category}</span>
          <ArrowUpRight size={14} aria-hidden="true" />
        </button>
      {/each}
      {#each matchingActions as action, index (action.id)}
        <button
          class={activeIndex === matchingTools.length + index ? 'result active' : 'result'}
          type="button"
          role="option"
          aria-selected={activeIndex === matchingTools.length + index}
          onclick={() => chooseAndClose(matchingTools.length + index)}
        >
          <span class="result-mark">{#if action.icon === 'rescan'}<RotateCw size={15} />{:else if action.icon === 'new'}<Wrench size={15} />{:else}<ArrowUpRight size={15} />{/if}</span>
          <span class="result-copy"><strong>{action.title}</strong><small>{action.detail}</small></span>
          <ArrowUpRight size={14} aria-hidden="true" />
        </button>
      {/each}
      {#if !resultCount}<p class="no-results">Nenhum resultado para “{query}”.</p>{/if}
    </div>
    <footer class="palette-footer"><span><kbd>↑</kbd><kbd>↓</kbd> navegar</span><span><kbd>↵</kbd> abrir</span><span><kbd>Esc</kbd> fechar</span></footer>
  </dialog>
</div>

<style>
  .palette-backdrop { position: fixed; z-index: 40; inset: 0; display: flex; justify-content: center; align-items: flex-start; padding: min(16vh, 120px) 18px 20px; background: rgba(5,7,12,.78); backdrop-filter: blur(5px); }
  .palette { position: relative; width: min(100%, 680px); max-height: min(70vh, 620px); margin: 0; padding: 0; overflow: hidden; border: 1px solid var(--color-border-strong); border-radius: var(--radius-lg); background: var(--color-bg-elevated); color: var(--color-text); box-shadow: var(--shadow-lg); }
  .palette-search { display: flex; align-items: center; gap: 12px; height: 62px; padding: 0 20px; color: var(--color-accent-hover); border-bottom: 1px solid var(--color-border); }
  input { flex: 1; min-width: 0; border: 0; outline: 0; background: transparent; color: var(--color-text); font-size: 16px; }
  input::placeholder { color: var(--color-text-faint); }
  kbd { padding: 3px 6px; border: 1px solid var(--color-border); border-radius: 5px; color: var(--color-text-faint); font-size: 10px; }
  .results { max-height: calc(min(70vh, 620px) - 110px); overflow: auto; padding: 8px; }
  .result { display: flex; align-items: center; width: 100%; gap: 10px; padding: 10px; border: 1px solid transparent; border-radius: 8px; background: transparent; color: var(--color-text-muted); text-align: left; }
  .result:hover, .result.active { border-color: var(--color-border); background: var(--color-surface); color: var(--color-text); }
  .result-mark { display: grid; place-items: center; width: 32px; height: 32px; flex: 0 0 auto; border-radius: 8px; background: var(--color-accent-soft); color: var(--color-accent-hover); }
  .result-copy { display: grid; min-width: 0; flex: 1; gap: 2px; }
  .result-copy strong { font-size: 13px; font-weight: 600; }
  .result-copy small { overflow: hidden; color: var(--color-text-faint); font-size: 11px; text-overflow: ellipsis; white-space: nowrap; }
  .result-kind { color: var(--color-text-faint); font-size: 11px; }
  .no-results { padding: 24px 14px; color: var(--color-text-muted); text-align: center; }
  .palette-footer { display: flex; justify-content: flex-end; gap: 17px; padding: 11px 16px; border-top: 1px solid var(--color-border); color: var(--color-text-faint); font-size: 10px; }
  .palette-footer span { display: inline-flex; align-items: center; gap: 5px; }
</style>
