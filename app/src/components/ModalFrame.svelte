<script lang="ts">
  import { X } from 'lucide-svelte';

  let {
    title,
    labelledBy,
    onClose,
    children,
  }: {
    title?: string;
    labelledBy?: string;
    onClose: () => void;
    children: import('svelte').Snippet;
  } = $props();
</script>

<div class="backdrop" role="presentation" onclick={(event) => event.target === event.currentTarget && onClose()}>
  <dialog
    open
    class="dialog"
    aria-modal="true"
    aria-label={labelledBy ? undefined : title}
    aria-labelledby={labelledBy}
    tabindex="-1"
  >
    <header class="dialog-header">
      {#if title}<h2 id={labelledBy}>{title}</h2>{/if}
      <button class="icon-button" type="button" aria-label="Fechar diálogo" onclick={onClose}><X size={18} /></button>
    </header>
    {@render children()}
  </dialog>
</div>

<style>
  .backdrop { position: fixed; z-index: 30; inset: 0; display: grid; place-items: center; padding: 20px; background: rgba(5,7,12,.78); backdrop-filter: blur(5px); }
  .dialog { position: relative; width: min(100%, 600px); max-height: min(88vh, 800px); margin: 0; padding: 0; overflow: auto; border: 1px solid var(--color-border-strong); border-radius: var(--radius-lg); background: var(--color-bg-elevated); color: var(--color-text); box-shadow: var(--shadow-lg); }
  .dialog-header { position: sticky; top: 0; z-index: 1; display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 19px 22px; border-bottom: 1px solid var(--color-border); background: var(--color-bg-elevated); }
  .dialog-header h2 { font-size: 18px; }
  .icon-button { display: grid; place-items: center; width: 34px; height: 34px; border: 1px solid transparent; border-radius: 8px; background: transparent; color: var(--color-text-muted); }
  .icon-button:hover { border-color: var(--color-border); background: var(--color-surface); color: var(--color-text); }
</style>
