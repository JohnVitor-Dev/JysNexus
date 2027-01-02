<script lang="ts">
  import { onMount } from 'svelte';
  import {
    CheckCircle2,
    FileText,
    FolderOpen,
    FolderSearch,
    Info,
    LoaderCircle,
    TriangleAlert,
  } from 'lucide-svelte';
  import type {
    AddToolInput,
    BatchInspection,
    FolderInspection,
    Tool,
    ToolType,
  } from '../lib/api';
  import { errorMessage } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import { toolTypeLabels, toolTypeValues } from '../lib/presentation';
  import ModalFrame from './ModalFrame.svelte';

  let {
    bindings,
    initialRootPath = null,
    onClose,
    onImported,
  }: {
    bindings: AppBindings;
    initialRootPath?: string | null;
    onClose: () => void;
    onImported: (tools: Tool[]) => void | Promise<void>;
  } = $props();

  interface CandidateDraft {
    path: string;
    selected: boolean;
    id: string;
    name: string;
    type: ToolType;
    useInternalManifest: boolean;
    inspection: FolderInspection;
  }

  let rootPath = $state('');
  let inspecting = $state(false);
  let importing = $state(false);
  let inspection = $state<BatchInspection | null>(null);
  let drafts = $state<CandidateDraft[]>([]);
  let error = $state('');
  let inspectSeq = 0;

  let selectedDrafts = $derived(drafts.filter((draft) => draft.selected));
  let allSelected = $derived(drafts.length > 0 && selectedDrafts.length === drafts.length);

  onMount(() => {
    if (initialRootPath?.trim()) {
      rootPath = initialRootPath.trim();
      void inspectRoot(rootPath);
    }
  });

  async function pickRootFolder(): Promise<void> {
    error = '';
    try {
      const picked = await bindings.api.pickFolder();
      if (picked) {
        rootPath = picked;
        await inspectRoot(picked);
      }
    } catch (cause) {
      error = errorMessage(cause);
    }
  }

  async function inspectRoot(targetPath = rootPath): Promise<void> {
    const clean = targetPath.trim();
    if (!clean) {
      error = 'Informe ou escolha uma pasta para inspecionar subpastas.';
      return;
    }
    const seq = ++inspectSeq;
    inspecting = true;
    error = '';
    try {
      const result = await bindings.api.inspectBatchFolder(clean);
      if (seq !== inspectSeq) return;
      inspection = result;
      drafts = result.candidates.map((candidate) => ({
        path: candidate.path,
        selected: true,
        id: candidate.suggestedCard.id,
        name: candidate.suggestedCard.name,
        type: candidate.suggestedCard.type,
        useInternalManifest: Boolean(candidate.hasManifest && !candidate.manifestError),
        inspection: candidate,
      }));
    } catch (cause) {
      if (seq !== inspectSeq) return;
      inspection = null;
      drafts = [];
      error = errorMessage(cause);
    } finally {
      if (seq === inspectSeq) inspecting = false;
    }
  }

  function handlePathKeydown(event: KeyboardEvent): void {
    if (event.key === 'Enter') {
      event.preventDefault();
      if (rootPath.trim() && !inspecting && !importing) {
        void inspectRoot(rootPath);
      }
    }
  }

  function toggleAll(): void {
    const next = !allSelected;
    drafts = drafts.map((draft) => ({ ...draft, selected: next }));
  }

  async function submitBatch(): Promise<void> {
    if (!selectedDrafts.length || importing || inspecting) return;
    error = '';
    importing = true;
    try {
      const inputs: AddToolInput[] = selectedDrafts.map((draft) => ({
        path: draft.path,
        useInternalManifest: draft.useInternalManifest,
        card: {
          ...draft.inspection.suggestedCard,
          schemaVersion: 2,
          id: draft.id.trim(),
          name: draft.name.trim(),
          type: draft.type,
        },
      }));
      const created = await bindings.api.addToolsBatch(inputs);
      await onImported(created);
    } catch (cause) {
      error = errorMessage(cause);
    } finally {
      importing = false;
    }
  }
</script>

