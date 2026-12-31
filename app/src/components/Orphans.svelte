<script lang="ts">
  import { ArchiveRestore, Trash2, X } from 'lucide-svelte';
  import type { OrganizationView, Tool } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import { errorMessage } from '../lib/api';

  let {
    orphans,
    tools,
    bindings,
    onOrgChange,
    onToast,
  }: {
    orphans: OrganizationView['orphans'];
    tools: Tool[];
    bindings: AppBindings;
    onOrgChange: (view: OrganizationView) => void;
    onToast: (message: string, kind?: 'success' | 'error' | 'info') => void;
  } = $props();

  let targets = $state<Record<string, string>>({});
  let confirmDelete = $state<string | null>(null);
  let busy = $state('');

  const statusLabels: Record<string, string> = {
    idea: 'Ideia',
    development: 'Em desenvolvimento',
    ready: 'Pronta',
    archived: 'Arquivada',
  };

  async function relink(oldId: string): Promise<void> {
    const newId = targets[oldId];
    if (!newId) return;
    busy = oldId;
    try {
      const view = await bindings.api.relinkOrphan(oldId, newId);
      onOrgChange(view);
      onToast(`Dados de ${oldId} religados a ${newId}.`, 'success');
    } catch (error) {
      onToast(`Não foi possível religar: ${errorMessage(error)}`, 'error');
    } finally {
      busy = '';
    }
  }

  async function remove(orphanId: string): Promise<void> {
    busy = orphanId;
    try {
      const view = await bindings.api.deleteOrphan(orphanId);
      onOrgChange(view);
      onToast(`Dados do órfão ${orphanId} excluídos.`, 'success');
      confirmDelete = null;
    } catch (error) {
      onToast(`Não foi possível excluir: ${errorMessage(error)}`, 'error');
    } finally {
      busy = '';
    }
  }
</script>

