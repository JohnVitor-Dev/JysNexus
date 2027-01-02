<script lang="ts">
  import { Check, Copy, History, Play, Square } from 'lucide-svelte';
  import type { LogEntry, RunRecord } from '../lib/api';
  import { formatRunSummary, runStatusLabel } from '../lib/presentation';

  let {
    run,
    runs = [],
    logs,
    runError,
    runBusy,
    hasRunAction,
    runLabel,
    onRun,
    onStop,
    onSelectRun,
    onToast,
  }: {
    run: RunRecord | null;
    runs?: RunRecord[];
    logs: LogEntry[];
    runError: string;
    runBusy: boolean;
    hasRunAction: boolean;
    runLabel: string;
    onRun: () => void;
    onStop: () => void;
    onSelectRun?: (runId: string) => void | Promise<void>;
    onToast?: (message: string, kind?: 'success' | 'error' | 'info') => void;
  } = $props();

  let scrollContainer = $state<HTMLDivElement>();
  let followLogs = $state(true);
  let copiedLogs = $state(false);
  let visibleLogs = $derived(logs.slice(-5000));

  $effect(() => {
    if (!followLogs || !scrollContainer) return;
    void visibleLogs;
    requestAnimationFrame(() => {
      if (scrollContainer) scrollContainer.scrollTop = scrollContainer.scrollHeight;
    });
  });

  function onLogScroll(): void {
    if (!scrollContainer) return;
    const atBottom =
      scrollContainer.scrollHeight - scrollContainer.scrollTop - scrollContainer.clientHeight < 40;
    followLogs = atBottom;
  }

  async function copyLogs(): Promise<void> {
    if (!visibleLogs.length) return;
    const plainText = visibleLogs
      .map((entry) => {
        const prefix = entry.stream === 'stdout' ? 'OUT' : entry.stream === 'stderr' ? 'ERR' : 'SYS';
        return `[${prefix}] ${entry.text}`;
      })
      .join('\n');
    try {
      await navigator.clipboard.writeText(plainText);
      copiedLogs = true;
      onToast?.('Logs copiados para a área de transferência.', 'success');
      setTimeout(() => (copiedLogs = false), 2000);
    } catch {
      onToast?.('Não foi possível copiar os logs.', 'error');
    }
  }
</script>

