<script lang="ts">
  import { LoaderCircle, Pencil, Plus, Save, Trash2, X } from 'lucide-svelte';
  import type { OrganizationView } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import { errorMessage } from '../lib/api';
  import ModalFrame from './ModalFrame.svelte';

  let {
    organization,
    bindings,
    onClose,
    onOrgChange,
    onToast,
  }: {
    organization: OrganizationView;
    bindings: AppBindings;
    onClose: () => void;
    onOrgChange: (view: OrganizationView) => void;
    onToast: (message: string, kind?: 'success' | 'error' | 'info') => void;
  } = $props();

  let editingId = $state<string | null>(null);
  let id = $state('');
  let name = $state('');
  let description = $state('');
  let color = $state('#8b5cf6');
  let busy = $state(false);
  let formError = $state('');
  let confirmDelete = $state<string | null>(null);

  function resetForm(): void {
    editingId = null;
    id = '';
    name = '';
    description = '';
    color = '#8b5cf6';
    formError = '';
  }

  function startEdit(collection: OrganizationView['collections'][number]): void {
    editingId = collection.id;
    id = collection.id;
    name = collection.name;
    description = collection.description;
    color = collection.color || '#8b5cf6';
    formError = '';
  }

  async function submit(): Promise<void> {
    busy = true;
    formError = '';
    try {
      const view = editingId
        ? await bindings.api.updateCollection(editingId, {
            id: editingId,
            name: name.trim(),
            description: description.trim(),
            color: color.trim() || null,
          })
        : await bindings.api.createCollection({
            id: id.trim(),
            name: name.trim(),
            description: description.trim(),
            color: color.trim() || null,
          });
      onOrgChange(view);
      onToast(editingId ? 'Coleção atualizada.' : 'Coleção criada.', 'success');
      resetForm();
    } catch (error) {
      formError = errorMessage(error);
    } finally {
      busy = false;
    }
  }

  async function remove(collectionId: string): Promise<void> {
    busy = true;
    try {
      const view = await bindings.api.deleteCollection(collectionId);
      onOrgChange(view);
      onToast('Coleção excluída.', 'success');
      confirmDelete = null;
      if (editingId === collectionId) resetForm();
    } catch (error) {
      onToast(`Não foi possível excluir a coleção: ${errorMessage(error)}`, 'error');
    } finally {
      busy = false;
    }
  }
</script>

