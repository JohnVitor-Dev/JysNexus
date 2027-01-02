<script lang="ts">
  import { onMount } from 'svelte';
  import {
    ExternalLink,
    FolderOpen,
    Link2,
    LoaderCircle,
    Plug,
    RefreshCw,
    RotateCcw,
    Trash2,
    TriangleAlert,
  } from 'lucide-svelte';
  import type {
    ActivationState,
    ActivationStatus,
    AgentId,
    IntegrationKind,
    IntegrationWorkspaceView,
    ToolActivationSummary,
  } from '../lib/api';
  import { errorMessage } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import {
    activationStateLabels,
    agentLabels,
    agentValues,
    toolTypeLabels,
  } from '../lib/presentation';
  import ModalFrame from './ModalFrame.svelte';

  let {
    bindings,
    onOpenTool,
    onToast,
  }: {
    bindings: AppBindings;
    onOpenTool: (toolId: string) => void;
    onToast: (message: string, kind?: 'success' | 'error' | 'info') => void;
  } = $props();

  type StateFilter = 'all' | 'active' | 'attention';
  type ConfirmAction = {
    mode: 'mcp-apply' | 'mcp-remove' | 'skill-install' | 'skill-remove' | 'orphan-remove';
    toolId: string;
    toolName: string;
    agent: AgentId;
    kind: IntegrationKind;
    targetPath: string;
    entryKey?: string | null;
  };

  let summaries = $state<ToolActivationSummary[]>([]);
  let workspace = $state<IntegrationWorkspaceView | null>(null);
  let workspaceBusy = $state(false);
  let loading = $state(true);
  let loadError = $state('');
  let agentFilter = $state<AgentId | 'all'>('all');
  let stateFilter = $state<StateFilter>('all');

  let confirmAction = $state<ConfirmAction | null>(null);
  let actionBusy = $state(false);
  let actionError = $state('');

  onMount(() => {
    void loadAll();
  });

  async function loadAll(): Promise<void> {
    loading = true;
    loadError = '';
    try {
      const [ws, list] = await Promise.all([
        bindings.api.getIntegrationWorkspace().catch(() => null),
        bindings.api.listAllActivations(),
      ]);
      workspace = ws;
      summaries = list;
    } catch (error) {
      loadError = errorMessage(error);
    } finally {
      loading = false;
    }
  }

  async function pickWorkspace(): Promise<void> {
    if (workspaceBusy) return;
    try {
      const picked = await bindings.api.pickFolder();
      if (!picked) return;
      await applyWorkspace(picked);
    } catch (error) {
      onToast(`Não foi possível selecionar o projeto: ${errorMessage(error)}`, 'error');
    }
  }

  async function applyWorkspace(path: string | null): Promise<void> {
    workspaceBusy = true;
    try {
      workspace = await bindings.api.setIntegrationWorkspace(path);
      summaries = await bindings.api.listAllActivations();
      onToast(
        path ? 'Projeto de destino atualizado.' : 'Projeto de destino restaurado para o padrão.',
        'success',
      );
    } catch (error) {
      onToast(`Não foi possível alterar o projeto: ${errorMessage(error)}`, 'error');
    } finally {
      workspaceBusy = false;
    }
  }

  function isAttentionState(state: ActivationState): boolean {
    return state === 'conflict' || state === 'modified' || state === 'error';
  }

  function kindRelevantForTool(summary: ToolActivationSummary, kind: ActivationStatus['kind']): boolean {
    return summary.activations.some(
      (item) => item.kind === kind && (item.available || item.state !== 'inactive'),
    );
  }

  function matchesRow(summary: ToolActivationSummary, act: ActivationStatus): boolean {
    if (agentFilter !== 'all' && act.agent !== agentFilter) return false;
    if (stateFilter === 'active') return act.state === 'active';
    if (stateFilter === 'attention') return isAttentionState(act.state);
    if (!kindRelevantForTool(summary, act.kind)) return false;
    return act.available || act.state !== 'inactive' || Boolean(act.message);
  }

  let filteredSummaries = $derived.by(() => {
    return summaries
      .map((summary) => ({
        summary,
        rows: summary.activations.filter((act) => matchesRow(summary, act)),
      }))
      .filter((entry) => entry.rows.length > 0);
  });

  let activeTotal = $derived(
    summaries.reduce(
      (sum, item) => sum + item.activations.filter((act) => act.state === 'active').length,
      0,
    ),
  );

  let attentionTotal = $derived(
    summaries.reduce(
      (sum, item) => sum + item.activations.filter((act) => isAttentionState(act.state)).length,
      0,
    ),
  );

  function requestAction(
    summary: ToolActivationSummary,
    act: ActivationStatus,
  ): void {
    const targetPath = act.targetPath || '';
    if (!summary.inCatalog) {
      confirmAction = {
        mode: 'orphan-remove',
        toolId: summary.toolId,
        toolName: summary.toolName,
        agent: act.agent,
        kind: act.kind,
        targetPath,
        entryKey: act.entryKey,
      };
    } else if (act.kind === 'mcp') {
      confirmAction = {
        mode: act.state === 'active' ? 'mcp-remove' : 'mcp-apply',
        toolId: summary.toolId,
        toolName: summary.toolName,
        agent: act.agent,
        kind: 'mcp',
        targetPath,
        entryKey: act.entryKey,
      };
    } else {
      confirmAction = {
        mode: act.state === 'active' ? 'skill-remove' : 'skill-install',
        toolId: summary.toolId,
        toolName: summary.toolName,
        agent: act.agent,
        kind: 'skill',
        targetPath,
      };
    }
    actionError = '';
  }

  function cancelConfirm(): void {
    if (actionBusy) return;
    confirmAction = null;
    actionError = '';
  }

  async function executeConfirm(): Promise<void> {
    if (!confirmAction || actionBusy) return;
    const current = confirmAction;
    actionBusy = true;
    actionError = '';
    try {
      if (current.mode === 'mcp-apply') {
        const res = await bindings.api.applyMcpConfig(current.toolId, current.agent);
        if (res.state === 'conflict') {
          onToast(res.message || 'Conflito de configuração; nada foi alterado.', 'error');
        } else {
          onToast(`MCP aplicado no ${agentLabels[current.agent]}.`, 'success');
        }
      } else if (current.mode === 'mcp-remove') {
        await bindings.api.removeMcpConfig(current.toolId, current.agent);
        onToast(`MCP removido do ${agentLabels[current.agent]}.`, 'success');
      } else if (current.mode === 'skill-install') {
        const res = await bindings.api.installSkill(current.toolId, current.agent);
        if (res.state === 'conflict') {
          onToast(res.message || 'Destino já existe; nada foi sobrescrito.', 'error');
        } else {
          onToast(`Skill instalada no ${agentLabels[current.agent]}.`, 'success');
        }
      } else if (current.mode === 'orphan-remove') {
        await bindings.api.removeOrphanIntegration({
          toolId: current.toolId,
          agent: current.agent,
          kind: current.kind,
          targetPath: current.targetPath,
        });
        onToast(
          `Integração órfã de ${current.toolId} limpa do ${agentLabels[current.agent]}.`,
          'success',
        );
      } else {
        await bindings.api.removeSkill(current.toolId, current.agent);
        onToast(`Skill removida do ${agentLabels[current.agent]}.`, 'success');
      }
      confirmAction = null;
      await loadAll();
    } catch (error) {
      actionError = errorMessage(error);
    } finally {
      actionBusy = false;
    }
  }

  function confirmTitle(action: ConfirmAction): string {
    switch (action.mode) {
      case 'mcp-apply':
        return `Aplicar MCP no ${agentLabels[action.agent]}`;
      case 'mcp-remove':
        return `Remover MCP do ${agentLabels[action.agent]}`;
      case 'skill-install':
        return `Instalar skill no ${agentLabels[action.agent]}`;
      case 'skill-remove':
        return `Remover skill do ${agentLabels[action.agent]}`;
      case 'orphan-remove':
        return `Limpar integração órfã (${agentLabels[action.agent]})`;
    }
  }
