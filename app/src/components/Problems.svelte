<script lang="ts">
  import {
    ExternalLink,
    FolderOpen,
    FolderSync,
    RefreshCw,
    Trash2,
    TriangleAlert,
    XCircle,
  } from 'lucide-svelte';
  import type { Tool, ToolIssue } from '../lib/api';
  import { errorMessage } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import { issueLocation } from '../lib/presentation';
  import ModalFrame from './ModalFrame.svelte';

  let {
    issues,
    tools = [],
    bindings,
    busy,
    onRescan,
    onOpenTool,
    onCatalogChanged,
    onToast,
  }: {
    issues: ToolIssue[];
    tools?: Tool[];
    bindings?: AppBindings;
    busy: boolean;
    onRescan: () => void;
    onOpenTool?: (toolId: string) => void;
    onCatalogChanged?: () => void | Promise<void>;
    onToast?: (message: string, kind?: 'success' | 'error' | 'info') => void;
  } = $props();

  const OPEN_FOLDER_CODES = new Set([
    'read_error',
    'invalid_json',
    'schema_error',
    'legacy_schema_v1',
    'missing_manifest',
    'duplicate_id',
    'missing_docs',
  ]);

  let errors = $derived(issues.filter((issue) => issue.severity === 'error').length);
  let warnings = $derived(issues.length - errors);
  let toolIds = $derived(new Set(tools.map((tool) => tool.id)));

  let actionBusy = $state(false);
  let confirmRemoveIssue = $state<ToolIssue | null>(null);

  async function relocate(issue: ToolIssue): Promise<void> {
    if (!bindings || !issue.toolId || actionBusy) return;
    try {
      const picked = await bindings.api.pickFolder();
      if (!picked) return;
      actionBusy = true;
      await bindings.api.relocateTool(issue.toolId, picked);
      await onCatalogChanged?.();
      onToast?.(`Pasta de ${issue.toolId} atualizada.`, 'success');
    } catch (error) {
      onToast?.(`Não foi possível relocalizar: ${errorMessage(error)}`, 'error');
    } finally {
      actionBusy = false;
    }
  }

  async function confirmRemove(): Promise<void> {
    if (!bindings || !confirmRemoveIssue?.toolId || actionBusy) return;
    const toolId = confirmRemoveIssue.toolId;
    actionBusy = true;
    try {
      await bindings.api.removeTool(toolId);
      confirmRemoveIssue = null;
      await onCatalogChanged?.();
      onToast?.(`Ferramenta ${toolId} removida do catálogo.`, 'success');
    } catch (error) {
      onToast?.(`Não foi possível remover: ${errorMessage(error)}`, 'error');
    } finally {
      actionBusy = false;
    }
  }

  async function openFolder(path: string): Promise<void> {
    if (!bindings || actionBusy) return;
    actionBusy = true;
    try {
      await bindings.api.openPathFolder(path);
    } catch (error) {
      onToast?.(`Não foi possível abrir a pasta: ${errorMessage(error)}`, 'error');
    } finally {
      actionBusy = false;
    }
  }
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

            {#if bindings}
              <div class="issue-actions">
                {#if issue.code === 'missing_path' && issue.toolId}
                  <button
                    class="action-btn primary"
                    type="button"
                    disabled={actionBusy}
                    onclick={() => void relocate(issue)}
                  >
                    <FolderSync size={13} aria-hidden="true" /> Relocalizar pasta…
                  </button>
                  <button
                    class="action-btn"
                    type="button"
                    disabled={actionBusy}
                    onclick={() => (confirmRemoveIssue = issue)}
                  >
                    <Trash2 size={13} aria-hidden="true" /> Remover do catálogo
                  </button>
                {:else}
                  {#if issue.path && OPEN_FOLDER_CODES.has(issue.code)}
                    <button
                      class="action-btn"
                      type="button"
                      disabled={actionBusy}
                      onclick={() => void openFolder(issue.path!)}
                    >
                      <FolderOpen size={13} aria-hidden="true" /> Abrir pasta
                    </button>
                  {/if}
                  {#if issue.toolId && toolIds.has(issue.toolId) && onOpenTool}
                    <button
                      class="action-btn"
                      type="button"
                      disabled={actionBusy}
                      onclick={() => onOpenTool(issue.toolId!)}
                    >
                      <ExternalLink size={13} aria-hidden="true" /> Ver ferramenta
                    </button>
                  {/if}
                {/if}
              </div>
            {/if}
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

{#if confirmRemoveIssue}
  <ModalFrame
    title="Remover do catálogo"
    closeDisabled={actionBusy}
    onClose={() => !actionBusy && (confirmRemoveIssue = null)}
  >
    <div class="confirm-body">
      <p>
        Remover <strong>{confirmRemoveIssue.toolId}</strong> do catálogo do JysNexus?
      </p>
      <p class="confirm-note">
        Esta ação remove apenas o registro no catálogo. Nenhum arquivo no disco será apagado.
      </p>
      <footer class="confirm-actions">
        <button
          class="button secondary"
          type="button"
          disabled={actionBusy}
          onclick={() => (confirmRemoveIssue = null)}
        >
          Cancelar
        </button>
        <button
          class="button danger"
          type="button"
          disabled={actionBusy}
          onclick={() => void confirmRemove()}
        >
          {actionBusy ? 'Removendo…' : 'Confirmar remoção'}
        </button>
      </footer>
    </div>
  </ModalFrame>
{/if}

<style>
  .problems { width: min(100%, 1000px); margin: 0 auto; padding: 32px 36px 48px; }
  .section-heading { display: flex; align-items: center; justify-content: space-between; gap: 20px; margin-bottom: 22px; }
  .eyebrow { color: var(--color-accent-hover); font-size: 11px; font-weight: 700; letter-spacing: .11em; text-transform: uppercase; }
  h2 { margin-top: 5px; font-size: 25px; letter-spacing: -.03em; }
  .section-description { margin-top: 5px; color: var(--color-text-muted); }
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 8px; min-height: 38px; padding: 0 13px; border: 1px solid var(--color-border); border-radius: var(--radius-md); color: var(--color-text); background: var(--color-surface); font-size: 12px; font-weight: 600; }
  .button:hover:not(:disabled) { border-color: var(--color-border-strong); background: var(--color-surface-2); }
  .button:disabled { cursor: not-allowed; opacity: .65; }
  .button.danger { border-color: rgba(248, 113, 113, 0.4); background: var(--color-danger-soft); color: var(--color-danger); }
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
  .issue-copy { min-width: 0; flex: 1; }
  .issue-heading { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .issue-heading strong { font-family: var(--font-mono); font-size: 12px; }
  .tool-id { padding: 2px 7px; border-radius: 4px; background: var(--color-surface-2); color: var(--color-text-muted); font-size: 10px; }
  .issue p { margin-top: 4px; color: var(--color-text-muted); }
  .issue code { display: block; margin-top: 7px; color: var(--color-text-muted); font-size: 11px; overflow-wrap: anywhere; }
  .issue-actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 11px; }
  .action-btn { display: inline-flex; align-items: center; gap: 6px; min-height: 31px; padding: 0 10px; border: 1px solid var(--color-border); border-radius: 7px; background: var(--color-surface-2); color: var(--color-text); font-size: 12px; font-weight: 500; }
  .action-btn:hover:not(:disabled) { border-color: var(--color-border-strong); background: var(--color-surface-3); }
  .action-btn.primary { border-color: rgba(139, 92, 246, 0.45); background: var(--color-accent-soft); color: var(--color-accent-hover); }
  .action-btn:disabled { opacity: 0.45; cursor: not-allowed; }
  .confirm-body { display: grid; gap: 12px; padding: 20px 24px 24px; color: var(--color-text-muted); font-size: 13px; }
  .confirm-body strong { color: var(--color-text); }
  .confirm-note { color: var(--color-warning); font-size: 12px; }
  .confirm-actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 6px; }
  .empty-state { display: grid; justify-items: center; gap: 8px; padding: 58px 16px; border: 1px dashed var(--color-border-strong); border-radius: var(--radius-lg); color: var(--color-text-muted); text-align: center; }
  .empty-state h3 { color: var(--color-text); font-size: 16px; }
  .success-mark { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 50%; background: var(--color-success-soft); color: var(--color-success); }
  @media (max-width: 700px) { .problems { padding: 24px 18px; } .section-heading { align-items: start; flex-direction: column; } }
</style>
