<script lang="ts">
  import { RefreshCw, TriangleAlert, XCircle } from 'lucide-svelte';
  import type { ToolIssue } from '../lib/api';
  import { issueLocation } from '../lib/presentation';

  let {
    issues,
    busy,
    onRescan,
  }: {
    issues: ToolIssue[];
    busy: boolean;
    onRescan: () => void;
  } = $props();

  let errors = $derived(issues.filter((issue) => issue.severity === 'error').length);
  let warnings = $derived(issues.length - errors);
</script>

<section class="problems" aria-labelledby="problems-heading">
  <div class="section-heading">
    <div>
      <p class="eyebrow">Saúde do catálogo</p>
      <h2 id="problems-heading">Problemas</h2>
      <p class="section-description">Erros e avisos encontrados ao validar as ferramentas.</p>
    </div>
    <button class="button secondary" type="button" onclick={onRescan} disabled={busy}>
      <RefreshCw size={15} class={busy ? 'spin' : ''} aria-hidden="true" />
      {busy ? 'Reescaneando…' : 'Reescanear'}
    </button>
  </div>
  <div class="summary" aria-label="Resumo dos problemas">
    <span class="summary-error"><XCircle size={15} aria-hidden="true" />{errors} erros</span>
    <span class="summary-warning"><TriangleAlert size={15} aria-hidden="true" />{warnings} avisos</span>
  </div>
  {#if issues.length}
    <div class="issue-list">
      {#each issues as issue, index (`${issue.code}-${issue.toolId}-${index}`)}
        <article class="issue" data-severity={issue.severity}>
          <span class="issue-icon" aria-hidden="true">
            {#if issue.severity === 'error'}<XCircle size={17} />{:else}<TriangleAlert size={17} />{/if}
          </span>
          <div class="issue-copy">
            <div class="issue-heading">
              <strong>{issue.code}</strong>
              {#if issue.toolId}<span class="tool-id">{issue.toolId}</span>{/if}
            </div>
            <p>{issue.message}</p>
            <code>{issueLocation(issue)}</code>
          </div>
        </article>
      {/each}
    </div>
  {:else}
    <div class="empty-state">
      <span class="success-mark">✓</span>
      <h3>Nenhum problema encontrado</h3>
      <p>Todas as ferramentas foram verificadas.</p>
    </div>
  {/if}
</section>

<style>
  .problems { width: min(100%, 1000px); margin: 0 auto; padding: 32px 36px 48px; }
  .section-heading { display: flex; align-items: center; justify-content: space-between; gap: 20px; margin-bottom: 22px; }
  .eyebrow { color: var(--color-accent-hover); font-size: 11px; font-weight: 700; letter-spacing: .11em; text-transform: uppercase; }
  h2 { margin-top: 5px; font-size: 25px; letter-spacing: -.03em; }
  .section-description { margin-top: 5px; color: var(--color-text-muted); }
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 8px; min-height: 38px; padding: 0 13px; border: 1px solid var(--color-border); border-radius: var(--radius-md); color: var(--color-text); background: var(--color-surface); font-weight: 500; }
  .button:hover:not(:disabled) { border-color: var(--color-border-strong); background: var(--color-surface-2); }
  .button:disabled { cursor: wait; opacity: .65; }
  :global(.spin) { animation: spin .8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  .summary { display: flex; gap: 9px; margin-bottom: 13px; }
  .summary span { display: inline-flex; align-items: center; gap: 7px; padding: 6px 10px; border-radius: var(--radius-full); font-size: 12px; }
  .summary-error { color: var(--color-danger); background: var(--color-danger-soft); }
  .summary-warning { color: var(--color-warning); background: var(--color-warning-soft); }
  .issue-list { display: grid; gap: 9px; }
  .issue { display: flex; gap: 13px; padding: 15px 16px; border: 1px solid var(--color-border); border-radius: var(--radius-md); background: var(--color-surface); }
  .issue[data-severity='error'] .issue-icon { color: var(--color-danger); }
  .issue[data-severity='warning'] .issue-icon { color: var(--color-warning); }
  .issue-icon { padding-top: 1px; }
  .issue-copy { min-width: 0; }
  .issue-heading { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .issue-heading strong { font-family: var(--font-mono); font-size: 12px; }
  .tool-id { padding: 2px 7px; border-radius: 4px; background: var(--color-surface-2); color: var(--color-text-muted); font-size: 10px; }
  .issue p { margin-top: 4px; color: var(--color-text-muted); }
  .issue code { display: block; margin-top: 7px; color: var(--color-text-faint); font-size: 11px; overflow-wrap: anywhere; }
  .empty-state { display: grid; justify-items: center; gap: 8px; padding: 58px 16px; border: 1px dashed var(--color-border-strong); border-radius: var(--radius-lg); color: var(--color-text-muted); text-align: center; }
  .empty-state h3 { color: var(--color-text); font-size: 16px; }
  .success-mark { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 50%; background: var(--color-success-soft); color: var(--color-success); }
  @media (max-width: 700px) { .problems { padding: 24px 18px; } .section-heading { align-items: start; flex-direction: column; } }
</style>
