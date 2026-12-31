<script lang="ts">
  import { onMount } from 'svelte';
  import { LoaderCircle, Save } from 'lucide-svelte';
  import type { AppBindings } from '../lib/bindings';
  import { errorMessage } from '../lib/api';
  import ModalFrame from './ModalFrame.svelte';

  let {
    bindings,
    onClose,
    onToast,
  }: {
    bindings: AppBindings;
    onClose: () => void;
    onToast: (message: string, kind?: 'success' | 'error' | 'info') => void;
  } = $props();

  let editorArgv = $state('');
  let terminalArgv = $state('');
  let loading = $state(true);
  let saving = $state(false);
  let formError = $state('');

  onMount(async () => {
    try {
      const preferences = await bindings.api.getPreferences();
      editorArgv = preferences['shortcut.editor.argv'] ?? '';
      terminalArgv = preferences['shortcut.terminal.argv'] ?? '';
    } catch (error) {
      formError = errorMessage(error);
    } finally {
      loading = false;
    }
  });

  function validateArgv(raw: string, label: string): string | null {
    if (!raw.trim()) return null;
    let parsed: unknown;
    try {
      parsed = JSON.parse(raw);
    } catch {
      return `${label}: JSON inválido. Informe uma lista JSON de argumentos, ex.: ["code", "{path}"].`;
    }
    if (
      !Array.isArray(parsed) ||
      parsed.length === 0 ||
      parsed.some((item) => typeof item !== 'string' || !item.trim())
    ) {
      return `${label}: informe uma lista JSON não vazia de strings, ex.: ["code", "{path}"].`;
    }
    return null;
  }

  async function save(): Promise<void> {
    formError = '';
    const validation =
      validateArgv(editorArgv, 'Editor') ?? validateArgv(terminalArgv, 'Terminal');
    if (validation) {
      formError = validation;
      return;
    }
    saving = true;
    try {
      await bindings.api.setPreference('shortcut.editor.argv', editorArgv.trim());
      await bindings.api.setPreference('shortcut.terminal.argv', terminalArgv.trim());
      onToast('Preferências salvas.', 'success');
      onClose();
    } catch (error) {
      formError = errorMessage(error);
    } finally {
      saving = false;
    }
  }
</script>

<ModalFrame title="Preferências" {onClose}>
  <div class="prefs-content">
    {#if loading}
      <p class="muted"><LoaderCircle size={14} class="spin" /> Carregando preferências.</p>
    {:else}
      <p class="lead">
        Atalhos externos executam o comando diretamente, sem shell e sem detecção automática.
        Use uma lista JSON de argumentos; <code>{'{path}'}</code> é substituído pela pasta da ferramenta
        (se ausente, a pasta é adicionada ao final). Deixe vazio para desativar. No Windows use
        executáveis nativos (<code>.exe</code>/<code>.com</code>).
      </p>
      <label class="field">
        <span>Argumentos do editor (JSON)</span>
        <input
          type="text"
          bind:value={editorArgv}
          placeholder={JSON.stringify(['code', '{path}'])}
          aria-label="Argumentos do editor (JSON)"
        />
      </label>
      <label class="field">
        <span>Argumentos do terminal (JSON)</span>
        <input
          type="text"
          bind:value={terminalArgv}
          placeholder={JSON.stringify(['wt', '-d', '{path}'])}
          aria-label="Argumentos do terminal (JSON)"
        />
      </label>
      {#if formError}<p class="form-error" role="alert">{formError}</p>{/if}
      <footer class="form-actions">
        <button class="button secondary" type="button" onclick={onClose} disabled={saving}>Cancelar</button>
        <button class="button primary" type="button" onclick={save} disabled={saving}>
          {#if saving}<LoaderCircle size={14} class="spin" />{:else}<Save size={14} />{/if} Salvar preferências
        </button>
      </footer>
    {/if}
  </div>
</ModalFrame>

<style>
  .prefs-content { display: grid; gap: 13px; padding: 18px 22px 22px; }
  .lead { color: var(--color-text-muted); font-size: 11px; line-height: 1.55; }
  .lead code { padding: 1px 4px; border-radius: 4px; background: var(--color-surface-2); font: 10px var(--font-mono); }
  .field { display: grid; gap: 5px; color: var(--color-text-muted); font-size: 11px; }
  .field input { min-height: 36px; padding: 7px 9px; border: 1px solid var(--color-border); border-radius: 6px; background: var(--color-bg-elevated); color: var(--color-text); font: 12px var(--font-mono); }
  .form-error { color: var(--color-danger); font-size: 11px; }
  .form-actions { display: flex; justify-content: flex-end; gap: 8px; }
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 6px; min-height: 34px; padding: 0 11px; border: 1px solid var(--color-border); border-radius: 7px; font-size: 11px; font-weight: 600; }
  .button.primary { border-color: var(--color-accent); background: var(--color-accent); color: white; }
  .button.secondary { background: var(--color-surface-2); color: var(--color-text); }
  .button:disabled { opacity: .45; cursor: not-allowed; }
  .muted { display: flex; align-items: center; gap: 7px; color: var(--color-text-muted); font-size: 12px; }
  .prefs-content { gap: 16px; padding: 20px 24px 24px; }
  .lead { padding: 13px 14px; border: 1px solid rgba(96,165,250,.16); border-radius: 10px; background: rgba(96,165,250,.06); font-size: 12px; line-height: 1.65; }
  .field { gap: 7px; font-size: 12px; }
  .field input { min-height: 40px; border-color: var(--color-border-strong); border-radius: 8px; background: rgba(15,17,23,.72); font-size: 11px; }
  .field input:focus { border-color: var(--color-accent-hover); box-shadow: 0 0 0 3px rgba(139,92,246,.11); outline: none; }
  .form-error { padding: 10px 12px; border: 1px solid rgba(248,113,113,.25); border-radius: 9px; background: var(--color-danger-soft); font-size: 12px; }
  .form-actions { gap: 9px; }
  .button { min-height: 38px; border-radius: 9px; font-size: 12px; }
  .muted { min-height: 120px; justify-content: center; }
</style>