<section class="orphans" aria-labelledby="orphans-heading">
  <div class="section-heading">
    <div>
      <p class="eyebrow">Organização</p>
      <h2 id="orphans-heading">Órfãos</h2>
      <p class="section-description">Dados de ferramentas renomeadas ou removidas. Nada foi apagado; religue a uma ferramenta existente ou exclua explicitamente.</p>
    </div>
    <span class="count">{orphans.length} {orphans.length === 1 ? 'órfão' : 'órfãos'}</span>
  </div>

  {#if orphans.length}
    <div class="orphan-list">
      {#each orphans as orphan (orphan.toolId)}
        <article class="orphan-card">
          <header>
            <div>
              <h3>{orphan.toolId}</h3>
              <span class="status-badge" data-status={orphan.status}>{statusLabels[orphan.status] ?? orphan.status}</span>
            </div>
            {#if orphan.favorite}<span class="favorite-tag">Favorita</span>{/if}
          </header>
          {#if orphan.purpose}<p class="summary">{orphan.purpose}</p>{/if}
          {#if orphan.tags.length}
            <div class="chips">{#each orphan.tags as tag (tag)}<span>{tag}</span>{/each}</div>
          {/if}
          <p class="meta">
            {orphan.uses.length} relação(ões) de uso · {orphan.usedBy.length} ferramenta(s) usam esta
            {#if orphan.pending.length} · {orphan.pending.filter((item) => !item.done).length} pendência(s){/if}
          </p>
          <div class="orphan-actions">
            <label>
              <span class="sr-only">Religar {orphan.toolId} a</span>
              <select
                aria-label={`Religar ${orphan.toolId} a`}
                value={targets[orphan.toolId] ?? ''}
                onchange={(event) => (targets[orphan.toolId] = event.currentTarget.value)}
              >
                <option value="">Selecionar ferramenta.</option>
                {#each tools as tool (tool.id)}
                  <option value={tool.id}>{tool.name} ({tool.id})</option>
                {/each}
              </select>
            </label>
            <button
              class="button primary"
              type="button"
              disabled={!targets[orphan.toolId] || busy === orphan.toolId}
              onclick={() => void relink(orphan.toolId)}
            ><ArchiveRestore size={14} /> Religar</button>
            {#if confirmDelete === orphan.toolId}
              <button class="button danger" type="button" disabled={busy === orphan.toolId} onclick={() => void remove(orphan.toolId)}>
                <Trash2 size={14} /> Confirmar exclusão
              </button>
              <button class="icon-button" type="button" aria-label="Cancelar exclusão" onclick={() => (confirmDelete = null)}><X size={14} /></button>
            {:else}
              <button class="button secondary" type="button" onclick={() => (confirmDelete = orphan.toolId)}>
                <Trash2 size={14} /> Excluir dados
              </button>
            {/if}
          </div>
        </article>
      {/each}
    </div>
  {:else}
    <div class="empty-state">
      <h3>Nenhum órfão</h3>
      <p>Todos os dados de organização correspondem a ferramentas válidas do catálogo.</p>
    </div>
  {/if}
</section>

<style>
  .orphans { width: min(100%, 1120px); margin: 0 auto; padding: 32px 36px 48px; }
  .section-heading { display: flex; align-items: end; justify-content: space-between; gap: 24px; margin-bottom: 24px; }
  .eyebrow { color: var(--color-accent-hover); font-size: 11px; font-weight: 700; letter-spacing: .11em; text-transform: uppercase; }
  h2 { margin-top: 5px; font-size: 25px; letter-spacing: -.03em; }
  .section-description { margin-top: 5px; max-width: 680px; color: var(--color-text-muted); font-size: 12px; }
  .count { padding: 6px 10px; border: 1px solid var(--color-border); border-radius: var(--radius-full); color: var(--color-text-muted); font-size: 12px; white-space: nowrap; }
  .orphan-list { display: grid; gap: 12px; }
  .orphan-card { display: grid; gap: 10px; padding: 16px 18px; border: 1px solid var(--color-border); border-radius: var(--radius-lg); background: var(--color-surface); }
  .orphan-card header { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .orphan-card h3 { font: 600 15px var(--font-mono); }
  .status-badge { display: inline-block; margin-top: 4px; padding: 2px 7px; border-radius: 5px; background: var(--color-surface-2); color: var(--color-text-muted); font-size: 10px; }
  .status-badge[data-status='archived'] { color: var(--color-warning); }
  .favorite-tag { padding: 2px 7px; border-radius: var(--radius-full); background: var(--color-accent-soft); color: var(--color-accent-hover); font-size: 10px; }
  .summary { color: var(--color-text-muted); font-size: 12px; white-space: pre-wrap; }
  .chips { display: flex; flex-wrap: wrap; gap: 6px; }
  .chips span { padding: 2px 8px; border-radius: var(--radius-full); background: var(--color-accent-soft); color: var(--color-accent-hover); font-size: 10px; }
  .meta { color: var(--color-text-faint); font-size: 10px; }
  .orphan-actions { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding-top: 10px; border-top: 1px solid var(--color-border); }
  .orphan-actions select { min-height: 33px; padding: 5px 8px; border: 1px solid var(--color-border); border-radius: 6px; background: var(--color-bg-elevated); color: var(--color-text); font-size: 11px; }
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 6px; min-height: 33px; padding: 0 11px; border: 1px solid var(--color-border); border-radius: 7px; font-size: 11px; font-weight: 600; }
  .button:disabled { opacity: .45; cursor: not-allowed; }
  .button.primary { border-color: var(--color-accent); background: var(--color-accent); color: white; }
  .button.secondary { background: var(--color-surface-2); color: var(--color-text); }
  .button.danger { border-color: rgba(248,113,113,.4); background: var(--color-danger-soft); color: var(--color-danger); }
  .icon-button { display: grid; place-items: center; width: 28px; height: 28px; border: 1px solid transparent; border-radius: 6px; background: transparent; color: var(--color-text-muted); }
  .empty-state { display: grid; justify-items: center; gap: 8px; padding: 60px 16px; border: 1px dashed var(--color-border-strong); border-radius: var(--radius-lg); color: var(--color-text-muted); text-align: center; }
  .empty-state h3 { color: var(--color-text); font-size: 16px; }
  .empty-state p { font-size: 12px; }
  @media (max-width: 700px) { .orphans { padding: 24px 18px; } .section-heading { align-items: start; flex-direction: column; } }
</style>
