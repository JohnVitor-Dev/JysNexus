<script lang="ts">
  import { onMount } from 'svelte';
  import { CheckCircle2, FileText, FolderOpen, FolderSearch, Info, LoaderCircle, TriangleAlert } from 'lucide-svelte';
  import {
    errorMessage,
    type AddToolInput,
    type FolderInspection,
    type Tool,
    type ToolActions,
    type ToolCard,
    type ToolStatus,
    type ToolType,
    type UserType,
  } from '../lib/api';
  import type { AppBindings } from '../lib/bindings';
  import {
    formatArgv,
    parseCommandInput,
    toolStatusLabels,
    toolStatusValues,
    toolTypeLabels,
    toolTypeValues,
    trapFocus,
  } from '../lib/presentation';
  import ModalFrame from './ModalFrame.svelte';

  let {
    bindings,
    editingTool = null,
    onClose,
    onSaved,
  }: {
    bindings: AppBindings;
    editingTool?: Tool | null;
    onClose: () => void;
    onSaved: (tool: Tool) => void;
  } = $props();

  const isEditing = $derived(Boolean(editingTool));

  let folderPath = $state('');
  let inspecting = $state(false);
  let inspection = $state<FolderInspection | null>(null);
  let inspectError = $state('');
  let useInternalManifest = $state(false);

  let id = $state('');
  let name = $state('');
  let type = $state<ToolType>('other');
  let description = $state('');
  let version = $state('');
  let status = $state<ToolStatus>('development');
  let category = $state('');
  let tagsText = $state('');
  let users = $state<UserType[]>(['human']);
  let link = $state('');
  let notes = $state('');

  // Ações opcionais
  let openLabel = $state('');
  let openPath = $state('');
  let openCommand = $state('');
  let openCwd = $state('');
  let runLabel = $state('');
  let runCommand = $state('');
  let runCwd = $state('');
  let installLabel = $state('');
  let installInstructions = $state('');
  let installCommand = $state('');
  let installCwd = $state('');
  let mcpServerName = $state('');
  let mcpInstructions = $state('');
  let mcpConfigText = $state('');
  let skillEntry = $state('');
  let skillInstructions = $state('');

  let busy = $state(false);
  let error = $state('');
  let dialog = $state<HTMLElement | null>(null);

  let idValid = $derived(
    id.trim().length >= 2 &&
      id.trim().length <= 64 &&
      /^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(id.trim()),
  );
  let canSubmit = $derived(
    (isEditing || folderPath.trim().length > 0) &&
      idValid &&
      name.trim().length > 0 &&
      !busy &&
      !inspecting,
  );

  onMount(() => {
    if (editingTool) {
      folderPath = editingTool.dir;
      applyCardToForm(editingTool.card);
    }
    dialog?.focus();
  });

  function applyCardToForm(card: ToolCard): void {
    id = card.id ?? '';
    name = card.name ?? '';
    type = card.type ?? 'other';
    description = card.description ?? '';
    version = card.version ?? '';
    status = card.status ?? 'development';
    category = card.category ?? '';
    tagsText = (card.tags ?? []).join(', ');
    users = card.users && card.users.length ? [...card.users] : [];
    link = card.link ?? '';
    notes = card.notes ?? '';

    const actions = card.actions ?? {};
    openLabel = actions.open?.label ?? '';
    openPath = actions.open?.path ?? '';
    openCommand = actions.open?.command?.length ? formatArgv(actions.open.command) : '';
    openCwd = actions.open?.cwd ?? '';

    runLabel = actions.run?.label ?? '';
    runCommand = actions.run?.command?.length ? formatArgv(actions.run.command) : '';
    runCwd = actions.run?.cwd ?? '';

    installLabel = actions.install?.label ?? '';
    installInstructions = actions.install?.instructions ?? '';
    installCommand = actions.install?.command?.length ? formatArgv(actions.install.command) : '';
    installCwd = actions.install?.cwd ?? '';

    mcpServerName = actions.mcp?.serverName ?? '';
    mcpInstructions = actions.mcp?.instructions ?? '';
    mcpConfigText = actions.mcp?.config ? JSON.stringify(actions.mcp.config, null, 2) : '';

    skillEntry = actions.skill?.entry ?? '';
    skillInstructions = actions.skill?.instructions ?? '';
  }

  async function pickFolder(): Promise<void> {
    inspectError = '';
    error = '';
    try {
      const selected = await bindings.api.pickFolder();
      if (selected) {
        folderPath = selected;
        await inspect(selected);
      }
    } catch (cause) {
      inspectError = errorMessage(cause);
    }
  }

  async function inspect(targetPath = folderPath): Promise<void> {
    const clean = targetPath.trim();
    if (!clean) {
      inspectError = 'Informe ou escolha o caminho de uma pasta.';
      return;
    }
    inspecting = true;
    inspectError = '';
    error = '';
    try {
      const result = await bindings.api.inspectFolder(clean);
      inspection = result;
      useInternalManifest = Boolean(result.hasManifest && !result.manifestError);
      applyCardToForm(result.suggestedCard);
    } catch (cause) {
      inspection = null;
      inspectError = errorMessage(cause);
    } finally {
      inspecting = false;
    }
  }

  function toggleUser(user: UserType, checked: boolean): void {
    users = checked ? [...new Set([...users, user])] : users.filter((item) => item !== user);
  }

  function buildActions(): { actions?: ToolActions; validationError?: string } {
    const actions: ToolActions = {};
    const openCmd = parseCommandInput(openCommand);
    if (openPath.trim() || openCmd.length) {
      actions.open = {
        label: openLabel.trim() || null,
        path: openPath.trim() || null,
        command: openCmd.length ? openCmd : null,
        cwd: openCwd.trim() || null,
      };
    }

    const runCmd = parseCommandInput(runCommand);
    if (runCmd.length) {
      actions.run = {
        label: runLabel.trim() || null,
        command: runCmd,
        cwd: runCwd.trim() || null,
      };
    }

    const installCmd = parseCommandInput(installCommand);
    if (installInstructions.trim() || installCmd.length) {
      actions.install = {
        label: installLabel.trim() || null,
        instructions: installInstructions.trim() || null,
        command: installCmd.length ? installCmd : null,
        cwd: installCwd.trim() || null,
      };
    }

    let parsedMcpConfig: Record<string, unknown> | null = null;
    if (mcpConfigText.trim()) {
      try {
        const parsed = JSON.parse(mcpConfigText);
        if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) {
          return { validationError: 'Configuração MCP deve ser um objeto JSON válido.' };
        }
        parsedMcpConfig = parsed as Record<string, unknown>;
      } catch {
        return { validationError: 'Configuração MCP contém JSON inválido.' };
      }
    }
    if (parsedMcpConfig || mcpInstructions.trim()) {
      actions.mcp = {
        serverName: mcpServerName.trim() || null,
        instructions: mcpInstructions.trim() || null,
        config: parsedMcpConfig,
      };
    }

    if (skillEntry.trim() || skillInstructions.trim()) {
      actions.skill = {
        entry: skillEntry.trim() || null,
        instructions: skillInstructions.trim() || null,
      };
    }

    return Object.keys(actions).length ? { actions } : {};
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!canSubmit) return;
    error = '';

    const { actions, validationError } = buildActions();
    if (validationError) {
      error = validationError;
      return;
    }

    const tags = tagsText
      .split(/[,\n]/)
      .map((item) => item.trim())
      .filter(Boolean);

    const card: ToolCard = {
      schemaVersion: 2,
      id: id.trim(),
      name: name.trim(),
      type,
      description: description.trim() || null,
      version: version.trim() || null,
      status,
      category: category.trim() || null,
      tags: tags.length ? [...tags] : null,
      users: users.length ? [...users] : null,
      link: link.trim() || null,
      notes: notes.trim() || null,
      actions: actions ?? null,
    };

    busy = true;
    try {
      let saved: Tool;
      if (editingTool) {
        saved = await bindings.api.updateToolCard(editingTool.id, card);
      } else {
        const input: AddToolInput = {
          path: folderPath.trim(),
          card,
          useInternalManifest,
        };
        saved = await bindings.api.addTool(input);
      }
      onSaved(saved);
    } catch (cause) {
      error = errorMessage(cause);
    } finally {
      busy = false;
    }
  }

  function handleKeydown(event: KeyboardEvent): void {
    trapFocus(event, dialog);
    if (event.key === 'Escape' && !busy) onClose();
  }
