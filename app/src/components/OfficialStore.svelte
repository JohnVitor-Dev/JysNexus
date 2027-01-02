<script lang="ts">
  import { onMount } from 'svelte';
  import {
    CheckCircle2,
    Download,
    ExternalLink,
    FolderOpen,
    LoaderCircle,
    PackageCheck,
    RefreshCw,
    Search,
    Sparkles,
    TriangleAlert,
  } from 'lucide-svelte';
  import type { OfficialCatalogItem, OfficialCatalogView, Tool } from '../lib/api';
  import { errorMessage } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import { normalizeText, toolTypeLabels } from '../lib/presentation';
  import ModalFrame from './ModalFrame.svelte';

  let {
    bindings,
    onOpenTool,
    onInstalled,
    onToast,
  }: {
    bindings: AppBindings;
    onOpenTool: (id: string) => void;
    onInstalled: (tool: Tool) => void | Promise<void>;
    onToast: (message: string, kind?: 'success' | 'error' | 'info') => void;
  } = $props();

  let catalog = $state<OfficialCatalogView | null>(null);
  let loading = $state(true);
  let loadError = $state('');
  let query = $state('');
  let selectedCategory = $state('all');

  let installModalItem = $state<OfficialCatalogItem | null>(null);
  let updateModalItem = $state<OfficialCatalogItem | null>(null);
  let customParentDir = $state<string | null>(null);
  let installing = $state(false);
  let installError = $state('');

  onMount(() => {
    void loadCatalog();
  });

  export async function reload(): Promise<void> {
    await loadCatalog();
  }

  async function loadCatalog(): Promise<void> {
    loading = true;
    loadError = '';
    try {
      catalog = await bindings.api.listOfficialCatalog();
    } catch (error) {
      loadError = errorMessage(error);
    } finally {
      loading = false;
    }
  }

  let filteredItems = $derived.by(() => {
    if (!catalog) return [];
    const needle = normalizeText(query);
    return catalog.items.filter((item) => {
      if (selectedCategory !== 'all' && item.category !== selectedCategory) return false;
      if (!needle) return true;
      const haystack = normalizeText(
        [
          item.card.id,
          item.card.name,
          item.card.description ?? '',
          toolTypeLabels[item.card.type],
          ...(item.card.tags ?? []),
        ].join(' '),
      );
      return haystack.includes(needle);
    });
  });

  let installDestinationPreview = $derived.by(() => {
    if (!installModalItem) return '';
    if (customParentDir?.trim()) {
      const clean = customParentDir.trim().replace(/[\\/]+$/, '');
      return `${clean}/${installModalItem.card.id}`;
    }
    return `<pasta de dados do JysNexus>/installed-tools/${installModalItem.category}/${installModalItem.card.id}`;
  });

  function openInstallModal(item: OfficialCatalogItem): void {
    installModalItem = item;
    customParentDir = null;
    installError = '';
  }

  function closeInstallModal(): void {
    if (installing) return;
    installModalItem = null;
    customParentDir = null;
    installError = '';
  }

  function openUpdateModal(item: OfficialCatalogItem): void {
    updateModalItem = item;
    installError = '';
  }

  function closeUpdateModal(): void {
    if (installing) return;
    updateModalItem = null;
    installError = '';
  }

  async function confirmUpdate(): Promise<void> {
    if (!updateModalItem || installing) return;
    installing = true;
    installError = '';
    try {
      const updated = await bindings.api.updateOfficialTool(updateModalItem.card.id);
      updateModalItem = null;
      await loadCatalog();
      await onInstalled(updated);
      onToast(`${updated.name} atualizada para v${updated.version}.`, 'success');
    } catch (error) {
      installError = errorMessage(error);
    } finally {
      installing = false;
    }
  }

  async function chooseInstallFolder(): Promise<void> {
    installError = '';
    try {
      const picked = await bindings.api.pickFolder();
      if (picked) {
        customParentDir = picked;
      }
    } catch (error) {
      installError = errorMessage(error);
    }
  }

  async function confirmInstall(): Promise<void> {
    if (!installModalItem || installing) return;
    installing = true;
    installError = '';
    try {
      const created = await bindings.api.installOfficialTool({
        toolId: installModalItem.card.id,
        targetParentDir: customParentDir?.trim() ? customParentDir.trim() : null,
      });
      installModalItem = null;
      customParentDir = null;
      await loadCatalog();
      await onInstalled(created);
      onToast(`${created.name} instalada localmente.`, 'success');
    } catch (error) {
      installError = errorMessage(error);
    } finally {
      installing = false;
    }
  }
