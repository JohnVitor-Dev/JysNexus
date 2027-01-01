<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { ArrowRight, Download, LoaderCircle, RefreshCw, ShieldCheck, TriangleAlert } from 'lucide-svelte';
  import type { AppBindings } from '../lib/bindings';
  import type { UpdateInfo, UpdateProgress } from '../lib/api';
  import { errorMessage } from '../lib/api';
  import { renderSafeMarkdown } from '../lib/markdown';
  import ModalFrame from './ModalFrame.svelte';

  let {
    update,
    bindings,
    onClose,
  }: {
    update: UpdateInfo;
    bindings: AppBindings;
    onClose: () => void;
  } = $props();

  let installing = $state(false);
  let progress = $state<UpdateProgress | null>(null);
  let installError = $state('');
  let notesHtml = $state('');
  let unlistenProgress: (() => void) | undefined;

  function formatBytes(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    const kb = bytes / 1024;
    if (kb < 1024) return `${kb.toFixed(0)} KB`;
    return `${(kb / 1024).toFixed(1).replace('.', ',')} MB`;
  }

  function formatDate(raw?: string | null): string | null {
    if (!raw) return null;
    const parsed = new Date(raw);
    if (Number.isNaN(parsed.getTime())) return null;
    return parsed.toLocaleDateString('pt-BR', { day: '2-digit', month: 'short', year: 'numeric' });
  }

  let formattedDate = $derived(formatDate(update.date));

  let percent = $derived.by(() => {
    if (!progress) return null;
    if (progress.phase === 'installing' || progress.phase === 'restarting') return 100;
    if (!progress.total || progress.total <= 0) return null;
    return Math.min(100, Math.round((progress.downloaded / progress.total) * 100));
  });

  let phaseLabel = $derived.by(() => {
    if (!progress || progress.phase === 'downloading') return 'Baixando atualização…';
    if (progress.phase === 'installing') return 'Instalando atualização…';
    return 'Reiniciando o JysNexus…';
  });

  let progressDetail = $derived.by(() => {
    if (!progress) return '';
    if (progress.phase === 'installing') return 'Validando assinatura e aplicando os arquivos.';
    if (progress.phase === 'restarting') return 'Concluído. Reabrindo o aplicativo…';
    if (progress.total && progress.total > 0) {
      return `${formatBytes(progress.downloaded)} de ${formatBytes(progress.total)} (${percent ?? 0}%)`;
    }
    if (progress.downloaded > 0) {
      return `${formatBytes(progress.downloaded)} baixados`;
    }
    return 'Conectando ao servidor de releases…';
  });

  onMount(async () => {
    if (update.body?.trim()) {
      notesHtml = await renderSafeMarkdown(update.body);
    }
  });

  onDestroy(() => {
    unlistenProgress?.();
  });

  async function startInstall(): Promise<void> {
    if (installing) return;
    installError = '';
    installing = true;
    progress = { phase: 'downloading', downloaded: 0, total: null };

    try {
      unlistenProgress?.();
      unlistenProgress = await bindings.events.onUpdateProgress((next) => {
        progress = next;
      });
      await bindings.api.installUpdate();
    } catch (error) {
      installError = errorMessage(error);
      installing = false;
      progress = null;
    } finally {
      unlistenProgress?.();
      unlistenProgress = undefined;
    }
  }
</script>