</script>

<div role="presentation" onkeydown={handleKeydown}>
  <ModalFrame title={isEditing ? `Editar ficha · ${editingTool?.name}` : 'Adicionar ferramenta'} onClose={onClose}>
    <form bind:this={dialog} class="form" onsubmit={submit} tabindex="-1">
      {#if !isEditing}
        <p class="form-intro">
          Aponte qualquer pasta do computador para catalogar no JysNexus. O Nexus nunca exige nem cria arquivos dentro da pasta da ferramenta.
        </p>

        <div class="folder-picker">
          <label class="field folder-field">
            <span>Pasta da ferramenta</span>
            <div class="folder-row">
              <input
                type="text"
                bind:value={folderPath}
                aria-label="Caminho da pasta"
                placeholder="C:/projetos/minha-ferramenta ou /home/usuario/ferramenta"
              />
              <button class="button secondary" type="button" onclick={pickFolder} disabled={inspecting || busy}>
                <FolderOpen size={15} aria-hidden="true" /> Escolher pasta
              </button>
              <button class="button secondary" type="button" onclick={() => void inspect()} disabled={inspecting || busy || !folderPath.trim()}>
                {#if inspecting}<LoaderCircle size={15} class="spin" />{:else}<FolderSearch size={15} aria-hidden="true" />{/if} Ler pasta
              </button>
            </div>
          </label>

          {#if inspectError}
            <p class="form-error" role="alert">{inspectError}</p>
          {/if}

          {#if inspection}
            <div class="inspection-card" data-has-manifest={inspection.hasManifest}>
              <div class="inspection-badges">
                {#if !inspection.exists}
                  <span class="pill warning"><TriangleAlert size={13} /> Pasta não encontrada no disco</span>
                {:else if inspection.hasManifest && !inspection.manifestError}
                  <span class="pill success"><CheckCircle2 size={13} /> jys.json encontrado</span>
                {:else if inspection.manifestError}
                  <span class="pill warning"><TriangleAlert size={13} /> jys.json com erro</span>
                {:else}
                  <span class="pill info"><Info size={13} /> Sem jys.json</span>
                {/if}
                {#if inspection.hasReadme}<span class="pill"><FileText size={12} /> README.md</span>{/if}
                {#if inspection.hasSkillMd}<span class="pill"><FileText size={12} /> SKILL.md</span>{/if}
              </div>
              {#if inspection.manifestError}
                <p class="inspection-note warning-text">{inspection.manifestError}</p>
              {:else if inspection.hasManifest}
                <label class="checkbox-inline">
                  <input type="checkbox" bind:checked={useInternalManifest} />
                  <span>Usar a ficha <code>jys.json</code> da pasta (atualizada automaticamente ao reescanear)</span>
                </label>
              {:else}
                <p class="inspection-note">
                  A ficha será salva no catálogo do JysNexus sem alterar nada na pasta da ferramenta.
                </p>
              {/if}
            </div>
          {/if}
        </div>
      {:else}
        <p class="form-intro">
          Edite os dados salvos no catálogo do JysNexus. Nenhum arquivo dentro de <code>{editingTool?.dir}</code> será modificado.
        </p>
      {/if}

      <div class="form-row">
        <label class="field">
          <span>Id da ferramenta *</span>
          <input
            bind:value={id}
            aria-label="Id da ferramenta"
            placeholder="minha-ferramenta"
            minlength="2"
            maxlength="64"
            disabled={isEditing}
            aria-invalid={id.length > 0 && !idValid}
          />
          <small class={id.length > 0 && !idValid ? 'error-text' : ''}>
            2–64 caracteres em kebab-case (ex.: meu-script).
          </small>
        </label>
        <label class="field">
          <span>Nome *</span>
          <input bind:value={name} aria-label="Nome" maxlength="100" placeholder="Minha ferramenta" />
        </label>
      </div>

      <div class="form-row">
        <label class="field">
          <span>Tipo *</span>
          <select bind:value={type} aria-label="Tipo">
            {#each toolTypeValues as value (value)}
              <option value={value}>{toolTypeLabels[value]}</option>
            {/each}
          </select>
        </label>
        <label class="field">
          <span>Status</span>
          <select bind:value={status} aria-label="Status">
            {#each toolStatusValues as value (value)}
              <option value={value}>{toolStatusLabels[value]}</option>
            {/each}
          </select>
        </label>
      </div>

      <label class="field">
        <span>Descrição (opcional)</span>
        <textarea bind:value={description} aria-label="Descrição" maxlength="500" rows="2" placeholder="O que esta ferramenta faz?"></textarea>
      </label>

      <div class="form-row">
        <label class="field">
          <span>Versão (opcional)</span>
          <input bind:value={version} aria-label="Versão" maxlength="64" placeholder="0.1.0 ou 2026.1" />
        </label>
        <label class="field">
          <span>Categoria (opcional)</span>
          <input bind:value={category} aria-label="Categoria" maxlength="64" placeholder="produtividade" />
        </label>
      </div>

      <div class="form-row">
        <label class="field">
          <span>Tags (opcional, separadas por vírgula)</span>
          <input bind:value={tagsText} aria-label="Tags" placeholder="python, cli, automacao" />
        </label>
        <label class="field">
          <span>Link (opcional)</span>
          <input bind:value={link} aria-label="Link" maxlength="512" placeholder="https://github.com/..." />
        </label>
      </div>

      <fieldset class="user-options">
        <legend>Usuários (opcional)</legend>
        <label><input type="checkbox" checked={users.includes('human')} onchange={(event) => toggleUser('human', event.currentTarget.checked)} /> Humano</label>
        <label><input type="checkbox" checked={users.includes('agent')} onchange={(event) => toggleUser('agent', event.currentTarget.checked)} /> Agente</label>
      </fieldset>

      <label class="field">
        <span>Notas em Markdown (opcional)</span>
        <textarea bind:value={notes} aria-label="Notas" rows="2" placeholder="Requisitos, flags ou observações livres."></textarea>
      </label>

      <details class="actions-details">
        <summary>Ações opcionais (abrir, rodar, instalar, MCP, skill)</summary>
        <div class="actions-body">
          <p class="muted">Preencha apenas o que fizer sentido. Ações vazias não exibem botão na tela da ferramenta.</p>

          <fieldset class="action-group">
            <legend>Abrir (actions.open)</legend>
            <div class="form-row">
              <label class="field">
                <span>Rótulo do botão</span>
                <input bind:value={openLabel} placeholder="Abrir" />
              </label>
              <label class="field">
                <span>Arquivo, pasta ou URL</span>
                <input bind:value={openPath} placeholder="ui/index.html ou https://..." />
              </label>
            </div>
            <div class="form-row">
              <label class="field">
                <span>Ou comando (argv)</span>
                <input bind:value={openCommand} placeholder='meu-app --flag ou ["meu-app"]' />
              </label>
              <label class="field">
                <span>Diretório de trabalho (cwd)</span>
                <input bind:value={openCwd} placeholder="." />
              </label>
            </div>
          </fieldset>

          <fieldset class="action-group">
            <legend>Rodar (actions.run)</legend>
            <div class="form-row">
              <label class="field">
                <span>Rótulo do botão</span>
                <input bind:value={runLabel} placeholder="Rodar" />
              </label>
              <label class="field">
                <span>Diretório de trabalho (cwd)</span>
                <input bind:value={runCwd} placeholder="." />
              </label>
            </div>
            <label class="field">
              <span>Comando (argv, sem shell)</span>
              <input bind:value={runCommand} aria-label="Comando para rodar" placeholder='python main.py ou ["python", "main.py"]' />
            </label>
          </fieldset>

          <fieldset class="action-group">
            <legend>Instalar (actions.install)</legend>
            <div class="form-row">
              <label class="field">
                <span>Rótulo do botão</span>
                <input bind:value={installLabel} placeholder="Instalar" />
              </label>
              <label class="field">
                <span>Comando de instalação (argv)</span>
                <input bind:value={installCommand} placeholder="pip install -r requirements.txt" />
              </label>
            </div>
            <label class="field">
              <span>Instruções de instalação (Markdown)</span>
              <textarea bind:value={installInstructions} rows="2" placeholder="Passos manuais ou requisitos."></textarea>
            </label>
          </fieldset>

          <fieldset class="action-group">
            <legend>MCP (actions.mcp)</legend>
            <div class="form-row">
              <label class="field">
                <span>Nome do servidor (serverName)</span>
                <input bind:value={mcpServerName} placeholder={id || 'meu-mcp'} />
              </label>
              <label class="field">
                <span>Instruções MCP</span>
                <input bind:value={mcpInstructions} placeholder="Instruções breves em Markdown" />
              </label>
            </div>
            <label class="field">
              <span>Trecho JSON de configuração (config)</span>
              <textarea bind:value={mcpConfigText} rows="3" placeholder={'{"command": "python", "args": ["server.py"]}'}></textarea>
            </label>
          </fieldset>

          <fieldset class="action-group">
            <legend>Skill (actions.skill)</legend>
            <div class="form-row">
              <label class="field">
                <span>Arquivo principal (entry)</span>
                <input bind:value={skillEntry} placeholder="SKILL.md" />
              </label>
              <label class="field">
                <span>Instruções da skill</span>
                <input bind:value={skillInstructions} placeholder="Como instalar ou usar a skill" />
              </label>
            </div>
          </fieldset>
        </div>
      </details>

      {#if error}<p class="form-error" role="alert">{error}</p>{/if}

      <footer class="form-actions">
        <button type="button" class="button secondary" onclick={onClose} disabled={busy}>Cancelar</button>
        <button type="submit" class="button primary" disabled={!canSubmit}>
          {#if busy}<LoaderCircle size={14} class="spin" /> Salvando…{:else if isEditing}Salvar ficha{:else}Adicionar ao catálogo{/if}
        </button>
      </footer>
    </form>
  </ModalFrame>
</div>

<style>
  .form { padding: 19px 22px 22px; }
  .form-intro { margin-bottom: 16px; color: var(--color-text-muted); font-size: 12px; line-height: 1.55; }
  .form-intro code, .checkbox-inline code { padding: 1px 4px; border-radius: 4px; background: var(--color-surface-2); font: 11px var(--font-mono); }
  .folder-picker { margin-bottom: 16px; padding: 12px 14px; border: 1px solid var(--color-border); border-radius: var(--radius-md); background: var(--color-surface); }
  .folder-field { margin-bottom: 0 !important; }
  .folder-row { display: flex; flex-wrap: wrap; gap: 8px; }
  .folder-row input { flex: 1; min-width: 180px; }
  .inspection-card { margin-top: 11px; padding: 10px 12px; border: 1px solid var(--color-border); border-radius: 8px; background: var(--color-bg-elevated); display: grid; gap: 8px; }
  .inspection-badges { display: flex; flex-wrap: wrap; gap: 6px; }
  .pill { display: inline-flex; align-items: center; gap: 5px; padding: 3px 8px; border-radius: var(--radius-full); background: var(--color-surface-2); color: var(--color-text-muted); font-size: 10px; font-weight: 600; }
  .pill.success { background: var(--color-success-soft); color: var(--color-success); }
  .pill.warning { background: var(--color-warning-soft); color: var(--color-warning); }
  .pill.info { background: var(--color-info-soft); color: var(--color-info); }
  .inspection-note { color: var(--color-text-muted); font-size: 11px; line-height: 1.5; }
  .warning-text { color: var(--color-warning); }
  .checkbox-inline { display: inline-flex; align-items: center; gap: 8px; color: var(--color-text-muted); font-size: 11px; }
  .checkbox-inline input { accent-color: var(--color-accent); }
  .form-row { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
  .field { display: grid; gap: 6px; margin-bottom: 12px; }
  .field > span, legend { color: var(--color-text); font-size: 12px; font-weight: 600; }
  input:not([type='checkbox']), select, textarea { width: 100%; min-height: 36px; padding: 7px 10px; border: 1px solid var(--color-border); border-radius: 7px; background: var(--color-surface); color: var(--color-text); font-size: 12px; }
  input:disabled { opacity: .6; cursor: not-allowed; }
  textarea { resize: vertical; font-family: inherit; }
  .field small { color: var(--color-text-faint); font-size: 10px; font-weight: 400; }
  .error-text { color: var(--color-danger) !important; }
  .user-options { display: flex; gap: 18px; margin: 0 0 13px; padding: 0; border: 0; }
  .user-options legend { margin-bottom: 7px; }
  .user-options label { display: inline-flex; align-items: center; gap: 7px; color: var(--color-text-muted); font-size: 12px; }
  .user-options input { accent-color: var(--color-accent); }
  .actions-details { margin-top: 8px; border: 1px solid var(--color-border); border-radius: var(--radius-md); background: var(--color-surface); }
  .actions-details summary { padding: 11px 13px; cursor: pointer; color: var(--color-text); font-size: 12px; font-weight: 600; }
  .actions-body { display: grid; gap: 12px; padding: 0 13px 13px; border-top: 1px solid var(--color-border); }
  .actions-body .muted { margin-top: 10px; color: var(--color-text-muted); font-size: 11px; }
  .action-group { margin: 0; padding: 11px 12px 2px; border: 1px solid var(--color-border); border-radius: 8px; background: var(--color-bg-elevated); }
  .action-group legend { padding: 0 6px; color: var(--color-accent-hover); font-size: 11px; }
  .form-error { margin-top: 10px; padding: 9px 10px; border: 1px solid rgba(248,113,113,.25); border-radius: 7px; background: var(--color-danger-soft); color: var(--color-danger); font-size: 12px; }
  .form-actions { display: flex; justify-content: flex-end; gap: 9px; margin-top: 18px; }
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 6px; min-height: 36px; padding: 0 13px; border: 1px solid var(--color-border); border-radius: 7px; font-size: 12px; font-weight: 600; white-space: nowrap; }
  .button:disabled { cursor: not-allowed; opacity: .5; }
  .secondary { background: var(--color-surface-2); color: var(--color-text); }
  .primary { border-color: var(--color-accent); background: var(--color-accent); color: white; }
  :global(.spin) { animation: spin .8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  @media(max-width: 560px) { .form-row { grid-template-columns: 1fr; gap: 0; } }
</style>
