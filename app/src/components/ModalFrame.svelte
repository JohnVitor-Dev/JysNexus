<script lang="ts">
  import { onMount } from 'svelte';
  import { X } from 'lucide-svelte';
  import { trapFocus } from '../lib/presentation';

  let {
    title,
    labelledBy,
    closeDisabled = false,
    onClose,
    children,
  }: {
    title?: string;
    labelledBy?: string;
    closeDisabled?: boolean;
    onClose: () => void;
    children: import('svelte').Snippet;
  } = $props();

  let dialogElement: HTMLDialogElement;

  onMount(() => {
    const previousFocus =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;
    const firstFocusable = dialogElement?.querySelector<HTMLElement>(
      'input:not(:disabled), select:not(:disabled), textarea:not(:disabled), button:not(:disabled):not(.dialog-close-btn)',
    );
    (firstFocusable ?? dialogElement)?.focus();
    return () => {
      queueMicrotask(() => {
        const openDialogs = document.querySelectorAll('dialog[open]');
        const topDialog = openDialogs.length ? openDialogs[openDialogs.length - 1] : null;
        if (
          previousFocus &&
          previousFocus.isConnected &&
          (!topDialog || topDialog.contains(previousFocus))
        ) {
          previousFocus.focus();
        }
      });
    };
  });

  function requestClose(): void {
    if (!closeDisabled) onClose();
  }

  function handleKeydown(event: KeyboardEvent): void {
    trapFocus(event, dialogElement);
  }

  function handleWindowKeydown(event: KeyboardEvent): void {
    if (event.key !== 'Escape' || !dialogElement) return;
    const openDialogs = document.querySelectorAll('dialog[open]');
    if (openDialogs[openDialogs.length - 1] !== dialogElement) return;
    event.preventDefault();
    event.stopPropagation();
    requestClose();
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<div class="backdrop" role="presentation" onclick={(event) => event.target === event.currentTarget && requestClose()}>
  <dialog
    bind:this={dialogElement}
    open
    class="dialog"
    aria-modal="true"
    aria-label={labelledBy ? undefined : title}
    aria-labelledby={labelledBy}
    tabindex="-1"
    onkeydown={handleKeydown}
  >
    <header class="dialog-header">
      {#if title}<h2 id={labelledBy}>{title}</h2>{/if}
      <button
        class="icon-button dialog-close-btn"
        type="button"
        aria-label="Fechar diálogo"
        disabled={closeDisabled}
        onclick={requestClose}
      ><X size={18} /></button>
    </header>
    {@render children()}
  </dialog>
</div>

<style>
  .backdrop { position: fixed; z-index: 30; inset: 0; display: grid; place-items: center; padding: clamp(12px, 3vw, 28px); background: rgba(5,7,12,.82); backdrop-filter: blur(5px); }
  .dialog { position: relative; width: min(100%, 600px); max-height: min(88vh, 800px); margin: 0; padding: 0; overflow: auto; border: 1px solid rgba(87,95,120,.8); border-radius: 16px; background: linear-gradient(145deg, #171a22, #131620); color: var(--color-text); box-shadow: var(--shadow-lg); }
  .dialog-header { position: sticky; top: 0; z-index: 1; display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 18px 22px; border-bottom: 1px solid var(--color-border); background: rgba(19,22,32,.96); }
  .dialog-header h2 { font-size: 18px; letter-spacing: -.02em; }
  .icon-button { display: grid; place-items: center; width: 36px; height: 36px; border: 1px solid transparent; border-radius: 9px; background: transparent; color: var(--color-text-muted); }
  .icon-button:hover:not(:disabled) { border-color: var(--color-border); background: var(--color-surface); color: var(--color-text); }
  .icon-button:disabled { opacity: .45; cursor: not-allowed; }
  @media(max-width: 560px) {
    .backdrop { place-items: end center; padding: 10px; }
    .dialog { width: 100%; max-height: calc(100vh - 20px); border-radius: 16px 16px 12px 12px; }
    .dialog-header { padding: 15px 17px; }
  }
</style>