<ModalFrame title="Atualização disponível" closeDisabled={installing} {onClose}>
  <div class="update-content">
    <div class="version-banner">
      <div class="version-pills" aria-label={`Versão ${update.currentVersion} para ${update.version}`}>
        <span class="version-pill current">v{update.currentVersion}</span>
        <ArrowRight size={14} class="version-arrow" aria-hidden="true" />
        <span class="version-pill next">v{update.version}</span>
      </div>
      {#if formattedDate}
        <span class="release-date">Publicada em {formattedDate}</span>
      {/if}
    </div>

    <section class="notes-box" aria-label="Novidades desta versão">
      <h3>Novidades</h3>
      {#if notesHtml}
        <div class="markdown-notes">{@html notesHtml}</div>
      {:else}
        <p class="notes-empty">Esta versão traz melhorias e correções para o JysNexus.</p>
      {/if}
    </section>

    {#if installing}
      <div class="progress-panel" role="status" aria-live="polite">
        <div class="progress-header">
          <span class="progress-title">
            <LoaderCircle size={14} class="spin" aria-hidden="true" />
            {phaseLabel}
          </span>
          {#if percent !== null}
            <span class="progress-percent">{percent}%</span>
          {/if}
        </div>
        <div
          class={percent === null ? 'progress-track indeterminate' : 'progress-track'}
          role="progressbar"
          aria-label={phaseLabel}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={percent ?? undefined}
        >
          <div class="progress-fill" style:width={percent !== null ? `${percent}%` : '40%'}></div>
        </div>
        {#if progressDetail}
          <p class="progress-detail">{progressDetail}</p>
        {/if}
      </div>
    {:else}
      <p class="safety-note">
        <ShieldCheck size={15} aria-hidden="true" />
        <span>
          O pacote tem assinatura verificada. Ao concluir, o JysNexus será reiniciado
          automaticamente preservando seu catálogo e configurações.
        </span>
      </p>
    {/if}

    {#if installError}
      <div class="error-box" role="alert">
        <TriangleAlert size={15} aria-hidden="true" />
        <div>
          <strong>Não foi possível concluir a atualização</strong>
          <p>{installError}</p>
        </div>
      </div>
    {/if}

    <footer class="actions">
      <button class="button secondary" type="button" onclick={onClose} disabled={installing}>
        Depois
      </button>
      <button class="button primary" type="button" onclick={startInstall} disabled={installing}>
        {#if installing}
          <LoaderCircle size={14} class="spin" aria-hidden="true" />
          Atualizando…
        {:else if installError}
          <RefreshCw size={14} aria-hidden="true" />
          Tentar novamente
        {:else}
          <Download size={14} aria-hidden="true" />
          Atualizar e reiniciar
        {/if}
      </button>
    </footer>
  </div>
</ModalFrame>

<style>
  .update-content {
    display: grid;
    gap: 16px;
    padding: 20px 24px 24px;
  }

  .version-banner {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 12px 14px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface);
  }

  .version-pills {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }

  .version-pill {
    display: inline-flex;
    align-items: center;
    padding: 3px 9px;
    border-radius: var(--radius-full);
    font: 600 12px var(--font-mono);
  }

  .version-pill.current {
    border: 1px solid var(--color-border);
    background: var(--color-surface-2);
    color: var(--color-text-muted);
  }

  .version-pill.next {
    border: 1px solid rgba(139, 92, 246, 0.32);
    background: var(--color-accent-soft);
    color: var(--color-accent-hover);
  }

  :global(.version-arrow) {
    color: var(--color-text-muted);
  }

  .release-date {
    color: var(--color-text-muted);
    font-size: 12px;
  }

  .notes-box {
    display: grid;
    gap: 8px;
    max-height: 240px;
    overflow-y: auto;
    padding: 14px 16px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    background: rgba(15, 17, 23, 0.55);
  }

  .notes-box h3 {
    color: var(--color-text-muted);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  .notes-empty {
    color: var(--color-text-muted);
    font-size: 13px;
    line-height: 1.55;
  }

  .markdown-notes {
    color: var(--color-text);
    font-size: 13px;
    line-height: 1.6;
    max-width: 68ch;
  }

  .markdown-notes :global(p),
  .markdown-notes :global(ul),
  .markdown-notes :global(ol) {
    margin: 0 0 8px;
  }

  .markdown-notes :global(p:last-child),
  .markdown-notes :global(ul:last-child),
  .markdown-notes :global(ol:last-child) {
    margin-bottom: 0;
  }

  .markdown-notes :global(ul),
  .markdown-notes :global(ol) {
    padding-left: 18px;
  }

  .markdown-notes :global(code) {
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--color-surface-2);
    font: 11px var(--font-mono);
  }

  .markdown-notes :global(a) {
    color: var(--color-accent-hover);
    text-decoration: underline;
  }

  .safety-note {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 12px 14px;
    border: 1px solid rgba(96, 165, 250, 0.18);
    border-radius: var(--radius-md);
    background: rgba(96, 165, 250, 0.06);
    color: var(--color-text-muted);
    font-size: 12px;
    line-height: 1.55;
  }

  :global(.safety-note > svg) {
    flex: 0 0 auto;
    margin-top: 2px;
    color: var(--color-info);
  }

  .progress-panel {
    display: grid;
    gap: 8px;
    padding: 14px;
    border: 1px solid rgba(139, 92, 246, 0.28);
    border-radius: var(--radius-md);
    background: var(--color-accent-soft);
  }

  .progress-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    font-size: 12px;
    font-weight: 600;
    color: var(--color-text);
  }

  .progress-title {
    display: inline-flex;
    align-items: center;
    gap: 7px;
  }

  .progress-percent {
    color: var(--color-accent-hover);
    font-variant-numeric: tabular-nums;
  }

  .progress-track {
    position: relative;
    height: 6px;
    overflow: hidden;
    border-radius: var(--radius-full);
    background: rgba(255, 255, 255, 0.08);
  }

  .progress-fill {
    height: 100%;
    border-radius: var(--radius-full);
    background: linear-gradient(90deg, var(--color-accent-strong), var(--color-accent-hover));
    transition: width var(--transition-fast);
  }

  .progress-track.indeterminate .progress-fill {
    animation: indeterminate-slide 1.2s ease-in-out infinite;
  }

  @keyframes indeterminate-slide {
    0% { transform: translateX(-100%); }
    100% { transform: translateX(260%); }
  }

  .progress-detail {
    color: var(--color-text-muted);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }

  .error-box {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 12px 14px;
    border: 1px solid rgba(248, 113, 113, 0.3);
    border-radius: var(--radius-md);
    background: var(--color-danger-soft);
    color: var(--color-danger);
    font-size: 12px;
    line-height: 1.5;
  }

  :global(.error-box > svg) {
    flex: 0 0 auto;
    margin-top: 2px;
  }

  .error-box strong {
    display: block;
    margin-bottom: 2px;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 9px;
  }

  .button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-height: 38px;
    padding: 0 14px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    font-size: 12px;
    font-weight: 600;
  }

  .button.primary {
    border-color: var(--color-accent-strong);
    background: var(--color-accent-strong);
    color: #ffffff;
  }

  .button.primary:hover:not(:disabled) {
    border-color: var(--color-accent);
    background: var(--color-accent);
  }

  .button.secondary {
    background: var(--color-surface-2);
    color: var(--color-text);
  }

  .button.secondary:hover:not(:disabled) {
    background: var(--color-surface-hover);
  }

  .button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
