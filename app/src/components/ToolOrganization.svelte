<script lang="ts">
  import { Check, ExternalLink, LoaderCircle, Plus, Save, Trash2, X } from 'lucide-svelte';
  import type {
    OrganizationView,
    PendingItem,
    Tool,
    ToolOrganizationView,
    ToolStatus,
  } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import { errorMessage } from '../lib/api';
  import { renderSafeMarkdown } from '../lib/markdown';
  import { toolStatusLabels, toolStatusValues } from '../lib/presentation';

  let {
    tool,
    entry,
    organization,
    tools,
    bindings,
    onOpenTool,
    onToast,
    onOrgChange,
  }: {
    tool: Tool;
    entry: ToolOrganizationView;
    organization: OrganizationView;
    tools: Tool[];
    bindings: AppBindings;
    onOpenTool?: (id: string) => void;
    onToast: (message: string, kind?: 'success' | 'error' | 'info') => void;
    onOrgChange: (view: OrganizationView) => void;
  } = $props();

  const statusOptions = toolStatusValues.map((value) => ({ value, label: toolStatusLabels[value] }));

  let status = $state<ToolStatus>('development');
  let selectedCollections = $state<string[]>([]);
  let tagsText = $state('');
  let metaDirty = $state(false);
  let lastToolId = $state('');
  let metaSaving = $state(false);
  let pendingBusy = $state(false);

  let editingPage = $state(false);
  let pageSaving = $state(false);
  let pageDraft = $state({
    purpose: '',
    howTo: '',
    examples: '',
    notes: '',
    pending: [] as PendingItem[],
  });

  let purposeHtml = $state('');
  let howToHtml = $state('');
  let examplesHtml = $state('');
  let notesHtml = $state('');

  let relationChoice = $state('');
  let relationSaving = $state(false);

  $effect(() => {
    const currentId = tool.id;
    const nextStatus = entry.status;
    const nextCollections = entry.collections;
    const nextTags = entry.tags;
    if (currentId !== lastToolId || !metaDirty) {
      lastToolId = currentId;
      status = nextStatus;
      selectedCollections = [...nextCollections];
      tagsText = nextTags.join(', ');
      metaDirty = false;
    }
  });

  $effect(() => {
    const fields = [entry.purpose, entry.howTo, entry.examples, entry.notes] as const;
    let cancelled = false;
    (async () => {
      const rendered = await Promise.all(fields.map((text) => renderSafeMarkdown(text)));
      if (cancelled) return;
      [purposeHtml, howToHtml, examplesHtml, notesHtml] = rendered;
    })().catch((error) => {
      console.error('[jysnexus] falha ao renderizar markdown da página:', error);
      if (!cancelled) {
        purposeHtml = '';
        howToHtml = '';
        examplesHtml = '';
        notesHtml = '';
      }
    });
    return () => {
      cancelled = true;
    };
  });

  const collectionName = (id: string): string =>
    organization.collections.find((collection) => collection.id === id)?.name ?? id;

  const toolName = (id: string): string => tools.find((item) => item.id === id)?.name ?? id;
  const toolExists = (id: string): boolean => tools.some((item) => item.id === id);

  const currentTagSet = $derived(
    new Set(
      tagsText
        .split(/[,\n]/)
        .map((t) => t.trim().toLocaleLowerCase())
        .filter(Boolean),
    ),
  );

  const suggestedTags = $derived(
    [
      ...new Set([
        ...tools.flatMap((t) => t.tags),
        ...Object.values(organization.tools).flatMap((e) => e.tags),
      ]),
    ]
      .filter((tag) => !currentTagSet.has(tag.toLocaleLowerCase()))
      .sort((a, b) => a.localeCompare(b, 'pt-BR'))
      .slice(0, 12),
  );

  function appendSuggestedTag(tag: string): void {
    const existing = tagsText
      .split(/[,\n]/)
      .map((t) => t.trim())
      .filter(Boolean);
    if (existing.some((item) => item.toLocaleLowerCase() === tag.toLocaleLowerCase())) return;
    tagsText = [...existing, tag].join(', ');
    metaDirty = true;
  }

  const relationCandidates = $derived(
    tools
      .filter((item) => item.id !== tool.id && !entry.uses.includes(item.id))
      .sort((a, b) => a.name.localeCompare(b.name)),
  );

  async function saveMeta(): Promise<void> {
    metaSaving = true;
    try {
      const tags = tagsText
        .split(/[,\n]/)
        .map((tag) => tag.trim())
        .filter(Boolean);
      const view = await bindings.api.updateToolMeta(tool.id, {
        status,
        collections: selectedCollections,
        tags,
      });
      metaDirty = false;
      onOrgChange(view);
      onToast('Organização salva.', 'success');
    } catch (error) {
      onToast(`Não foi possível salvar: ${errorMessage(error)}`, 'error');
    } finally {
      metaSaving = false;
    }
  }

  function toggleCollection(id: string): void {
    metaDirty = true;
    selectedCollections = selectedCollections.includes(id)
      ? selectedCollections.filter((item) => item !== id)
      : [...selectedCollections, id];
  }

  function startEditPage(): void {
    pageDraft = {
      purpose: entry.purpose,
      howTo: entry.howTo,
      examples: entry.examples,
      notes: entry.notes,
      pending: entry.pending.map((item) => ({ ...item })),
    };
    editingPage = true;
  }

  function addPendingDraft(): void {
    pageDraft.pending = [
      ...pageDraft.pending,
      { id: `pending-${Date.now()}-${pageDraft.pending.length}`, text: '', done: false },
    ];
  }

  async function savePage(): Promise<void> {
    pageSaving = true;
    try {
      const pending = pageDraft.pending
        .filter((item) => item.text.trim())
        .map((item) => ({ ...item, text: item.text.trim() }));
      const view = await bindings.api.updateToolPage(tool.id, {
        purpose: pageDraft.purpose,
        howTo: pageDraft.howTo,
        examples: pageDraft.examples,
        notes: pageDraft.notes,
        pending,
      });
      onOrgChange(view);
      editingPage = false;
      onToast('Página salva.', 'success');
    } catch (error) {
      onToast(`Não foi possível salvar a página: ${errorMessage(error)}`, 'error');
    } finally {
      pageSaving = false;
    }
  }

  async function togglePending(item: PendingItem, done: boolean): Promise<void> {
    if (pendingBusy) return;
    pendingBusy = true;
    try {
      const view = await bindings.api.updateToolPage(tool.id, {
        purpose: entry.purpose,
        howTo: entry.howTo,
        examples: entry.examples,
        notes: entry.notes,
        pending: entry.pending.map((pending) =>
          pending.id === item.id ? { ...pending, done } : { ...pending },
        ),
      });
      onOrgChange(view);
    } catch (error) {
      onToast(`Não foi possível atualizar a pendência: ${errorMessage(error)}`, 'error');
    } finally {
      pendingBusy = false;
    }
  }

  async function addRelation(): Promise<void> {
    if (!relationChoice) return;
    relationSaving = true;
    try {
      const view = await bindings.api.setToolRelations(tool.id, [...entry.uses, relationChoice]);
      onOrgChange(view);
      relationChoice = '';
    } catch (error) {
      onToast(`Não foi possível adicionar a relação: ${errorMessage(error)}`, 'error');
    } finally {
      relationSaving = false;
    }
  }

  async function removeRelation(target: string): Promise<void> {
    relationSaving = true;
    try {
      const view = await bindings.api.setToolRelations(
        tool.id,
        entry.uses.filter((item) => item !== target),
      );
      onOrgChange(view);
    } catch (error) {
      onToast(`Não foi possível remover a relação: ${errorMessage(error)}`, 'error');
    } finally {
      relationSaving = false;
    }
  }