<ModalFrame title="Importar ferramentas em lote" closeDisabled={importing} {onClose}>
  <div class="batch-content">
    <p class="intro">
      Escolha uma pasta pai para inspecionar suas subpastas imediatas. Pastas sem <code>jys.json</code> recebem uma ficha sugerida e são salvas no catálogo do JysNexus sem alterar nada na pasta.
    </p>

    <label class="field">
      <span>Pasta com ferramentas</span>
      <div class="folder-row">
        <input
          type="text"
          bind:value={rootPath}
          aria-label="Pasta raiz para importação em lote"
          placeholder="C:/projetos/ferramentas ou /home/usuario/tools"
          onkeydown={handlePathKeydown}
        />
        <button
          class="button secondary"
          type="button"
          disabled={inspecting || importing}
          onclick={() => void pickRootFolder()}
        >
          <FolderOpen size={15} aria-hidden="true" /> Escolher pasta…
        </button>
        <button
          class="button secondary"
          type="button"
          disabled={inspecting || importing || !rootPath.trim()}
          onclick={() => void inspectRoot()}
        >
          {#if inspecting}
            <LoaderCircle size={15} class="spin" aria-hidden="true" />
          {:else}
            <FolderSearch size={15} aria-hidden="true" />
          {/if}
          Inspecionar pasta
        </button>
      </div>
    </label>

    {#if inspection}
      {#if !inspection.exists}
        <div class="notice warning" role="alert">
          <TriangleAlert size={15} aria-hidden="true" />
          <span>Pasta não encontrada no disco: <code>{inspection.rootPath}</code></span>
        </div>
      {:else}
        <div class="summary-bar">
          <span>
            <strong>{drafts.length}</strong> {drafts.length === 1 ? 'candidata encontrada' : 'candidatas encontradas'}
            {#if inspection.skippedExisting > 0}
              · {inspection.skippedExisting} já {inspection.skippedExisting === 1 ? 'catalogada' : 'catalogadas'}
            {/if}
          </span>
          {#if drafts.length > 0}
            <button class="link-btn" type="button" onclick={toggleAll} disabled={importing}>
              {allSelected ? 'Desmarcar todas' : 'Selecionar todas'}
            </button>
          {/if}
        </div>

        {#if drafts.length === 0}
          <div class="empty-candidates">
            <Info size={18} aria-hidden="true" />
            <p>Nenhuma nova subpasta candidata encontrada nesta pasta.</p>
          </div>
        {:else}
          <div class="candidate-list">
            {#each drafts as draft (draft.path)}
              <div class="candidate-card" data-selected={draft.selected}>
                <div class="candidate-top">
                  <label class="candidate-check">
                    <input
                      type="checkbox"
                      bind:checked={draft.selected}
                      aria-label={`Selecionar ${draft.name || draft.inspection.folderName}`}
                    />
                    <strong>{draft.inspection.folderName}</strong>
                  </label>

                  <div class="candidate-pills">
                    {#if draft.inspection.hasManifest && !draft.inspection.manifestError}
                      <span class="pill success"><CheckCircle2 size={12} aria-hidden="true" /> jys.json</span>
                    {:else if draft.inspection.manifestError}
                      <span class="pill warning"><TriangleAlert size={12} aria-hidden="true" /> jys.json inválido</span>
                    {:else}
                      <span class="pill info"><Info size={12} aria-hidden="true" /> Sem jys.json</span>
                    {/if}
                    {#if draft.inspection.hasReadme}
                      <span class="pill"><FileText size={11} aria-hidden="true" /> README</span>
                    {/if}
                    {#if draft.inspection.hasSkillMd}
                      <span class="pill"><FileText size={11} aria-hidden="true" /> SKILL.md</span>
                    {/if}
                  </div>
                </div>

                <code class="candidate-path">{draft.path}</code>

                {#if draft.selected}
                  <div class="candidate-fields">
                    <label class="mini-field">
                      <span>Nome</span>
                      <input
                        type="text"
                        bind:value={draft.name}
                        aria-label={`Nome de ${draft.inspection.folderName}`}
                      />
                    </label>
                    <label class="mini-field">
                      <span>Id</span>
                      <input
                        type="text"
                        bind:value={draft.id}
                        aria-label={`Id de ${draft.inspection.folderName}`}
                      />
                    </label>
                    <label class="mini-field">
                      <span>Tipo</span>
                      <select
                        bind:value={draft.type}
                        aria-label={`Tipo de ${draft.inspection.folderName}`}
                      >
                        {#each toolTypeValues as value (value)}
                          <option value={value}>{toolTypeLabels[value]}</option>
                        {/each}
                      </select>
                    </label>
                  </div>
                {/if}
              </div>
            {/each}
          </div>
        {/if}
      {/if}
    {/if}

    {#if error}
      <p class="form-error" role="alert">{error}</p>
    {/if}

    <footer class="form-actions">
      <button class="button secondary" type="button" onclick={onClose} disabled={importing}>
        Cancelar
      </button>
      <button
        class="button primary"
        type="button"
        disabled={!selectedDrafts.length || importing || inspecting}
        onclick={() => void submitBatch()}
      >
        {#if importing}
          <LoaderCircle size={14} class="spin" aria-hidden="true" /> Importando…
        {:else}
          Importar selecionadas ({selectedDrafts.length})
        {/if}
      </button>
    </footer>
  </div>
</ModalFrame>

<style>
  .batch-content {
    display: grid;
    gap: 15px;
    padding: 20px 24px 24px;
  }

  .intro {
    color: var(--color-text-muted);
    font-size: 12.5px;
    line-height: 1.55;
  }

  .intro code {
    padding: 1px 4px;
    border-radius: 4px;
    background: var(--color-surface-2);
    font: 11px var(--font-mono);
  }

  .field {
    display: grid;
    gap: 7px;
  }

  .field > span {
    color: var(--color-text);
    font-size: 12px;
    font-weight: 600;
  }

  .folder-row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .folder-row input {
    flex: 1;
    min-width: 180px;
    min-height: 36px;
    padding: 7px 10px;
    border: 1px solid var(--color-border);
    border-radius: 7px;
    background: var(--color-surface);
    color: var(--color-text);
    font-size: 12px;
  }

  .notice.warning {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    border-radius: 8px;
    background: var(--color-warning-soft);
    color: var(--color-warning);
    font-size: 12px;
  }

  .summary-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    color: var(--color-text-muted);
    font-size: 12px;
  }

  .summary-bar strong {
    color: var(--color-text);
  }

  .link-btn {
    border: 0;
    background: none;
    color: var(--color-accent-hover);
    font-size: 12px;
    font-weight: 600;
  }

  .link-btn:hover {
    text-decoration: underline;
  }

  .empty-candidates {
    display: grid;
    justify-items: center;
    gap: 8px;
    padding: 28px 16px;
    border: 1px dashed var(--color-border-strong);
    border-radius: 10px;
    color: var(--color-text-muted);
    font-size: 12.5px;
    text-align: center;
  }

  .candidate-list {
    display: grid;
    gap: 10px;
    max-height: 320px;
    overflow-y: auto;
    padding-right: 2px;
  }

  .candidate-card {
    display: grid;
    gap: 8px;
    padding: 12px;
    border: 1px solid var(--color-border);
    border-radius: 10px;
    background: var(--color-surface);
  }

  .candidate-card[data-selected='true'] {
    border-color: rgba(139, 92, 246, 0.35);
    background: rgba(139, 92, 246, 0.05);
  }

  .candidate-top {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .candidate-check {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
    font-size: 13px;
  }

  .candidate-pills {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .pill {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 7px;
    border-radius: var(--radius-full);
    background: var(--color-surface-2);
    color: var(--color-text-muted);
    font-size: 10.5px;
    font-weight: 600;
  }

  .pill.success {
    background: var(--color-success-soft);
    color: var(--color-success);
  }

  .pill.warning {
    background: var(--color-warning-soft);
    color: var(--color-warning);
  }

  .pill.info {
    background: var(--color-info-soft);
    color: var(--color-info);
  }

  .candidate-path {
    color: var(--color-text-muted);
    font: 11px var(--font-mono);
    overflow-wrap: anywhere;
  }

  .candidate-fields {
    display: grid;
    grid-template-columns: 1.2fr 1fr 0.8fr;
    gap: 8px;
    padding-top: 4px;
  }

  .mini-field {
    display: grid;
    gap: 4px;
  }

  .mini-field span {
    color: var(--color-text-muted);
    font-size: 11px;
  }

  .mini-field input,
  .mini-field select {
    width: 100%;
    min-height: 32px;
    padding: 5px 8px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: var(--color-bg-elevated);
    color: var(--color-text);
    font-size: 12px;
  }

  .form-error {
    padding: 10px 12px;
    border: 1px solid rgba(248, 113, 113, 0.3);
    border-radius: 8px;
    background: var(--color-danger-soft);
    color: var(--color-danger);
    font-size: 12px;
  }

  .form-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }

  .button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-height: 36px;
    padding: 0 12px;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
  }

  .button.primary {
    border-color: var(--color-accent-strong);
    background: var(--color-accent-strong);
    color: #ffffff;
  }

  .button.secondary {
    background: var(--color-surface-2);
    color: var(--color-text);
  }

  .button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  :global(.spin) {
    animation: spin 0.8s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (max-width: 560px) {
    .candidate-fields {
      grid-template-columns: 1fr;
    }
  }
</style>