</script>

<section class="official-store" aria-labelledby="official-store-heading">
  <div class="section-heading">
    <div>
      <p class="eyebrow">Storage do autor</p>
      <h2 id="official-store-heading">Catálogo Oficial</h2>
      <p class="section-description">
        Ferramentas e skills curadas que acompanham o JysNexus, prontas para instalação local em um clique.
      </p>
    </div>
    <div class="heading-right">
      {#if catalog?.available}
        <span class="count">
          {filteredItems.length} {filteredItems.length === 1 ? 'item' : 'itens'}
        </span>
      {/if}
      <button class="button secondary" type="button" onclick={() => void loadCatalog()} disabled={loading}>
        <RefreshCw size={14} class={loading ? 'spin' : ''} aria-hidden="true" />
        Atualizar
      </button>
    </div>
  </div>

  {#if loading}
    <div class="state-box" role="status">
      <LoaderCircle size={20} class="spin" aria-hidden="true" />
      <span>Carregando catálogo oficial…</span>
    </div>
  {:else if loadError}
    <div class="state-box error" role="alert">
      <TriangleAlert size={20} aria-hidden="true" />
      <strong>Não foi possível carregar o catálogo oficial</strong>
      <p>{loadError}</p>
      <button class="button secondary" type="button" onclick={() => void loadCatalog()}>Tentar novamente</button>
    </div>
  {:else if !catalog || !catalog.available}
    <div class="state-box">
      <PackageCheck size={22} aria-hidden="true" />
      <strong>Catálogo oficial indisponível</strong>
      <p>{catalog?.error || 'Nenhum índice oficial encontrado nesta instalação.'}</p>
    </div>
  {:else}
    <div class="store-controls">
      <label class="search-field">
        <Search size={15} aria-hidden="true" />
        <span class="sr-only">Buscar no catálogo oficial</span>
        <input bind:value={query} type="search" placeholder="Buscar no catálogo oficial…" />
      </label>

      <div class="category-chips" role="group" aria-label="Filtrar por categoria">
        <button
          type="button"
          class="chip"
          aria-pressed={selectedCategory === 'all'}
          onclick={() => (selectedCategory = 'all')}
        >
          Todas
        </button>
        {#each catalog.categories as category (category.id)}
          <button
            type="button"
            class="chip"
            aria-pressed={selectedCategory === category.id}
            onclick={() => (selectedCategory = category.id)}
            title={category.description || undefined}
          >
            {category.name}
          </button>
        {/each}
      </div>
    </div>

    {#if filteredItems.length > 0}
      <div class="store-grid">
        {#each filteredItems as item (item.card.id)}
          <article class="store-card">
            <div class="card-top">
              <span class="card-mark" aria-hidden="true">{item.card.name.slice(0, 1).toLocaleUpperCase()}</span>
              <div class="card-badges">
                <span class="type-pill">{toolTypeLabels[item.card.type]}</span>
                {#if item.featured}
                  <span class="featured-pill"><Sparkles size={11} aria-hidden="true" /> Destaque</span>
                {/if}
                {#if item.installed && item.updateAvailable}
                  <span class="update-pill">
                    Atualização {item.installedVersion ? `v${item.installedVersion} → ` : ''}v{item.card.version}
                  </span>
                {:else if item.installed}
                  <span class="installed-pill"><CheckCircle2 size={11} aria-hidden="true" /> Instalada</span>
                {/if}
              </div>
            </div>

            <h3>{item.card.name}</h3>
            <p class="card-desc">{item.card.description || 'Sem descrição informada.'}</p>

            {#if item.card.tags?.length}
              <div class="card-tags" aria-label="Tags">
                {#each item.card.tags.slice(0, 4) as tag (tag)}
                  <span class="tag-chip">{tag}</span>
                {/each}
              </div>
            {/if}

            {#if item.installed && item.installedDir}
              <p class="installed-path" title={item.installedDir}>
                <code>{item.installedDir}</code>
              </p>
            {/if}

            <div class="card-actions">
              {#if item.installed && item.updateAvailable}
                <button
                  class="button primary"
                  type="button"
                  onclick={() => openUpdateModal(item)}
                >
                  <RefreshCw size={14} aria-hidden="true" /> Atualizar para v{item.card.version}
                </button>
                <button
                  class="button secondary"
                  type="button"
                  onclick={() => onOpenTool(item.card.id)}
                >
                  <ExternalLink size={14} aria-hidden="true" /> Abrir
                </button>
              {:else if item.installed}
                <button
                  class="button secondary"
                  type="button"
                  onclick={() => onOpenTool(item.card.id)}
                >
                  <ExternalLink size={14} aria-hidden="true" /> Abrir no catálogo
                </button>
              {:else}
                <button
                  class="button primary"
                  type="button"
                  onclick={() => openInstallModal(item)}
                >
                  <Download size={14} aria-hidden="true" /> Instalar localmente
                </button>
              {/if}
            </div>
          </article>
        {/each}
      </div>
    {:else}
      <div class="state-box">
        <Search size={20} aria-hidden="true" />
        <strong>Nenhum item encontrado</strong>
        <p>Tente outro termo de busca ou selecione outra categoria.</p>
      </div>
    {/if}
  {/if}
</section>

{#if installModalItem}
  <ModalFrame title={`Instalar ${installModalItem.card.name}`} closeDisabled={installing} onClose={closeInstallModal}>
    <div class="install-modal">
      <p class="install-lead">
        Os arquivos de <strong>{installModalItem.card.name}</strong> serão copiados para o seu computador e a ficha será registrada no catálogo do JysNexus.
      </p>

      <div class="dest-box">
        <div class="dest-head">
          <span>Pasta de destino</span>
          <div class="dest-buttons">
            <button
              class="button secondary small"
              type="button"
              disabled={installing}
              onclick={() => void chooseInstallFolder()}
            >
              <FolderOpen size={13} aria-hidden="true" /> Escolher pasta…
            </button>
            {#if customParentDir}
              <button
                class="button subtle small"
                type="button"
                disabled={installing}
                onclick={() => (customParentDir = null)}
              >
                Usar padrão
              </button>
            {/if}
          </div>
        </div>
        <code class="dest-path">{installDestinationPreview}</code>
      </div>

      <p class="install-note">
        Nenhum arquivo <code>jys.json</code> será criado dentro da pasta instalada; a ficha fica salva no catálogo do JysNexus.
      </p>

      {#if installError}
        <p class="form-error" role="alert">{installError}</p>
      {/if}

      <footer class="form-actions">
        <button class="button secondary" type="button" onclick={closeInstallModal} disabled={installing}>
          Cancelar
        </button>
        <button class="button primary" type="button" onclick={() => void confirmInstall()} disabled={installing}>
          {#if installing}
            <LoaderCircle size={14} class="spin" aria-hidden="true" /> Instalando…
          {:else}
            <Download size={14} aria-hidden="true" /> Confirmar instalação
          {/if}
        </button>
      </footer>
    </div>
  </ModalFrame>
{/if}

{#if updateModalItem}
  <ModalFrame title={`Atualizar ${updateModalItem.card.name}`} closeDisabled={installing} onClose={closeUpdateModal}>
    <div class="install-modal">
      <p class="install-lead">
        Atualizar os arquivos locais de <strong>{updateModalItem.card.name}</strong>
        {#if updateModalItem.installedVersion && updateModalItem.card.version}
          de <code>v{updateModalItem.installedVersion}</code> para <code>v{updateModalItem.card.version}</code>
        {/if}?
      </p>
      {#if updateModalItem.installedDir}
        <div class="dest-box">
          <div class="dest-head"><span>Pasta instalada</span></div>
          <code class="dest-path">{updateModalItem.installedDir}</code>
        </div>
      {/if}
      <p class="install-note">
        A atualização substitui os arquivos com backup temporário e rollback automático em caso de erro, sem criar <code>jys.json</code> na pasta.
      </p>
      {#if installError}
        <p class="form-error" role="alert">{installError}</p>
      {/if}
      <footer class="form-actions">
        <button class="button secondary" type="button" onclick={closeUpdateModal} disabled={installing}>
          Cancelar
        </button>
        <button class="button primary" type="button" onclick={() => void confirmUpdate()} disabled={installing}>
          {#if installing}
            <LoaderCircle size={14} class="spin" aria-hidden="true" /> Atualizando…
          {:else}
            <RefreshCw size={14} aria-hidden="true" /> Confirmar atualização
          {/if}
        </button>
      </footer>
    </div>
  </ModalFrame>
{/if}

<style>
  .official-store {
    width: min(100%, 1260px);
    margin: 0 auto;
    padding: clamp(22px, 3vw, 34px) clamp(18px, 3.5vw, 40px) 52px;
  }

  .section-heading {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 18px;
    margin-bottom: 20px;
  }

  .eyebrow {
    color: var(--color-accent-hover);
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.11em;
    text-transform: uppercase;
  }

  h2 {
    margin-top: 4px;
    font-size: clamp(22px, 2.6vw, 26px);
    font-weight: 700;
    letter-spacing: -0.025em;
  }

  .section-description {
    margin-top: 5px;
    max-width: 68ch;
    color: var(--color-text-muted);
    font-size: 13px;
  }

  .heading-right {
    display: flex;
    align-items: center;
    gap: 10px;
    flex: 0 0 auto;
  }

  .count {
    padding: 5px 11px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-full);
    background: rgba(23, 26, 34, 0.58);
    color: var(--color-text-muted);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .store-controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
    margin-bottom: 18px;
  }

  .search-field {
    display: flex;
    flex: 1;
    min-width: min(100%, 240px);
    align-items: center;
    gap: 8px;
    min-height: 40px;
    padding: 0 12px;
    border: 1px solid var(--color-border);
    border-radius: 9px;
    background: var(--color-bg-elevated);
    color: var(--color-text-muted);
  }

  .search-field:focus-within {
    border-color: rgba(167, 139, 250, 0.64);
    box-shadow: 0 0 0 3px rgba(139, 92, 246, 0.1);
  }

  .search-field input {
    width: 100%;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    color: var(--color-text);
    font-size: 13px;
  }

  .search-field input::placeholder {
    color: var(--color-text-muted);
  }

  .category-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 7px;
  }

  .chip {
    min-height: 34px;
    padding: 0 12px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-full);
    background: var(--color-surface);
    color: var(--color-text-muted);
    font-size: 12px;
    font-weight: 500;
  }

  .chip:hover {
    border-color: var(--color-border-strong);
    color: var(--color-text);
  }

  .chip[aria-pressed='true'] {
    border-color: rgba(139, 92, 246, 0.45);
    background: var(--color-accent-soft);
    color: var(--color-accent-hover);
  }

  .store-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 300px), 1fr));
    gap: 14px;
  }

  .store-card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 18px;
    border: 1px solid var(--color-border);
    border-radius: 13px;
    background: var(--color-surface);
  }

  .card-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .card-mark {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 10px;
    background: var(--color-accent-soft);
    color: var(--color-accent-hover);
    font-size: 15px;
    font-weight: 700;
  }

  .card-badges {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px;
  }

  .type-pill,
  .featured-pill,
  .installed-pill,
  .update-pill {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px 8px;
    border-radius: var(--radius-full);
    font-size: 11px;
    font-weight: 600;
  }

  .type-pill {
    background: var(--color-surface-2);
    color: var(--color-text-muted);
  }

  .featured-pill {
    background: var(--color-accent-soft);
    color: var(--color-accent-hover);
  }

  .installed-pill {
    background: var(--color-success-soft);
    color: var(--color-success);
  }

  .update-pill {
    background: var(--color-info-soft);
    color: var(--color-info);
  }

  .store-card h3 {
    font-size: 15px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }

  .card-desc {
    color: var(--color-text-muted);
    font-size: 12.5px;
    line-height: 1.5;
  }

  .card-tags {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .tag-chip {
    padding: 2px 8px;
    border-radius: var(--radius-full);
    background: var(--color-surface-2);
    color: var(--color-text-muted);
    font-size: 11px;
  }

  .installed-path {
    margin-top: auto;
    padding: 6px 8px;
    border-radius: 6px;
    background: var(--color-bg-elevated);
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .installed-path code {
    color: var(--color-text-muted);
    font: 11px var(--font-mono);
    overflow-wrap: anywhere;
  }

  .card-actions {
    display: flex;
    justify-content: flex-start;
    margin-top: auto;
    padding-top: 6px;
  }

  .state-box {
    display: grid;
    justify-items: center;
    gap: 8px;
    padding: 56px 24px;
    border: 1px dashed var(--color-border-strong);
    border-radius: var(--radius-lg);
    background: rgba(23, 26, 34, 0.32);
    color: var(--color-text-muted);
    text-align: center;
  }

  .state-box strong {
    color: var(--color-text);
    font-size: 15px;
  }

  .state-box.error {
    border-style: solid;
    border-color: rgba(248, 113, 113, 0.3);
    background: var(--color-danger-soft);
    color: var(--color-danger);
  }

  .install-modal {
    display: grid;
    gap: 15px;
    padding: 20px 24px 24px;
  }

  .install-lead {
    color: var(--color-text-muted);
    font-size: 13px;
    line-height: 1.55;
  }

  .install-lead strong {
    color: var(--color-text);
  }

  .dest-box {
    display: grid;
    gap: 8px;
    padding: 12px 14px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface);
  }

  .dest-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    color: var(--color-text);
    font-size: 12px;
    font-weight: 600;
  }

  .dest-buttons {
    display: flex;
    gap: 6px;
  }

  .dest-path {
    padding: 8px 10px;
    border-radius: 7px;
    background: var(--color-bg-elevated);
    color: var(--color-text);
    font: 11px var(--font-mono);
    overflow-wrap: anywhere;
  }

  .install-note {
    color: var(--color-text-muted);
    font-size: 12px;
    line-height: 1.5;
  }

  .install-note code {
    padding: 1px 4px;
    border-radius: 4px;
    background: var(--color-surface-2);
    font: 11px var(--font-mono);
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
    gap: 7px;
    min-height: 36px;
    padding: 0 13px;
    border: 1px solid var(--color-border);
    border-radius: 9px;
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
  }

  .button.small {
    min-height: 30px;
    padding: 0 10px;
    font-size: 11px;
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
    border-color: var(--color-border-strong);
    background: var(--color-surface-3);
  }

  .button.subtle {
    border-color: transparent;
    background: transparent;
    color: var(--color-text-muted);
  }

  .button.subtle:hover:not(:disabled) {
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

  @media (max-width: 700px) {
    .official-store {
      padding: 20px 16px 36px;
    }

    .section-heading {
      flex-direction: column;
    }
  }
</style>