</script>

<div class="org-panel">
  {#if organization.error}
    <div class="inline-error" role="alert">Arquivo de organização inválido: {organization.error}</div>
  {/if}

  <section class="org-section" aria-labelledby="org-meta-heading">
    <div class="section-head">
      <div class="head-title-row">
        <h3 id="org-meta-heading">Catalogação</h3>
        {#if metaDirty}
          <span class="dirty-badge">Alterações pendentes</span>
        {/if}
      </div>
      <button class="button primary" type="button" onclick={saveMeta} disabled={metaSaving}>
        {#if metaSaving}<LoaderCircle size={14} class="spin" />{:else}<Save size={14} />{/if} Salvar organização
      </button>
    </div>
    <div class="meta-grid">
      <label class="field">
        <span>Status</span>
        <select bind:value={status} onchange={() => (metaDirty = true)} aria-label="Status da ferramenta">
          {#each statusOptions as option (option.value)}
            <option value={option.value}>{option.label}</option>
          {/each}
        </select>
      </label>
      <label class="field">
        <span>Tags (separadas por vírgula)</span>
        <input type="text" bind:value={tagsText} oninput={() => (metaDirty = true)} placeholder="python, cli, automacao" aria-label="Tags" />
      </label>
    </div>
    {#if entry.tags.length}
      <div class="chips" aria-label="Tags atuais">
        {#each entry.tags as tag (tag)}<span class="tag-chip">{tag}</span>{/each}
      </div>
    {/if}
    {#if suggestedTags.length}
      <div class="suggested-tags" aria-label="Sugestões de tags do catálogo">
        <span class="suggested-label">Tags existentes:</span>
        {#each suggestedTags as tag (tag)}
          <button
            type="button"
            class="suggested-chip"
            onclick={() => appendSuggestedTag(tag)}
          >+ {tag}</button>
        {/each}
      </div>
    {/if}
    <div class="field">
      <span>Coleções</span>
      {#if organization.collections.length}
        <div class="chip-grid">
          {#each organization.collections as collection (collection.id)}
            <label class="check-chip" data-color={collection.color || undefined}>
              <input
                type="checkbox"
                checked={selectedCollections.includes(collection.id)}
                onchange={() => toggleCollection(collection.id)}
              />
              <span>{collection.name}</span>
            </label>
          {/each}
        </div>
      {:else}
        <p class="muted">Nenhuma coleção criada. Use "Coleções" no catálogo para criar.</p>
      {/if}
    </div>
    {#if entry.collections.length}
      <div class="chips" aria-label="Coleções atuais">
        {#each entry.collections as id (id)}<span class="tag-chip">{collectionName(id)}</span>{/each}
      </div>
    {/if}
  </section>

  <section class="org-section" aria-labelledby="org-page-heading">
    <div class="section-head">
      <h3 id="org-page-heading">Página da ferramenta</h3>
      {#if !editingPage}
        <button class="button secondary" type="button" onclick={startEditPage}>Editar página</button>
      {:else}
        <div class="head-actions">
          <button class="button secondary" type="button" onclick={() => (editingPage = false)} disabled={pageSaving}>Cancelar</button>
          <button class="button primary" type="button" onclick={savePage} disabled={pageSaving}>
            {#if pageSaving}<LoaderCircle size={14} class="spin" />{:else}<Save size={14} />{/if} Salvar página
          </button>
        </div>
      {/if}
    </div>

    {#if editingPage}
      <div class="page-form">
        <label class="field">
          <span>Para que serve</span>
          <textarea rows="3" bind:value={pageDraft.purpose} aria-label="Para que serve"></textarea>
        </label>
        <label class="field">
          <span>Como usar</span>
          <textarea rows="3" bind:value={pageDraft.howTo} aria-label="Como usar"></textarea>
        </label>
        <label class="field">
          <span>Exemplos</span>
          <textarea rows="3" bind:value={pageDraft.examples} aria-label="Exemplos"></textarea>
        </label>
        <label class="field">
          <span>Anotações</span>
          <textarea rows="3" bind:value={pageDraft.notes} aria-label="Anotações"></textarea>
        </label>
        <div class="field">
          <span>Pendências</span>
          <div class="pending-edit">
            {#each pageDraft.pending as item, index (item.id)}
              <div class="pending-row">
                <input type="checkbox" bind:checked={item.done} aria-label={`Concluir pendência ${index + 1}`} />
                <input
                  type="text"
                  bind:value={item.text}
                  placeholder="Descreva a pendência"
                  aria-label={`Texto da pendência ${index + 1}`}
                />
                <button
                  class="icon-button"
                  type="button"
                  aria-label={`Remover pendência ${index + 1}`}
                  onclick={() => (pageDraft.pending = pageDraft.pending.filter((_, i) => i !== index))}
                ><Trash2 size={14} /></button>
              </div>
            {/each}
            <button class="button secondary small" type="button" onclick={addPendingDraft}><Plus size={13} /> Adicionar pendência</button>
          </div>
        </div>
      </div>
    {:else}
      <div class="page-view">
        {#if entry.purpose.trim()}
          <article class="page-block"><h4>Para que serve</h4><div class="org-markdown">{@html purposeHtml}</div></article>
        {/if}
        {#if entry.howTo.trim()}
          <article class="page-block"><h4>Como usar</h4><div class="org-markdown">{@html howToHtml}</div></article>
        {/if}
        {#if entry.examples.trim()}
          <article class="page-block"><h4>Exemplos</h4><div class="org-markdown">{@html examplesHtml}</div></article>
        {/if}
        {#if entry.notes.trim()}
          <article class="page-block"><h4>Anotações</h4><div class="org-markdown">{@html notesHtml}</div></article>
        {/if}
        <article class="page-block">
          <h4>Pendências</h4>
          {#if entry.pending.length}
            <ul class="pending-list">
              {#each entry.pending as item (item.id)}
                <li>
                  <label class="pending-check">
                    <input
                      type="checkbox"
                      checked={item.done}
                      disabled={pendingBusy}
                      onchange={(event) => void togglePending(item, event.currentTarget.checked)}
                    />
                    <span class={item.done ? 'done' : ''}>{item.text}</span>
                  </label>
                </li>
              {/each}
            </ul>
          {:else}
            <p class="muted">Nenhuma pendência registrada.</p>
          {/if}
        </article>
        {#if !entry.purpose.trim() && !entry.howTo.trim() && !entry.examples.trim() && !entry.notes.trim() && !entry.pending.length}
          <p class="muted">Página vazia. Use "Editar página" para descrever para que serve, como usar, exemplos, anotações e pendências.</p>
        {/if}
      </div>
    {/if}
  </section>

  <section class="org-section" aria-labelledby="org-relations-heading">
    <div class="section-head"><h3 id="org-relations-heading">Relações</h3></div>
    <div class="relation-block">
      <h4>Usa</h4>
      {#if entry.uses.length}
        <ul class="relation-list">
          {#each entry.uses as target (target)}
            <li>
              {#if onOpenTool && toolExists(target)}
                <button
                  type="button"
                  class="relation-link"
                  onclick={() => onOpenTool(target)}
                >
                  <span>{toolName(target)} <small>({target})</small></span>
                  <ExternalLink size={12} aria-hidden="true" />
                </button>
              {:else}
                <span>{toolName(target)} <small>({target})</small></span>
              {/if}
              <button
                class="icon-button"
                type="button"
                aria-label={`Remover relação com ${target}`}
                onclick={() => void removeRelation(target)}
                disabled={relationSaving}
              ><X size={14} /></button>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="muted">Esta ferramenta ainda não usa outras ferramentas.</p>
      {/if}
      <div class="relation-add">
        <select bind:value={relationChoice} aria-label="Adicionar ferramenta usada">
          <option value="">Selecionar ferramenta.</option>
          {#each relationCandidates as candidate (candidate.id)}
            <option value={candidate.id}>{candidate.name} ({candidate.id})</option>
          {/each}
        </select>
        <button class="button secondary" type="button" onclick={addRelation} disabled={!relationChoice || relationSaving}>
          <Plus size={14} /> Adicionar
        </button>
      </div>
    </div>
    <div class="relation-block">
      <h4>Usada por</h4>
      {#if entry.usedBy.length}
        <ul class="relation-list">
          {#each entry.usedBy as source (source)}
            <li>
              {#if onOpenTool && toolExists(source)}
                <button
                  type="button"
                  class="relation-link"
                  onclick={() => onOpenTool(source)}
                >
                  <span>{toolName(source)} <small>({source})</small></span>
                  <ExternalLink size={12} aria-hidden="true" />
                </button>
              {:else}
                <span>{toolName(source)} <small>({source})</small></span>
              {/if}
              {#if !toolExists(source)}<span class="orphan-tag">órfão</span>{/if}
            </li>
          {/each}
        </ul>
      {:else}
        <p class="muted">Nenhuma ferramenta registrada usa esta.</p>
      {/if}
    </div>
  </section>
</div>

<style>
  .org-panel { display: grid; gap: 18px; }
  .org-section { padding: clamp(16px, 2.5vw, 24px); border: 1px solid rgba(58,64,84,.84); border-radius: 14px; background: linear-gradient(145deg, rgba(23,26,34,.94), rgba(19,22,32,.92)); }
  .section-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; margin-bottom: 18px; }
  .head-title-row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .dirty-badge { padding: 2px 8px; border-radius: var(--radius-full); background: var(--color-warning-soft); color: var(--color-warning); font-size: 10px; font-weight: 600; }
  .suggested-tags { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin-top: 8px; }
  .suggested-label { color: var(--color-text-muted); font-size: 11px; }
  .suggested-chip { padding: 2px 8px; border: 1px solid var(--color-border); border-radius: var(--radius-full); background: var(--color-surface); color: var(--color-text-muted); font-size: 11px; }
  .suggested-chip:hover { border-color: rgba(167,139,250,.45); background: var(--color-accent-soft); color: var(--color-text); }
  .relation-link { display: inline-flex; align-items: center; gap: 6px; padding: 2px 4px; border: 0; border-radius: 6px; background: transparent; color: var(--color-text); font: inherit; text-align: left; }
  .relation-link:hover { color: var(--color-accent-hover); }
  .head-actions { display: flex; gap: 8px; }
  h3 { font-size: 16px; letter-spacing: -.015em; }
  h4 { margin-bottom: 9px; color: var(--color-text); font-size: 10px; font-weight: 600; letter-spacing: .1em; text-transform: uppercase; }
  .meta-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 15px 18px; }
  .field { display: grid; gap: 7px; color: var(--color-text-muted); font-size: 12px; }
  .field select, .field input[type='text'], .field textarea, .relation-add select {
    width: 100%; min-height: 39px; padding: 8px 10px; border: 1px solid var(--color-border-strong); border-radius: 8px;
    background: rgba(15,17,23,.72); color: var(--color-text); font: inherit; font-size: 12px;
  }
  .field textarea { min-height: 82px; resize: vertical; line-height: 1.6; }
  .field select:focus, .field input[type='text']:focus, .field textarea:focus, .relation-add select:focus {
    border-color: var(--color-accent-hover); box-shadow: 0 0 0 3px rgba(139,92,246,.11); outline: none;
  }
  .chip-grid { display: flex; flex-wrap: wrap; gap: 7px; }
  .check-chip { display: inline-flex; align-items: center; min-height: 32px; gap: 6px; padding: 5px 10px; border: 1px solid var(--color-border); border-radius: var(--radius-full); background: rgba(15,17,23,.6); color: var(--color-text-muted); font-size: 12px; }
  .check-chip:has(input:checked) { border-color: rgba(139,92,246,.42); background: var(--color-accent-soft); color: var(--color-text); }
  .check-chip input { accent-color: var(--color-accent); }
  .chips { display: flex; flex-wrap: wrap; gap: 6px; }
  .tag-chip { padding: 2px 8px; border-radius: var(--radius-full); background: var(--color-accent-soft); color: var(--color-accent-hover); font-size: 10px; }
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 6px; min-height: 36px; padding: 0 11px; border: 1px solid var(--color-border); border-radius: 9px; font-size: 12px; font-weight: 600; }
  .button:disabled { cursor: not-allowed; opacity: .45; }
  .button.primary { border-color: var(--color-accent); background: var(--color-accent); color: white; box-shadow: 0 3px 12px rgba(139,92,246,.18); }
  .button.secondary { background: var(--color-surface-2); color: var(--color-text); }
  .button.small { min-height: 29px; padding: 0 9px; font-size: 10px; }
  .icon-button { display: grid; place-items: center; width: 28px; height: 28px; border: 1px solid transparent; border-radius: 6px; background: transparent; color: var(--color-text-muted); }
  .icon-button:hover { border-color: var(--color-border); color: var(--color-text); }
  .page-form { display: grid; gap: 15px; }
  .page-view { display: grid; gap: 11px; }
  .page-block { padding: 16px 18px; border: 1px solid rgba(58,64,84,.8); border-radius: 10px; background: rgba(15,17,23,.48); }
  .org-markdown { color: var(--color-text-muted); font-size: 13px; line-height: 1.7; }
  .org-markdown :global(p), .org-markdown :global(ul), .org-markdown :global(ol) { margin: 8px 0; }
  .org-markdown :global(ul), .org-markdown :global(ol) { padding-left: 20px; }
  .org-markdown :global(code) { padding: 2px 4px; border-radius: 4px; background: var(--color-surface-2); font: 11px var(--font-mono); }
  .org-markdown :global(pre) { overflow: auto; padding: 10px; border: 1px solid rgba(58,64,84,.6); border-radius: 7px; background: #10121a; }
  .org-markdown :global(pre code) { padding: 0; background: none; }
  .org-markdown :global(a) { color: var(--color-accent-hover); }
  .pending-list { display: grid; gap: 7px; margin: 0; padding: 0; list-style: none; }
  .pending-check { display: flex; align-items: center; min-height: 30px; gap: 8px; color: var(--color-text-muted); font-size: 12px; }
  .pending-check input { width: 16px; height: 16px; accent-color: var(--color-accent); }
  .pending-check .done { color: var(--color-text-muted); text-decoration: line-through; }
  .pending-edit { display: grid; gap: 8px; }
  .pending-row { display: flex; align-items: center; gap: 7px; }
  .pending-row input[type='text'] { flex: 1; min-width: 0; min-height: 33px; padding: 6px 8px; border: 1px solid var(--color-border); border-radius: 6px; background: var(--color-bg-elevated); color: var(--color-text); }
  .pending-row input[type='checkbox'] { accent-color: var(--color-accent); }
  .relation-block { padding-top: 16px; margin-top: 14px; border-top: 1px solid var(--color-border); }
  .relation-block:first-of-type { padding-top: 0; margin-top: 0; border-top: 0; }
  .relation-list { display: grid; gap: 8px; margin: 0 0 9px; padding: 0; list-style: none; }
  .relation-list li { display: flex; align-items: center; justify-content: space-between; min-height: 40px; gap: 9px; padding: 6px 11px; border: 1px solid rgba(58,64,84,.8); border-radius: 9px; background: rgba(15,17,23,.48); font-size: 12px; }
  .relation-list small { color: var(--color-text-muted); font: 10px var(--font-mono); }
  .relation-add { display: flex; gap: 9px; }
  .relation-add select { flex: 1; min-width: 0; }
  .orphan-tag { padding: 1px 6px; border-radius: 4px; background: var(--color-warning-soft); color: var(--color-warning); font-size: 9px; }
  .muted { color: var(--color-text-muted); font-size: 12px; line-height: 1.55; }
  .inline-error { padding: 11px 13px; border: 1px solid rgba(248,113,113,.25); border-radius: var(--radius-md); background: var(--color-danger-soft); color: var(--color-danger); font-size: 11px; }
  @media (max-width: 700px) {
    .meta-grid { grid-template-columns: 1fr; }
    .section-head { align-items: flex-start; flex-direction: column; }
    .head-actions { width: 100%; }
    .head-actions > button { flex: 1; }
    .relation-add { align-items: stretch; flex-direction: column; }
    .relation-add .button { align-self: flex-start; }
  }
</style>