<div class="run-panel">
  <div class="run-controls">
    <div>
      <h3>Logs de execução</h3>
      <p class="muted">Saída capturada em texto puro (sem shell implícito).</p>
    </div>
    <div class="run-controls-right">
      <span class="run-status" data-status={run?.status || 'idle'}><i></i>{runStatusLabel(run?.status)}</span>
      {#if hasRunAction}
        <button class="button secondary" type="button" disabled={runBusy || run?.status === 'running'} onclick={onRun}>
          <Play size={14} aria-hidden="true" /> {runLabel}
        </button>
      {/if}
      <button class="button secondary" type="button" onclick={onStop} disabled={!run || run.status !== 'running' || runBusy}>
        <Square size={14} aria-hidden="true" /> Parar
      </button>
    </div>
  </div>

  {#if runs.length > 0 && onSelectRun}
    <div class="history-bar">
      <label class="history-select">
        <History size={14} aria-hidden="true" />
        <span>Histórico</span>
        <select
          aria-label="Histórico de execuções"
          value={run?.id ?? runs[0].id}
          onchange={(event) => void onSelectRun(event.currentTarget.value)}
        >
          {#each runs as item (item.id)}
            <option value={item.id}>{formatRunSummary(item)}</option>
          {/each}
        </select>
      </label>
    </div>
  {/if}

  {#if runError}<p class="run-error" role="alert">{runError}</p>{/if}

  <div class="console-heading">
    <strong>Saída da execução</strong>
    <div class="console-heading-actions">
      <span>{visibleLogs.length} {visibleLogs.length === 1 ? 'linha' : 'linhas'}</span>
      <button
        class="small-button"
        type="button"
        disabled={!visibleLogs.length}
        onclick={() => void copyLogs()}
      >
        {#if copiedLogs}
          <Check size={12} aria-hidden="true" /> Copiado
        {:else}
          <Copy size={12} aria-hidden="true" /> Copiar logs
        {/if}
      </button>
    </div>
  </div>
  <div bind:this={scrollContainer} class="console" role="log" aria-live="polite" aria-label="Logs da execução" onscroll={onLogScroll}>
    {#if visibleLogs.length}
      {#each visibleLogs as entry (`${entry.runId}-${entry.seq}`)}
        <p class="log-line" data-stream={entry.stream}>
          <span class="stream-label">{entry.stream === 'stdout' ? 'OUT' : entry.stream === 'stderr' ? 'ERR' : 'SYS'}</span>
          <span>{entry.text}</span>
        </p>
      {/each}
    {:else}
      <p class="console-placeholder">A saída da execução aparecerá aqui.</p>
    {/if}
  </div>
  {#if !followLogs}
    <button
      class="jump-bottom"
      type="button"
      onclick={() => {
        followLogs = true;
        if (scrollContainer) scrollContainer.scrollTop = scrollContainer.scrollHeight;
      }}
    >Ir para o fim</button>
  {/if}
</div>

<style>
  .run-panel { padding: clamp(16px, 2.5vw, 24px); border: 1px solid var(--color-border); border-radius: 14px; background: var(--color-surface); }
  .run-controls { display: flex; align-items: flex-start; justify-content: space-between; gap: 15px; }
  .run-controls-right { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  h3 { font-size: 16px; letter-spacing: -.01em; }
  .muted { margin-top: 3px; color: var(--color-text-muted); font-size: 12px; line-height: 1.55; }
  .run-status { display: inline-flex; align-items: center; gap: 6px; padding: 3px 9px; border: 1px solid var(--color-border); border-radius: var(--radius-full); color: var(--color-text-muted); font-size: 11px; white-space: nowrap; }
  .run-status i { width: 6px; height: 6px; border-radius: 50%; background: var(--color-text-muted); }
  .run-status[data-status='running'] i { background: var(--color-success); }
  .run-status[data-status='failed'] i { background: var(--color-danger); }
  .run-status[data-status='exited'] i { background: var(--color-info); }
  .run-status[data-status='stopped'] i, .run-status[data-status='interrupted'] i { background: var(--color-warning); }
  .history-bar { margin-top: 14px; padding: 9px 11px; border: 1px solid var(--color-border); border-radius: 9px; background: var(--color-bg-elevated); }
  .history-select { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; color: var(--color-text-muted); font-size: 12px; }
  .history-select select { flex: 1; min-width: min(100%, 240px); min-height: 32px; padding: 4px 8px; border: 1px solid var(--color-border); border-radius: 6px; background: var(--color-surface); color: var(--color-text); font-size: 12px; }
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 7px; min-height: 36px; padding: 0 13px; border: 1px solid var(--color-border); border-radius: 9px; font-size: 12px; font-weight: 600; transition: background var(--transition-fast), border-color var(--transition-fast), color var(--transition-fast); }
  .button:disabled { cursor: not-allowed; opacity: .45; }
  .secondary { background: var(--color-surface-2); color: var(--color-text); }
  .secondary:hover:not(:disabled) { border-color: rgba(167,139,250,.45); background: var(--color-surface-3); }
  .small-button { display: inline-flex; align-items: center; gap: 5px; min-height: 26px; padding: 0 8px; border: 1px solid var(--color-border); border-radius: 6px; background: var(--color-surface-2); color: var(--color-text); font-size: 11px; }
  .small-button:hover:not(:disabled) { border-color: rgba(167,139,250,.45); background: var(--color-surface-3); }
  .small-button:disabled { opacity: .45; cursor: not-allowed; }
  .run-error { margin-top: 11px; color: var(--color-danger); font-size: 12px; }
  .console-heading { display: flex; align-items: center; justify-content: space-between; gap: 10px; margin-top: 16px; margin-bottom: 7px; color: var(--color-text-muted); font-size: 11px; }
  .console-heading-actions { display: inline-flex; align-items: center; gap: 10px; }
  .console { height: min(36vh, 310px); min-height: 190px; overflow: auto; padding: 10px 12px; border: 1px solid var(--color-border); border-radius: 10px; background: #0b0d12; font: 11px/1.55 var(--font-mono); }
  .log-line { display: flex; gap: 9px; margin: 0; white-space: pre-wrap; overflow-wrap: anywhere; color: var(--color-stdout); }
  .log-line[data-stream='stderr'] { color: var(--color-stderr); }
  .log-line[data-stream='system'] { color: var(--color-system); }
  .stream-label { flex: 0 0 25px; opacity: .85; }
  .console-placeholder { color: var(--color-text-muted); }
  .jump-bottom { display: block; margin: 7px 0 0 auto; padding: 5px 9px; border: 1px solid var(--color-border); border-radius: 6px; background: var(--color-surface-2); color: var(--color-accent-hover); font-size: 10px; }
  @media(max-width: 700px) {
    .run-controls { align-items: flex-start; flex-direction: column; }
  }
</style>