</script>

<section class="integrations-view" aria-labelledby="integrations-heading">
  <div class="section-heading">
    <div>
      <p class="eyebrow">Integrações no workspace</p>
      <h2 id="integrations-heading">Onde está ativo</h2>
      <p class="section-description">
        Veja e gerencie em um só lugar os MCPs e skills configurados em cada agente de IA.
      </p>
    </div>
    <div class="heading-right">
      <span class="summary-pill active">{activeTotal} {activeTotal === 1 ? 'ativa' : 'ativas'}</span>
      {#if attentionTotal > 0}
        <span class="summary-pill attention">
          {attentionTotal} com atenção
        </span>
      {/if}
      <button class="button secondary" type="button" onclick={() => void loadAll()} disabled={loading}>
        <RefreshCw size={14} class={loading ? 'spin' : ''} aria-hidden="true" />
        Atualizar
      </button>
    </div>
  </div>

  {#if workspace}
    <div class="workspace-bar" aria-label="Projeto de destino das integrações">
      <div class="workspace-info">
        <span class="workspace-label">
          Projeto de destino
          {#if workspace.isCustom}
            <span class="ws-badge custom">Personalizado</span>
          {:else}
            <span class="ws-badge">Padrão</span>
          {/if}
          {#if !workspace.exists}
            <span class="ws-badge warn">Pasta ausente</span>
          {/if}
        </span>
        <code class="workspace-path" title={workspace.current}>{workspace.current}</code>
      </div>
      <div class="workspace-actions">
        {#if workspace.recent.length > 0}
          <select
            class="workspace-select"
            aria-label="Projetos recentes"
            disabled={workspaceBusy}
            value={workspace.recent.includes(workspace.current) ? workspace.current : ''}
            onchange={(event) => {
              const val = event.currentTarget.value;
              if (val) void applyWorkspace(val);
            }}
          >
            <option value="">Projetos recentes…</option>
            {#each workspace.recent as recentPath (recentPath)}
              <option value={recentPath}>{recentPath}</option>
            {/each}
          </select>
        {/if}
        <button
          class="button secondary small"
          type="button"
          disabled={workspaceBusy}
          onclick={() => void pickWorkspace()}
        >
          <FolderOpen size={13} aria-hidden="true" /> Trocar projeto…
        </button>
        {#if workspace.isCustom}
          <button
            class="button secondary small"
            type="button"
            disabled={workspaceBusy}
            onclick={() => void applyWorkspace(null)}
          >
            <RotateCcw size={13} aria-hidden="true" /> Usar padrão
          </button>
        {/if}
      </div>
    </div>
  {/if}

  <div class="filters-bar">
    <div class="filter-group" role="group" aria-label="Filtrar por agente">
      <span class="filter-label">Agente</span>
      <button
        type="button"
        class="chip"
        aria-pressed={agentFilter === 'all'}
        onclick={() => (agentFilter = 'all')}
      >
        Todos
      </button>
      {#each agentValues as agent (agent)}
        <button
          type="button"
          class="chip"
          aria-pressed={agentFilter === agent}
          onclick={() => (agentFilter = agent)}
        >
          {agentLabels[agent]}
        </button>
      {/each}
    </div>

    <div class="filter-group" role="group" aria-label="Filtrar por estado">
      <span class="filter-label">Estado</span>
      <button
        type="button"
        class="chip"
        aria-pressed={stateFilter === 'all'}
        onclick={() => (stateFilter = 'all')}
      >
        Todas
      </button>
      <button
        type="button"
        class="chip"
        aria-pressed={stateFilter === 'active'}
        onclick={() => (stateFilter = 'active')}
      >
        Ativas
      </button>
      <button
        type="button"
        class="chip"
        aria-pressed={stateFilter === 'attention'}
        onclick={() => (stateFilter = 'attention')}
      >
        Com atenção
      </button>
    </div>
  </div>

  {#if loading}
    <div class="state-box" role="status">
      <LoaderCircle size={20} class="spin" aria-hidden="true" />
      <span>Verificando integrações…</span>
    </div>
  {:else if loadError}
    <div class="state-box error" role="alert">
      <TriangleAlert size={20} aria-hidden="true" />
      <strong>Não foi possível carregar as integrações</strong>
      <p>{loadError}</p>
      <button class="button secondary" type="button" onclick={() => void loadAll()}>Tentar novamente</button>
    </div>
  {:else if filteredSummaries.length === 0}
    <div class="state-box">
      <Plug size={22} aria-hidden="true" />
      <strong>Nenhuma integração correspondente</strong>
      <p>
        {#if summaries.length === 0}
          Nenhuma ferramenta no catálogo declara configurações MCP ou skills no momento.
        {:else}
          Nenhuma integração corresponde aos filtros selecionados.
        {/if}
      </p>
    </div>
  {:else}
    <div class="tool-list">
      {#each filteredSummaries as { summary, rows } (summary.toolId)}
        <article class="tool-card">
          <header class="tool-head">
            <div class="tool-copy">
              <div class="tool-title-row">
                <h3>{summary.toolName}</h3>
                <span class="type-pill">{toolTypeLabels[summary.type]}</span>
                {#if !summary.inCatalog}
                  <span class="orphan-pill">Fora do catálogo</span>
                {/if}
              </div>
              <code class="tool-id">{summary.toolId}</code>
            </div>
            {#if summary.inCatalog}
              <button
                class="button secondary small"
                type="button"
                onclick={() => onOpenTool(summary.toolId)}
              >
                <ExternalLink size={13} aria-hidden="true" /> Abrir ferramenta
              </button>
            {/if}
          </header>

          <div class="rows">
            {#each rows as act (`${summary.toolId}:${act.agent}:${act.kind}`)}
              <div class="act-row" data-state={act.state}>
                <div class="act-info">
                  <div class="act-badges">
                    <strong>{agentLabels[act.agent]}</strong>
                    <span class="kind-pill">{act.kind === 'mcp' ? 'MCP' : 'Skill'}</span>
                    <span class="state-pill" data-state={act.state}>
                      <i></i>{activationStateLabels[act.state]}
                    </span>
                  </div>
                  {#if act.targetPath}
                    <code class="act-path">{act.targetPath}</code>
                  {/if}
                  {#if act.message}
                    <p class="act-message">{act.message}</p>
                  {/if}
                </div>

                <div class="act-actions">
                  {#if !summary.inCatalog && act.targetPath}
                    <button
                      class="button secondary small"
                      type="button"
                      disabled={actionBusy}
                      onclick={() => requestAction(summary, act)}
                    >
                      <Trash2 size={13} aria-hidden="true" /> Limpar órfão
                    </button>
                  {:else if !act.available && act.state === 'inactive'}
                    <span class="unavailable-label">Indisponível</span>
                  {:else if act.state === 'active'}
                    <button
                      class="button secondary small"
                      type="button"
                      disabled={actionBusy}
                      onclick={() => requestAction(summary, act)}
                    >
                      <Trash2 size={13} aria-hidden="true" /> Remover
                    </button>
                  {:else if act.state === 'inactive' && act.available && summary.inCatalog}
                    <button
                      class="button primary small"
                      type="button"
                      disabled={actionBusy}
                      onclick={() => requestAction(summary, act)}
                    >
                      {#if act.kind === 'skill'}
                        <Link2 size={13} aria-hidden="true" /> Instalar (link)
                      {:else}
                        <Plug size={13} aria-hidden="true" /> Aplicar
                      {/if}
                    </button>
                  {/if}
                </div>
              </div>
            {/each}
          </div>
        </article>
      {/each}
    </div>
  {/if}
</section>

{#if confirmAction}
  <ModalFrame title={confirmTitle(confirmAction)} closeDisabled={actionBusy} onClose={cancelConfirm}>
    <div class="confirm-modal">
      <p class="confirm-lead">
        Ferramenta: <strong>{confirmAction.toolName}</strong> (<code>{confirmAction.toolId}</code>)
      </p>
      {#if confirmAction.targetPath}
        <div class="confirm-info"><span>Destino</span><code>{confirmAction.targetPath}</code></div>
      {/if}
      {#if confirmAction.entryKey}
        <div class="confirm-info"><span>Chave</span><code>{confirmAction.entryKey}</code></div>
      {/if}
      <p class="confirm-note">
        {#if confirmAction.mode === 'mcp-apply'}
          A entrada MCP será mesclada preservando comentários e chaves existentes.
        {:else if confirmAction.mode === 'mcp-remove' || confirmAction.mode === 'skill-remove'}
          Apenas a entrada registrada pelo JysNexus será removida.
        {:else if confirmAction.mode === 'orphan-remove'}
          O JysNexus validará o ledger antes de remover a entrada ou link órfão. Se o destino foi modificado manualmente, nada será alterado.
        {:else}
          Se já existir uma entrada no destino, nada será sobrescrito.
        {/if}
      </p>
      {#if actionError}
        <p class="form-error" role="alert">{actionError}</p>
      {/if}
      <footer class="form-actions">
        <button class="button secondary" type="button" onclick={cancelConfirm} disabled={actionBusy}>
          Cancelar
        </button>
        <button class="button primary" type="button" onclick={() => void executeConfirm()} disabled={actionBusy}>
          {#if actionBusy}Aguarde…{:else}Confirmar{/if}
        </button>
      </footer>
    </div>
  </ModalFrame>
{/if}

<style>
  .integrations-view {
    width: min(100%, 1260px);
    margin: 0 auto;
    padding: clamp(22px, 3vw, 34px) clamp(18px, 3.5vw, 40px) 52px;
  }

  .section-heading {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 18px;
    margin-bottom: 18px;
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
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    flex: 0 0 auto;
  }

  .summary-pill {
    padding: 5px 11px;
    border-radius: var(--radius-full);
    font-size: 12px;
    font-weight: 600;
  }

  .summary-pill.active {
    background: var(--color-success-soft);
    color: var(--color-success);
  }

  .summary-pill.attention {
    background: var(--color-warning-soft);
    color: var(--color-warning);
  }

  .workspace-bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 12px;
    padding: 11px 14px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-bg-elevated);
  }

  .workspace-info {
    display: grid;
    gap: 3px;
    min-width: 0;
    flex: 1;
  }

  .workspace-label {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    color: var(--color-text-muted);
    font-size: 11px;
    font-weight: 600;
  }

  .ws-badge {
    padding: 1px 7px;
    border-radius: var(--radius-full);
    background: var(--color-surface-2);
    color: var(--color-text-muted);
    font-size: 10px;
    font-weight: 600;
  }

  .ws-badge.custom {
    background: var(--color-accent-soft);
    color: var(--color-accent-hover);
  }

  .ws-badge.warn {
    background: var(--color-warning-soft);
    color: var(--color-warning);
  }

  .workspace-path {
    color: var(--color-text);
    font: 12px var(--font-mono);
    overflow-wrap: anywhere;
  }

  .workspace-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .workspace-select {
    max-width: 240px;
    min-height: 31px;
    padding: 0 8px;
    border: 1px solid var(--color-border);
    border-radius: 7px;
    background: var(--color-surface);
    color: var(--color-text);
    font-size: 11px;
  }

  .filters-bar {
    display: grid;
    gap: 10px;
    margin-bottom: 18px;
    padding: 12px 14px;
    border: 1px solid var(--color-border);
    border-radius: 12px;
    background: rgba(23, 26, 34, 0.55);
  }

  .filter-group {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }

  .filter-label {
    margin-right: 4px;
    color: var(--color-text-muted);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  .chip {
    min-height: 30px;
    padding: 0 11px;
    border: 1px solid transparent;
    border-radius: var(--radius-full);
    background: rgba(30, 34, 48, 0.72);
    color: var(--color-text-muted);
    font-size: 12px;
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

  .tool-list {
    display: grid;
    gap: 14px;
  }

  .tool-card {
    display: grid;
    gap: 12px;
    padding: 16px 18px;
    border: 1px solid var(--color-border);
    border-radius: 13px;
    background: var(--color-surface);
  }

  .tool-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .tool-copy {
    display: grid;
    gap: 3px;
  }

  .tool-title-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .tool-title-row h3 {
    font-size: 15px;
    font-weight: 600;
  }

  .tool-id {
    color: var(--color-text-muted);
    font: 11px var(--font-mono);
  }

  .type-pill,
  .orphan-pill,
  .kind-pill {
    padding: 2px 8px;
    border-radius: var(--radius-full);
    font-size: 11px;
    font-weight: 600;
  }

  .type-pill {
    background: var(--color-surface-2);
    color: var(--color-text-muted);
  }

  .orphan-pill {
    background: var(--color-warning-soft);
    color: var(--color-warning);
  }

  .kind-pill {
    background: var(--color-surface-2);
    color: var(--color-text-muted);
  }

  .rows {
    display: grid;
    gap: 8px;
  }

  .act-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 11px 13px;
    border-radius: 10px;
    background: var(--color-bg-elevated);
  }

  .act-info {
    display: grid;
    gap: 4px;
    min-width: 0;
  }

  .act-badges {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 7px;
    font-size: 13px;
  }

  .act-path {
    color: var(--color-text-muted);
    font: 11px var(--font-mono);
    overflow-wrap: anywhere;
  }

  .act-message {
    color: var(--color-text-muted);
    font-size: 12px;
  }

  .act-row[data-state='conflict'] .act-message,
  .act-row[data-state='error'] .act-message {
    color: var(--color-danger);
  }

  .act-row[data-state='modified'] .act-message {
    color: var(--color-warning);
  }

  .state-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 2px 9px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-full);
    color: var(--color-text-muted);
    font-size: 11px;
  }

  .state-pill i {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--color-text-muted);
  }

  .state-pill[data-state='active'] {
    border-color: rgba(52, 211, 153, 0.32);
    color: var(--color-success);
  }

  .state-pill[data-state='active'] i {
    background: var(--color-success);
  }

  .state-pill[data-state='conflict'],
  .state-pill[data-state='error'] {
    border-color: rgba(248, 113, 113, 0.32);
    color: var(--color-danger);
  }

  .state-pill[data-state='conflict'] i,
  .state-pill[data-state='error'] i {
    background: var(--color-danger);
  }

  .state-pill[data-state='modified'] {
    border-color: rgba(251, 191, 36, 0.32);
    color: var(--color-warning);
  }

  .state-pill[data-state='modified'] i {
    background: var(--color-warning);
  }

  .unavailable-label {
    color: var(--color-text-muted);
    font-size: 12px;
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

  .confirm-modal {
    display: grid;
    gap: 12px;
    padding: 20px 24px 24px;
  }

  .confirm-lead {
    color: var(--color-text-muted);
    font-size: 13px;
  }

  .confirm-lead strong {
    color: var(--color-text);
  }

  .confirm-lead code {
    font: 11px var(--font-mono);
  }

  .confirm-info {
    display: grid;
    grid-template-columns: 100px minmax(0, 1fr);
    gap: 10px;
    padding: 8px 0;
    border-bottom: 1px solid var(--color-border);
    color: var(--color-text-muted);
    font-size: 12px;
  }

  .confirm-info code {
    color: var(--color-text);
    font: 11px var(--font-mono);
    overflow-wrap: anywhere;
  }

  .confirm-note {
    color: var(--color-text-muted);
    font-size: 12px;
    line-height: 1.5;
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
    margin-top: 6px;
  }

  .button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-height: 36px;
    padding: 0 12px;
    border: 1px solid var(--color-border);
    border-radius: 9px;
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
  }

  .button.small {
    min-height: 32px;
    padding: 0 10px;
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
    .integrations-view {
      padding: 20px 16px 36px;
    }

    .section-heading {
      flex-direction: column;
    }
  }
</style>
