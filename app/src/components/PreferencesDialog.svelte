<script lang="ts">
  import { onMount } from 'svelte';
  import {
    ArrowDownToLine,
    CheckCircle2,
    Download,
    FolderPlus,
    LoaderCircle,
    RefreshCw,
    Save,
    Trash2,
    TriangleAlert,
    Upload,
  } from 'lucide-svelte';
  import type { BackupImportMode, BackupSummary, UpdateInfo } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import { errorMessage } from '../lib/api';
  import ModalFrame from './ModalFrame.svelte';

  let {
    bindings,
    availableUpdate = null,
    onUpdateFound,
    onOpenUpdate,
    onCatalogChanged,
    onClose,
    onToast,
  }: {
    bindings: AppBindings;
    availableUpdate?: UpdateInfo | null;
    onUpdateFound?: (update: UpdateInfo | null) => void;
    onOpenUpdate?: () => void;
    onCatalogChanged?: () => void | Promise<void>;
    onClose: () => void;
    onToast: (message: string, kind?: 'success' | 'error' | 'info') => void;
  } = $props();

  let editorArgv = $state('');
  let terminalArgv = $state('');
  let appVersion = $state('');
  let watchedFolders = $state<string[]>([]);
  let loading = $state(true);
  let saving = $state(false);
  let formError = $state('');

  let watchedBusy = $state(false);
  let watchedError = $state('');

  let backupBusy = $state(false);
  let backupError = $state('');
  let backupNotice = $state('');
  let pendingBackupPath = $state<string | null>(null);
  let pendingBackupSummary = $state<BackupSummary | null>(null);
  let backupMode = $state<BackupImportMode>('merge');

  let checkingUpdate = $state(false);
  let updateStatus = $state<'idle' | 'up-to-date' | 'available' | 'error'>('idle');
  let updateError = $state('');
  let localUpdate = $state<UpdateInfo | null>(null);

  let effectiveUpdate = $derived(localUpdate ?? availableUpdate);
  let anyBusy = $derived(saving || watchedBusy || backupBusy);

  const editorPresets: Array<{ label: string; argv: string[] }> = [
    { label: 'VS Code', argv: ['code', '{path}'] },
    { label: 'Cursor', argv: ['cursor', '{path}'] },
    { label: 'Zed', argv: ['zed', '{path}'] },
  ];

  const terminalPresets: Array<{ label: string; argv: string[] }> = [
    { label: 'Windows Terminal', argv: ['wt', '-d', '{path}'] },
    { label: 'PowerShell', argv: ['pwsh', '-NoExit', '-WorkingDirectory', '{path}'] },
    { label: 'GNOME Terminal', argv: ['gnome-terminal', '--working-directory={path}'] },
    { label: 'Konsole', argv: ['konsole', '--workdir', '{path}'] },
  ];

  function applyPreset(kind: 'editor' | 'terminal', argv: string[]): void {
    formError = '';
    const serialized = JSON.stringify(argv);
    if (kind === 'editor') editorArgv = serialized;
    else terminalArgv = serialized;
  }

  async function pickExecutablePreset(kind: 'editor' | 'terminal'): Promise<void> {
    formError = '';
    try {
      const picked = await bindings.api.pickExecutableFile();
      if (!picked) return;
      applyPreset(kind, [picked, '{path}']);
    } catch (error) {
      formError = errorMessage(error);
    }
  }

  onMount(async () => {
    try {
      const [preferences, version, folders] = await Promise.all([
        bindings.api.getPreferences(),
        bindings.api.getAppVersion().catch(() => ''),
        bindings.api.listWatchedFolders().catch((): string[] => []),
      ]);
      editorArgv = preferences['shortcut.editor.argv'] ?? '';
      terminalArgv = preferences['shortcut.terminal.argv'] ?? '';
      appVersion = version;
      watchedFolders = folders;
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

  async function addWatchedFolder(): Promise<void> {
    if (watchedBusy) return;
    watchedError = '';
    try {
      const picked = await bindings.api.pickFolder();
      if (!picked) return;
      watchedBusy = true;
      watchedFolders = await bindings.api.addWatchedFolder(picked);
      await onCatalogChanged?.();
      onToast('Pasta vigiada adicionada.', 'success');
    } catch (error) {
      watchedError = errorMessage(error);
    } finally {
      watchedBusy = false;
    }
  }

  async function removeWatchedFolder(path: string): Promise<void> {
    if (watchedBusy) return;
    watchedBusy = true;
    watchedError = '';
    try {
      watchedFolders = await bindings.api.removeWatchedFolder(path);
      await onCatalogChanged?.();
      onToast('Pasta vigiada removida.', 'success');
    } catch (error) {
      watchedError = errorMessage(error);
    } finally {
      watchedBusy = false;
    }
  }

  async function handleExportBackup(): Promise<void> {
    if (backupBusy) return;
    backupError = '';
    backupNotice = '';
    try {
      const destPath = await bindings.api.pickSaveFile('jysnexus-backup.json');
      if (!destPath) return;
      backupBusy = true;
      const summary = await bindings.api.exportBackup(destPath);
      backupNotice = `Backup exportado: ${summary.catalogEntries} ferramenta(s), ${summary.watchedFolders} pasta(s) vigiada(s), ${summary.collections} coleção(ões).`;
      onToast('Backup exportado com sucesso.', 'success');
    } catch (error) {
      backupError = errorMessage(error);
    } finally {
      backupBusy = false;
    }
  }

  async function handlePickImportBackup(): Promise<void> {
    if (backupBusy) return;
    backupError = '';
    backupNotice = '';
    try {
      const srcPath = await bindings.api.pickOpenFile();
      if (!srcPath) return;
      backupBusy = true;
      const summary = await bindings.api.inspectBackup(srcPath);
      pendingBackupPath = srcPath;
      pendingBackupSummary = summary;
      backupMode = 'merge';
    } catch (error) {
      pendingBackupPath = null;
      pendingBackupSummary = null;
      backupError = errorMessage(error);
    } finally {
      backupBusy = false;
    }
  }

  function cancelBackupImport(): void {
    if (backupBusy) return;
    pendingBackupPath = null;
    pendingBackupSummary = null;
    backupError = '';
  }

  async function confirmBackupImport(): Promise<void> {
    if (!pendingBackupPath || backupBusy) return;
    backupBusy = true;
    backupError = '';
    try {
      const result = await bindings.api.importBackup(pendingBackupPath, backupMode);
      const [preferences, folders] = await Promise.all([
        bindings.api.getPreferences(),
        bindings.api.listWatchedFolders().catch((): string[] => []),
      ]);
      editorArgv = preferences['shortcut.editor.argv'] ?? '';
      terminalArgv = preferences['shortcut.terminal.argv'] ?? '';
      watchedFolders = folders;
      pendingBackupPath = null;
      pendingBackupSummary = null;
      await onCatalogChanged?.();
      const warningText = result.warnings.length ? ` Avisos: ${result.warnings.join(' ')}` : '';
      backupNotice = `Backup importado: ${result.addedTools} ferramenta(s) adicionada(s), ${result.skippedTools} ignorada(s), ${result.addedWatchedFolders} pasta(s) vigiada(s).${warningText}`;
      onToast('Backup importado com sucesso.', 'success');
    } catch (error) {
      backupError = errorMessage(error);
    } finally {
      backupBusy = false;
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

<ModalFrame title="Preferências" closeDisabled={anyBusy} {onClose}>
  <div class="prefs-content">
    {#if loading}
      <p class="muted"><LoaderCircle size={14} class="spin" /> Carregando preferências.</p>
    {:else}
      <section class="prefs-card" aria-label="Atualizações do aplicativo">
        <div class="card-row">
          <div class="card-meta">
            <strong>Atualizações</strong>
            <span>{appVersion ? `JysNexus v${appVersion}` : 'JysNexus'}</span>
          </div>
          <div class="card-actions">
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
          <p class="feedback ok" role="status">
            <CheckCircle2 size={14} aria-hidden="true" />
            Você já está na versão mais recente.
          </p>
        {:else if updateStatus === 'available' && effectiveUpdate}
          <p class="feedback info" role="status">
            <ArrowDownToLine size={14} aria-hidden="true" />
            Nova versão v{effectiveUpdate.version} disponível.
          </p>
        {:else if updateStatus === 'error' && updateError}
          <p class="feedback err" role="alert">
            <TriangleAlert size={14} aria-hidden="true" />
            {updateError}
          </p>
        {/if}
      </section>

      <section class="prefs-card" aria-labelledby="watched-folders-heading">
        <div class="card-row">
          <div class="card-meta">
            <strong id="watched-folders-heading">Pastas vigiadas</strong>
            <span>Subpastas com <code>jys.json</code> são descobertas automaticamente (até 16 pastas).</span>
          </div>
          <button
            class="button secondary"
            type="button"
            disabled={watchedBusy || watchedFolders.length >= 16}
            onclick={() => void addWatchedFolder()}
          >
            <FolderPlus size={14} aria-hidden="true" /> Adicionar pasta…
          </button>
        </div>

        {#if watchedFolders.length > 0}
          <ul class="watched-list">
            {#each watchedFolders as folder (folder)}
              <li>
                <code>{folder}</code>
                <button
                  class="icon-btn"
                  type="button"
                  aria-label={`Remover pasta vigiada ${folder}`}
                  disabled={watchedBusy}
                  onclick={() => void removeWatchedFolder(folder)}
                >
                  <Trash2 size={14} aria-hidden="true" />
                </button>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="empty-note">Nenhuma pasta vigiada configurada.</p>
        {/if}

        {#if watchedError}
          <p class="feedback err" role="alert">
            <TriangleAlert size={14} aria-hidden="true" /> {watchedError}
          </p>
        {/if}
      </section>

      <section class="prefs-card" aria-labelledby="backup-heading">
        <div class="card-row">
          <div class="card-meta">
            <strong id="backup-heading">Backup e portabilidade</strong>
            <span>Exporte ou importe catálogo, pastas vigiadas, coleções e atalhos em um único JSON.</span>
          </div>
          <div class="card-actions">
            <button
              class="button secondary"
              type="button"
              disabled={backupBusy}
              onclick={() => void handleExportBackup()}
            >
              <Download size={14} aria-hidden="true" /> Exportar backup…
            </button>
            <button
              class="button secondary"
              type="button"
              disabled={backupBusy}
              onclick={() => void handlePickImportBackup()}
            >
              <Upload size={14} aria-hidden="true" /> Importar backup…
            </button>
          </div>
        </div>

        {#if pendingBackupSummary}
          <div class="backup-preview">
            <p class="preview-title">Resumo do backup selecionado</p>
            <ul class="preview-stats">
              <li><strong>{pendingBackupSummary.catalogEntries}</strong> ferramenta(s) no catálogo</li>
              <li><strong>{pendingBackupSummary.watchedFolders}</strong> pasta(s) vigiada(s)</li>
              <li><strong>{pendingBackupSummary.collections}</strong> coleção(ões)</li>
              <li><strong>{pendingBackupSummary.organizedTools}</strong> item(ns) com curadoria</li>
              {#if pendingBackupSummary.missingPathsOnHost > 0}
                <li class="warn">{pendingBackupSummary.missingPathsOnHost} caminho(s) ausente(s) nesta máquina</li>
              {/if}
              {#if pendingBackupSummary.conflictingToolIds.length > 0}
                <li class="warn">
                  {pendingBackupSummary.conflictingToolIds.length} ID(s) já existente(s): {pendingBackupSummary.conflictingToolIds.join(', ')}
                </li>
              {/if}
            </ul>

            <fieldset class="mode-group">
              <legend>Modo de importação</legend>
              <label>
                <input type="radio" name="backup-mode" value="merge" bind:group={backupMode} />
                <span>Mesclar (preserva itens e configurações existentes)</span>
              </label>
              <label>
                <input type="radio" name="backup-mode" value="replace" bind:group={backupMode} />
                <span>Substituir (sobrescreve catálogo externo, organização e atalhos atuais)</span>
              </label>
            </fieldset>

            <div class="preview-actions">
              <button class="button secondary" type="button" onclick={cancelBackupImport} disabled={backupBusy}>
                Cancelar
              </button>
              <button class="button primary" type="button" onclick={() => void confirmBackupImport()} disabled={backupBusy}>
                {#if backupBusy}
                  <LoaderCircle size={14} class="spin" aria-hidden="true" /> Importando…
                {:else}
                  Aplicar backup
                {/if}
              </button>
            </div>
          </div>
        {/if}

        {#if backupNotice}
          <p class="feedback ok" role="status">
            <CheckCircle2 size={14} aria-hidden="true" /> {backupNotice}
          </p>
        {/if}
        {#if backupError}
          <p class="feedback err" role="alert">
            <TriangleAlert size={14} aria-hidden="true" /> {backupError}
          </p>
        {/if}
      </section>

      <p class="lead">
        Atalhos externos executam o comando diretamente, sem shell e sem detecção automática.
        Use uma lista JSON de argumentos; <code>{'{path}'}</code> é substituído pela pasta da ferramenta
        (se ausente, a pasta é adicionada ao final). Deixe vazio para desativar. No Windows use
        executáveis nativos (<code>.exe</code>/<code>.com</code>).
      </p>
      <div class="field">
        <label for="pref-editor-argv">Argumentos do editor (JSON)</label>
        <div class="preset-row" role="group" aria-label="Presets de editor">
          {#each editorPresets as preset (preset.label)}
            <button
              type="button"
              class="preset-chip"
              disabled={anyBusy}
              onclick={() => applyPreset('editor', preset.argv)}
            >{preset.label}</button>
          {/each}
          <button
            type="button"
            class="preset-chip"
            disabled={anyBusy}
            onclick={() => void pickExecutablePreset('editor')}
          >Escolher executável…</button>
        </div>
        <input
          id="pref-editor-argv"
          type="text"
          bind:value={editorArgv}
          placeholder={JSON.stringify(['code', '{path}'])}
          aria-label="Argumentos do editor (JSON)"
        />
      </div>
      <div class="field">
        <label for="pref-terminal-argv">Argumentos do terminal (JSON)</label>
        <div class="preset-row" role="group" aria-label="Presets de terminal">
          {#each terminalPresets as preset (preset.label)}
            <button
              type="button"
              class="preset-chip"
              disabled={anyBusy}
              onclick={() => applyPreset('terminal', preset.argv)}
            >{preset.label}</button>
          {/each}
          <button
            type="button"
            class="preset-chip"
            disabled={anyBusy}
            onclick={() => void pickExecutablePreset('terminal')}
          >Escolher executável…</button>
        </div>
        <input
          id="pref-terminal-argv"
          type="text"
          bind:value={terminalArgv}
          placeholder={JSON.stringify(['wt', '-d', '{path}'])}
          aria-label="Argumentos do terminal (JSON)"
        />
      </div>
      {#if formError}<p class="form-error" role="alert">{formError}</p>{/if}
      <footer class="form-actions">
        <button class="button secondary" type="button" onclick={onClose} disabled={anyBusy}>Cancelar</button>
        <button class="button primary" type="button" onclick={save} disabled={anyBusy}>
          {#if saving}<LoaderCircle size={14} class="spin" />{:else}<Save size={14} />{/if} Salvar preferências
        </button>
      </footer>
    {/if}
  </div>
</ModalFrame>

<style>
  .prefs-content { display: grid; gap: 16px; padding: 20px 24px 24px; }
  .prefs-card { display: grid; gap: 10px; padding: 14px; border: 1px solid var(--color-border); border-radius: var(--radius-md); background: var(--color-surface); }
  .card-row { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; }
  .card-meta { display: grid; gap: 2px; min-width: 0; flex: 1; }
  .card-meta strong { color: var(--color-text); font-size: 13px; }
  .card-meta span { color: var(--color-text-muted); font-size: 12px; line-height: 1.45; }
  .card-meta code { padding: 1px 4px; border-radius: 4px; background: var(--color-surface-2); font: 11px var(--font-mono); }
  .card-actions { display: flex; flex-wrap: wrap; gap: 8px; }
  .watched-list { display: grid; gap: 6px; margin: 0; padding: 0; list-style: none; }
  .watched-list li { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 7px 10px; border: 1px solid var(--color-border); border-radius: 7px; background: var(--color-bg-elevated); }
  .watched-list code { color: var(--color-text); font: 11px var(--font-mono); overflow-wrap: anywhere; }
  .icon-btn { display: grid; place-items: center; width: 28px; height: 28px; flex: 0 0 auto; border: 1px solid transparent; border-radius: 6px; background: transparent; color: var(--color-text-muted); }
  .icon-btn:hover:not(:disabled) { border-color: rgba(248,113,113,.35); background: var(--color-danger-soft); color: var(--color-danger); }
  .empty-note { color: var(--color-text-muted); font-size: 12px; }
  .backup-preview { display: grid; gap: 10px; padding: 12px; border: 1px solid rgba(139,92,246,.32); border-radius: 8px; background: var(--color-bg-elevated); }
  .preview-title { color: var(--color-text); font-size: 12px; font-weight: 600; }
  .preview-stats { display: grid; gap: 4px; margin: 0; padding-left: 16px; color: var(--color-text-muted); font-size: 12px; }
  .preview-stats strong { color: var(--color-text); }
  .preview-stats li.warn { color: var(--color-warning); }
  .mode-group { display: grid; gap: 6px; margin: 0; padding: 8px 10px; border: 1px solid var(--color-border); border-radius: 7px; }
  .mode-group legend { padding: 0 4px; color: var(--color-text); font-size: 11px; font-weight: 600; }
  .mode-group label { display: flex; align-items: center; gap: 7px; color: var(--color-text-muted); font-size: 12px; cursor: pointer; }
  .preview-actions { display: flex; justify-content: flex-end; gap: 8px; }
  .feedback { display: inline-flex; align-items: center; gap: 7px; font-size: 12px; line-height: 1.45; }
  .feedback.ok { color: var(--color-success); }
  .feedback.info { color: var(--color-accent-hover); }
  .feedback.err { color: var(--color-danger); }
  .lead { padding: 13px 14px; border: 1px solid rgba(96,165,250,.16); border-radius: 10px; background: rgba(96,165,250,.06); color: var(--color-text-muted); font-size: 12px; line-height: 1.65; }
  .lead code { padding: 1px 4px; border-radius: 4px; background: var(--color-surface-2); font: 10px var(--font-mono); }
  .field { display: grid; gap: 7px; color: var(--color-text-muted); font-size: 12px; }
  .preset-row { display: flex; flex-wrap: wrap; gap: 6px; }
  .preset-chip { min-height: 26px; padding: 0 9px; border: 1px solid var(--color-border); border-radius: var(--radius-full); background: var(--color-surface); color: var(--color-text-muted); font-size: 11px; font-weight: 500; }
  .preset-chip:hover:not(:disabled) { border-color: rgba(167,139,250,.45); background: var(--color-accent-soft); color: var(--color-text); }
  .preset-chip:disabled { opacity: .45; cursor: not-allowed; }
  .field input { min-height: 40px; padding: 7px 9px; border: 1px solid var(--color-border-strong); border-radius: 8px; background: rgba(15,17,23,.72); color: var(--color-text); font: 11px var(--font-mono); }
  .field input:focus { border-color: var(--color-accent-hover); box-shadow: 0 0 0 3px rgba(139,92,246,.11); outline: none; }
  .form-error { padding: 10px 12px; border: 1px solid rgba(248,113,113,.25); border-radius: 9px; background: var(--color-danger-soft); color: var(--color-danger); font-size: 12px; }
  .form-actions { display: flex; justify-content: flex-end; gap: 9px; }
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 6px; min-height: 36px; padding: 0 11px; border: 1px solid var(--color-border); border-radius: 9px; font-size: 12px; font-weight: 600; }
  .button.primary { border-color: var(--color-accent-strong); background: var(--color-accent-strong); color: white; }
  .button.primary:hover:not(:disabled) { border-color: var(--color-accent); background: var(--color-accent); }
  .button.secondary { background: var(--color-surface-2); color: var(--color-text); }
  .button.secondary:hover:not(:disabled) { background: var(--color-surface-hover); }
  .button:disabled { opacity: .45; cursor: not-allowed; }
  .muted { display: flex; align-items: center; justify-content: center; min-height: 120px; gap: 7px; color: var(--color-text-muted); font-size: 12px; }
</style>
