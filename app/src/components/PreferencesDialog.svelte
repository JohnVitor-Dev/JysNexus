<script lang="ts">
  import { onMount } from 'svelte';
  import { ArrowDownToLine, CheckCircle2, LoaderCircle, RefreshCw, Save, TriangleAlert } from 'lucide-svelte';
  import type { UpdateInfo } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import { errorMessage } from '../lib/api';
  import ModalFrame from './ModalFrame.svelte';

  let {
    bindings,
    availableUpdate = null,
    onUpdateFound,
    onOpenUpdate,
    onClose,
    onToast,
  }: {
    bindings: AppBindings;
    availableUpdate?: UpdateInfo | null;
    onUpdateFound?: (update: UpdateInfo | null) => void;
    onOpenUpdate?: () => void;
    onClose: () => void;
    onToast: (message: string, kind?: 'success' | 'error' | 'info') => void;
  } = $props();

  let editorArgv = $state('');
  let terminalArgv = $state('');
  let appVersion = $state('');
  let loading = $state(true);
  let saving = $state(false);
  let formError = $state('');

  let checkingUpdate = $state(false);
  let updateStatus = $state<'idle' | 'up-to-date' | 'available' | 'error'>('idle');
  let updateError = $state('');
  let localUpdate = $state<UpdateInfo | null>(null);

  let effectiveUpdate = $derived(localUpdate ?? availableUpdate);

  onMount(async () => {
    try {
      const [preferences, version] = await Promise.all([
        bindings.api.getPreferences(),
        bindings.api.getAppVersion().catch(() => ''),
      ]);
      editorArgv = preferences['shortcut.editor.argv'] ?? '';
      terminalArgv = preferences['shortcut.terminal.argv'] ?? '';
      appVersion = version;
      if (availableUpdate) {
        updateStatus = 'available';
      }
    } catch (error) {
      formError = errorMessage(error);
    } finally {
      loading = false;
    }
  });

  async function checkUpdates(): Promise<void> {
    if (checkingUpdate) return;
    checkingUpdate = true;
    updateError = '';
    try {
      const found = await bindings.api.checkForUpdate();
      localUpdate = found;
      onUpdateFound?.(found);
      updateStatus = found ? 'available' : 'up-to-date';
    } catch (error) {
      updateError = errorMessage(error);
      updateStatus = 'error';
    } finally {
      checkingUpdate = false;
    }
  }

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

<ModalFrame title="Preferências" closeDisabled={saving} {onClose}>
  <div class="prefs-content">
    {#if loading}
      <p class="muted"><LoaderCircle size={14} class="spin" /> Carregando preferências.</p>
    {:else}
      <section class="update-section" aria-label="Atualizações do aplicativo">
        <div class="update-row">
          <div class="update-meta">
            <strong>Atualizações</strong>
            <span>{appVersion ? `JysNexus v${appVersion}` : 'JysNexus'}</span>
          </div>
          <div class="update-actions">
            {#if effectiveUpdate && onOpenUpdate}
              <button class="button primary" type="button" onclick={onOpenUpdate}>
                <ArrowDownToLine size={14} aria-hidden="true" />
                Atualizar para v{effectiveUpdate.version}
              </button>
            {/if}
            <button
              class="button secondary"
              type="button"
              onclick={checkUpdates}
              disabled={checkingUpdate}
            >
              {#if checkingUpdate}
                <LoaderCircle size={14} class="spin" aria-hidden="true" />
                Verificando…
              {:else}
                <RefreshCw size={14} aria-hidden="true" />
                Verificar atualizações
              {/if}
            </button>
          </div>
        </div>
        {#if updateStatus === 'up-to-date'}
          <p class="update-feedback ok" role="status">
            <CheckCircle2 size={14} aria-hidden="true" />
            Você já está na versão mais recente.
          </p>
        {:else if updateStatus === 'available' && effectiveUpdate}
          <p class="update-feedback info" role="status">
            <ArrowDownToLine size={14} aria-hidden="true" />
            Nova versão v{effectiveUpdate.version} disponível.
          </p>
        {:else if updateStatus === 'error' && updateError}
          <p class="update-feedback err" role="alert">
            <TriangleAlert size={14} aria-hidden="true" />
            {updateError}
          </p>
        {/if}
      </section>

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
  .prefs-content { display: grid; gap: 16px; padding: 20px 24px 24px; }
  .update-section { display: grid; gap: 10px; padding: 14px; border: 1px solid var(--color-border); border-radius: var(--radius-md); background: var(--color-surface); }
  .update-row { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; }
  .update-meta { display: grid; gap: 2px; }
  .update-meta strong { color: var(--color-text); font-size: 13px; }
  .update-meta span { color: var(--color-text-muted); font: 11px var(--font-mono); }
  .update-actions { display: flex; flex-wrap: wrap; gap: 8px; }
  .update-feedback { display: inline-flex; align-items: center; gap: 7px; font-size: 12px; line-height: 1.45; }
  .update-feedback.ok { color: var(--color-success); }
  .update-feedback.info { color: var(--color-accent-hover); }
  .update-feedback.err { color: var(--color-danger); }
  .lead { padding: 13px 14px; border: 1px solid rgba(96,165,250,.16); border-radius: 10px; background: rgba(96,165,250,.06); color: var(--color-text-muted); font-size: 12px; line-height: 1.65; }
  .lead code { padding: 1px 4px; border-radius: 4px; background: var(--color-surface-2); font: 10px var(--font-mono); }
  .field { display: grid; gap: 7px; color: var(--color-text-muted); font-size: 12px; }
  .field input { min-height: 40px; padding: 7px 9px; border: 1px solid var(--color-border-strong); border-radius: 8px; background: rgba(15,17,23,.72); color: var(--color-text); font: 11px var(--font-mono); }
  .field input:focus { border-color: var(--color-accent-hover); box-shadow: 0 0 0 3px rgba(139,92,246,.11); outline: none; }
  .form-error { padding: 10px 12px; border: 1px solid rgba(248,113,113,.25); border-radius: 9px; background: var(--color-danger-soft); color: var(--color-danger); font-size: 12px; }
  .form-actions { display: flex; justify-content: flex-end; gap: 9px; }
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 6px; min-height: 38px; padding: 0 11px; border: 1px solid var(--color-border); border-radius: 9px; font-size: 12px; font-weight: 600; }
  .button.primary { border-color: var(--color-accent-strong); background: var(--color-accent-strong); color: white; }
  .button.primary:hover:not(:disabled) { border-color: var(--color-accent); background: var(--color-accent); }
  .button.secondary { background: var(--color-surface-2); color: var(--color-text); }
  .button.secondary:hover:not(:disabled) { background: var(--color-surface-hover); }
  .button:disabled { opacity: .45; cursor: not-allowed; }
  .muted { display: flex; align-items: center; justify-content: center; min-height: 120px; gap: 7px; color: var(--color-text-muted); font-size: 12px; }
</style>
