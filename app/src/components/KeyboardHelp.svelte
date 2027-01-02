<script lang="ts">
  import { onMount } from 'svelte';
  import { trapFocus } from '../lib/presentation';
  import ModalFrame from './ModalFrame.svelte';

  let { onClose }: { onClose: () => void } = $props();
  let dialog: HTMLElement;
  onMount(() => dialog?.focus());
  function handleKeydown(event: KeyboardEvent) {
    trapFocus(event, dialog);
    if (event.key === 'Escape') onClose();
  }
</script>

<div role="presentation" onkeydown={handleKeydown}>
  <ModalFrame title="Atalhos de teclado" onClose={onClose}>
    <div bind:this={dialog} class="help-content" tabindex="-1">
      <p>Use estes atalhos para navegar rapidamente pelo JysNexus.</p>
      <dl>
        <div><dt><kbd>Ctrl</kbd> + <kbd>K</kbd></dt><dd>Abrir busca rápida</dd></div>
        <div><dt><kbd>Ctrl</kbd> + <kbd>,</kbd></dt><dd>Abrir preferências</dd></div>
        <div><dt><kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd></dt><dd>Reescanear catálogo</dd></div>
        <div><dt><kbd>?</kbd></dt><dd>Mostrar esta ajuda</dd></div>
        <div><dt><kbd>G</kbd>, depois <kbd>H</kbd></dt><dd>Voltar ao catálogo</dd></div>
        <div><dt><kbd>Esc</kbd></dt><dd>Fechar diálogo ou busca</dd></div>
        <div><dt><kbd>↑</kbd> / <kbd>↓</kbd></dt><dd>Navegar pelos resultados da busca</dd></div>
        <div><dt><kbd>Enter</kbd></dt><dd>Abrir o item selecionado</dd></div>
      </dl>
      <button class="button primary" type="button" onclick={onClose}>Entendi</button>
    </div>
  </ModalFrame>
</div>

<style>
  .help-content { padding: 20px 22px 22px; }
  .help-content > p { margin-bottom: 16px; color: var(--color-text-muted); }
  dl { display: grid; gap: 0; margin: 0 0 21px; }
  dl > div { display: flex; align-items: center; justify-content: space-between; gap: 14px; padding: 11px 0; border-bottom: 1px solid var(--color-border); }
  dt { display: flex; gap: 5px; }
  dd { margin: 0; color: var(--color-text-muted); text-align: right; }
  kbd { padding: 3px 6px; border: 1px solid var(--color-border-strong); border-radius: 5px; color: var(--color-text); font: 11px var(--font-mono); }
  .button { min-height: 38px; padding: 0 15px; border: 0; border-radius: var(--radius-md); background: var(--color-accent); color: white; font-weight: 600; }
</style>