<ModalFrame title="Coleções" {onClose}>
  <div class="collections-content">
    {#if organization.collections.length}
      <ul class="collection-list">
        {#each organization.collections as collection (collection.id)}
          <li>
            <span class="dot" style={`background:${collection.color || 'var(--color-accent)'}`} aria-hidden="true"></span>
            <div class="collection-copy">
              <strong>{collection.name} <small>{collection.id}</small></strong>
              {#if collection.description}<span>{collection.description}</span>{/if}
            </div>
            <div class="collection-actions">
              {#if confirmDelete === collection.id}
                <button class="button danger" type="button" onclick={() => void remove(collection.id)} disabled={busy}>Confirmar exclusão</button>
                <button class="icon-button" type="button" aria-label="Cancelar exclusão" onclick={() => (confirmDelete = null)}><X size={14} /></button>
              {:else}
                <button class="icon-button" type="button" aria-label={`Editar coleção ${collection.name}`} onclick={() => startEdit(collection)}><Pencil size={14} /></button>
                <button class="icon-button" type="button" aria-label={`Excluir coleção ${collection.name}`} onclick={() => (confirmDelete = collection.id)}><Trash2 size={14} /></button>
              {/if}
            </div>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="muted">Nenhuma coleção criada ainda.</p>
    {/if}

    <form class="collection-form" onsubmit={(event) => { event.preventDefault(); void submit(); }}>
      <h3>{editingId ? `Editar ${editingId}` : 'Nova coleção'}</h3>
      {#if !editingId}
        <label class="field">
          <span>Id (kebab-case)</span>
          <input type="text" bind:value={id} placeholder="automacoes" aria-label="Id da coleção" required />
        </label>
      {/if}
      <label class="field">
        <span>Nome</span>
        <input type="text" bind:value={name} placeholder="Automações" aria-label="Nome da coleção" required />
      </label>
      <label class="field">
        <span>Descrição (opcional)</span>
        <input type="text" bind:value={description} aria-label="Descrição da coleção" />
      </label>
      <label class="field color-field">
        <span>Cor</span>
        <input type="color" bind:value={color} aria-label="Cor da coleção" />
      </label>
      {#if formError}<p class="form-error" role="alert">{formError}</p>{/if}
      <footer class="form-actions">
        {#if editingId}<button class="button secondary" type="button" onclick={resetForm} disabled={busy}>Cancelar edição</button>{/if}
        <button class="button primary" type="submit" disabled={busy || !name.trim() || (!editingId && !id.trim())}>
          {#if busy}<LoaderCircle size={14} class="spin" />{:else if editingId}<Save size={14} />{:else}<Plus size={14} />{/if}
          {editingId ? 'Salvar coleção' : 'Criar coleção'}
        </button>
      </footer>
    </form>
  </div>
</ModalFrame>

<style>
  .collections-content { padding: 18px 22px 22px; display: grid; gap: 18px; }
  .collection-list { display: grid; gap: 8px; margin: 0; padding: 0; list-style: none; }
  .collection-list li { display: flex; align-items: center; gap: 10px; padding: 9px 11px; border: 1px solid var(--color-border); border-radius: 8px; background: var(--color-surface); }
  .dot { width: 11px; height: 11px; flex: 0 0 auto; border-radius: 50%; }
  .collection-copy { display: grid; gap: 2px; min-width: 0; flex: 1; font-size: 12px; }
  .collection-copy span { color: var(--color-text-muted); font-size: 11px; }
  .collection-copy small { color: var(--color-text-faint); font: 10px var(--font-mono); }
  .collection-actions { display: flex; align-items: center; gap: 4px; }
  .icon-button { display: grid; place-items: center; width: 28px; height: 28px; border: 1px solid transparent; border-radius: 6px; background: transparent; color: var(--color-text-muted); }
  .icon-button:hover { border-color: var(--color-border); color: var(--color-text); }
  .collection-form { display: grid; gap: 11px; padding-top: 14px; border-top: 1px solid var(--color-border); }
  .collection-form h3 { font-size: 14px; }
  .field { display: grid; gap: 5px; color: var(--color-text-muted); font-size: 11px; }
  .field input[type='text'] { min-height: 35px; padding: 7px 9px; border: 1px solid var(--color-border); border-radius: 6px; background: var(--color-bg-elevated); color: var(--color-text); }
  .color-field input { width: 54px; height: 32px; padding: 2px; border: 1px solid var(--color-border); border-radius: 6px; background: var(--color-bg-elevated); }
  .form-error { color: var(--color-danger); font-size: 11px; }
  .form-actions { display: flex; justify-content: flex-end; gap: 8px; }
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 6px; min-height: 34px; padding: 0 11px; border: 1px solid var(--color-border); border-radius: 7px; font-size: 11px; font-weight: 600; }
  .button:disabled { opacity: .45; cursor: not-allowed; }
  .button.primary { border-color: var(--color-accent); background: var(--color-accent); color: white; }
  .button.secondary { background: var(--color-surface-2); color: var(--color-text); }
  .button.danger { border-color: rgba(248,113,113,.4); background: var(--color-danger-soft); color: var(--color-danger); }
  .muted { color: var(--color-text-muted); font-size: 12px; }
  .collections-content { gap: 20px; padding: 20px 24px 24px; }
  .collection-list { gap: 9px; }
  .collection-list li { min-height: 56px; padding: 10px 12px; border-radius: 10px; background: rgba(23,26,34,.72); }
  .collection-copy { gap: 3px; font-size: 13px; }
  .collection-copy span { font-size: 12px; line-height: 1.45; }
  .collection-actions { gap: 5px; }
  .icon-button { width: 32px; height: 32px; border-radius: 8px; }
  .collection-form { gap: 13px; padding-top: 18px; }
  .collection-form h3 { font-size: 15px; }
  .field { gap: 7px; font-size: 12px; }
  .field input[type='text'] { min-height: 39px; border-color: var(--color-border-strong); border-radius: 8px; background: rgba(15,17,23,.72); font-size: 12px; }
  .field input[type='text']:focus { border-color: var(--color-accent-hover); box-shadow: 0 0 0 3px rgba(139,92,246,.11); outline: none; }
  .color-field input { width: 60px; height: 36px; border-radius: 8px; }
  .form-actions { gap: 9px; }
  .button { min-height: 38px; border-radius: 9px; font-size: 12px; }
  .muted { font-size: 12px; }
</style>
