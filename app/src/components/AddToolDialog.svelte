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
    normalizeText,
    parseCommandInput,
    toolStatusLabels,
    toolStatusValues,
    toolTypeLabels,
    toolTypeValues,
  } from '../lib/presentation';
  import ModalFrame from './ModalFrame.svelte';

  let {
    bindings,
    editingTool = null,
    initialFolderPath = null,
    onClose,
    onSaved,
    onOpenBatchImport,
  }: {
    bindings: AppBindings;
    editingTool?: Tool | null;
    initialFolderPath?: string | null;
    onClose: () => void;
    onSaved: (tool: Tool) => void;
    onOpenBatchImport?: () => void;
  } = $props();

  const isEditing = $derived(Boolean(editingTool));

  let folderPath = $state('');
  let inspecting = $state(false);
  let inspection = $state<FolderInspection | null>(null);
  let inspectError = $state('');
  let useInternalManifest = $state(false);

  let id = $state('');
  let idTouched = $state(false);
  let name = $state('');
  let type = $state<ToolType>('other');
  let description = $state('');
  let version = $state('');
  let status = $state<ToolStatus>('development');
  let tagsText = $state('');
  let users = $state<UserType[]>(['human']);
  let link = $state('');
  let notes = $state('');

  let detailsOpen = $state(false);
  let actionsOpen = $state(false);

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
  let mcpConfigError = $state('');
  let inspectSeq = 0;

  function slugify(value: string): string {
    return normalizeText(value)
      .replace(/[^a-z0-9]+/g, '-')
      .replace(/^-+|-+$/g, '')
      .slice(0, 64)
      .replace(/-+$/, '');
  }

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
      idTouched = true;
      applyCardToForm(editingTool.card);
    } else if (initialFolderPath?.trim()) {
      folderPath = initialFolderPath.trim();
      void inspect(folderPath);
    }
  });

  function applyCardToForm(card: ToolCard): void {
    id = card.id ?? '';
    name = card.name ?? '';
    type = card.type ?? 'other';
    description = card.description ?? '';
    version = card.version ?? '';
    status = card.status ?? 'development';

    const mergedTags = [...(card.tags ?? [])];
    const legacyCategory = card.category?.trim();
    if (legacyCategory) {
      const exists = mergedTags.some((tag) => tag.toLowerCase() === legacyCategory.toLowerCase());
      if (!exists) mergedTags.push(legacyCategory);
    }
    tagsText = mergedTags.join(', ');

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
    mcpConfigError = '';

    skillEntry = actions.skill?.entry ?? '';
    skillInstructions = actions.skill?.instructions ?? '';

    if (isEditing) {
      const hasUsersNonDefault = users.length > 0 && !(users.length === 1 && users[0] === 'human');
      detailsOpen = Boolean(
        version.trim() ||
          tagsText.trim() ||
          link.trim() ||
          notes.trim() ||
          status !== 'development' ||
          hasUsersNonDefault,
      );
      actionsOpen = Boolean(
        openPath.trim() ||
          openCommand.trim() ||
          runCommand.trim() ||
          installInstructions.trim() ||
          installCommand.trim() ||
          mcpConfigText.trim() ||
          mcpInstructions.trim() ||
          skillEntry.trim() ||
          skillInstructions.trim(),
      );
    }
  }

  function handleNameInput(event: Event): void {
    const value = (event.currentTarget as HTMLInputElement).value;
    name = value;
    if (!isEditing && !idTouched) {
      id = slugify(value);
    }
  }

  function handleIdInput(event: Event): void {
    idTouched = true;
    id = (event.currentTarget as HTMLInputElement).value;
  }

  function handleFolderKeydown(event: KeyboardEvent): void {
    if (event.key === 'Enter') {
      event.preventDefault();
      if (folderPath.trim() && !inspecting && !busy) {
        void inspect(folderPath);
      }
    }
  }

  function handleFolderPaste(): void {
    queueMicrotask(() => {
      if (folderPath.trim() && !inspecting && !busy) {
        void inspect(folderPath);
      }
    });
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
    const seq = ++inspectSeq;
    inspecting = true;
    inspectError = '';
    error = '';
    try {
      const result = await bindings.api.inspectFolder(clean);
      if (seq !== inspectSeq) return;
      inspection = result;
      useInternalManifest = Boolean(result.hasManifest && !result.manifestError);
      idTouched = Boolean(result.suggestedCard.id);
      applyCardToForm(result.suggestedCard);
    } catch (cause) {
      if (seq !== inspectSeq) return;
      inspection = null;
      inspectError = errorMessage(cause);
    } finally {
      if (seq === inspectSeq) inspecting = false;
    }
  }

  function toggleUser(user: UserType, checked: boolean): void {
    users = checked ? [...new Set([...users, user])] : users.filter((item) => item !== user);
  }

  function buildActions(): { actions?: ToolActions; mcpError?: string } {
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
          return { mcpError: 'A configuração MCP deve ser um objeto JSON válido (ex.: {"command": "..."}).' };
        }
        parsedMcpConfig = parsed as Record<string, unknown>;
      } catch {
        return { mcpError: 'JSON inválido. Verifique chaves, aspas e vírgulas.' };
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
    mcpConfigError = '';

    const { actions, mcpError } = buildActions();
    if (mcpError) {
      mcpConfigError = mcpError;
      actionsOpen = true;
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
      category: null,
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
</script>

<ModalFrame
  title={isEditing ? `Editar ficha · ${editingTool?.name}` : 'Adicionar ferramenta'}
  closeDisabled={busy}
  {onClose}
>
  <form class="form" onsubmit={submit}>
      {#if !isEditing}
        <div class="form-intro-row">
          <p class="form-intro">
            Aponte qualquer pasta do computador para catalogar no JysNexus. O Nexus nunca exige nem cria arquivos dentro da pasta da ferramenta.
          </p>
          {#if onOpenBatchImport}
            <button class="batch-link" type="button" onclick={onOpenBatchImport} disabled={busy}>
              Importar em lote…
            </button>
          {/if}
        </div>

        <div class="folder-picker">
          <label class="field folder-field">
            <span>Pasta da ferramenta</span>
            <div class="folder-row">
              <input
                type="text"
                bind:value={folderPath}
                aria-label="Caminho da pasta"
                placeholder="C:/projetos/minha-ferramenta ou /home/usuario/ferramenta"
                onkeydown={handleFolderKeydown}
                onpaste={handleFolderPaste}
              />
              <button class="button secondary" type="button" onclick={pickFolder} disabled={inspecting || busy}>
                <FolderOpen size={15} aria-hidden="true" /> Escolher pasta
              </button>
              <button class="button subtle" type="button" onclick={() => void inspect()} disabled={inspecting || busy || !folderPath.trim()}>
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

      <section class="identity-section" aria-label="Identidade da ferramenta">
        <div class="form-row">
          <label class="field">
            <span>Nome *</span>
            <input value={name} oninput={handleNameInput} aria-label="Nome" maxlength="100" placeholder="Minha ferramenta" />
          </label>
          <label class="field">
            <span>Tipo *</span>
            <select bind:value={type} aria-label="Tipo">
              {#each toolTypeValues as value (value)}
                <option value={value}>{toolTypeLabels[value]}</option>
              {/each}
            </select>
          </label>
        </div>

        <label class="field">
          <span>Id da ferramenta *</span>
          <input
            value={id}
            oninput={handleIdInput}
            aria-label="Id da ferramenta"
            placeholder="minha-ferramenta"
            minlength="2"
            maxlength="64"
            disabled={isEditing}
            aria-invalid={id.length > 0 && !idValid}
          />
          <small class={id.length > 0 && !idValid ? 'error-text' : ''}>
            2–64 caracteres em kebab-case (ex.: meu-script). Gerado automaticamente a partir do nome.
          </small>
        </label>

        <label class="field field-last">
          <span>Descrição curta (opcional)</span>
          <textarea bind:value={description} aria-label="Descrição" maxlength="500" rows="2" placeholder="O que esta ferramenta faz?"></textarea>
        </label>
      </section>

      <details class="section-details" bind:open={detailsOpen}>
        <summary>Detalhes opcionais (status, versão, tags, link, notas)</summary>
        <div class="section-body">
          <div class="form-row">
            <label class="field">
              <span>Status</span>
              <select bind:value={status} aria-label="Status">
                {#each toolStatusValues as value (value)}
                  <option value={value}>{toolStatusLabels[value]}</option>
                {/each}
              </select>
            </label>
            <label class="field">
              <span>Versão (opcional)</span>
              <input bind:value={version} aria-label="Versão" maxlength="64" placeholder="0.1.0 ou 2026.1" />
            </label>
          </div>

          <div class="form-row">
            <label class="field">
              <span>Tags (separadas por vírgula)</span>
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

          <label class="field field-last">
            <span>Notas em Markdown (opcional)</span>
            <textarea bind:value={notes} aria-label="Notas" rows="2" placeholder="Requisitos, flags ou observações livres."></textarea>
          </label>
        </div>
      </details>

      <details class="section-details actions-details" bind:open={actionsOpen}>
        <summary>Ações opcionais (abrir, rodar, instalar, servidor MCP, skill)</summary>
        <div class="section-body actions-body">
          <p class="muted">Preencha apenas o que fizer sentido. Ações vazias não exibem botão na tela da ferramenta.</p>

          <div class="action-groups">
            <fieldset class="action-group" data-recommended={type === 'app'}>
              <legend>Abrir arquivo, pasta ou URL</legend>
              <div class="form-row">
                <label class="field">
                  <span>Rótulo do botão</span>
                  <input bind:value={openLabel} placeholder="Abrir" />
                </label>
                <label class="field">
                  <span>Arquivo, pasta ou endereço</span>
                  <input bind:value={openPath} placeholder="ui/index.html ou https://..." />
                </label>
              </div>
              <div class="form-row">
                <label class="field">
                  <span>Ou comando para abrir</span>
                  <input bind:value={openCommand} placeholder='meu-app --flag' />
                </label>
                <label class="field">
                  <span>Pasta de execução</span>
                  <input bind:value={openCwd} placeholder="." />
                </label>
              </div>
            </fieldset>

            <fieldset class="action-group" data-recommended={type === 'cli'}>
              <legend>Rodar comando</legend>
              <div class="form-row">
                <label class="field">
                  <span>Rótulo do botão</span>
                  <input bind:value={runLabel} placeholder="Rodar" />
                </label>
                <label class="field">
                  <span>Pasta de execução</span>
                  <input bind:value={runCwd} placeholder="." />
                </label>
              </div>
              <label class="field">
                <span>Comando (executado diretamente, sem shell)</span>
                <input bind:value={runCommand} aria-label="Comando para rodar" placeholder='python main.py' />
              </label>
            </fieldset>

            <fieldset class="action-group" data-recommended={false}>
              <legend>Instalar</legend>
              <div class="form-row">
                <label class="field">
                  <span>Rótulo do botão</span>
                  <input bind:value={installLabel} placeholder="Instalar" />
                </label>
                <label class="field">
                  <span>Comando de instalação</span>
                  <input bind:value={installCommand} placeholder="pip install -r requirements.txt" />
                </label>
              </div>
              <label class="field">
                <span>Instruções de instalação (Markdown)</span>
                <textarea bind:value={installInstructions} rows="2" placeholder="Passos manuais ou requisitos."></textarea>
              </label>
            </fieldset>

            <fieldset class="action-group" data-recommended={type === 'mcp'}>
              <legend>Servidor MCP</legend>
              <div class="form-row">
                <label class="field">
                  <span>Nome do servidor</span>
                  <input bind:value={mcpServerName} placeholder={id || 'meu-mcp'} />
                </label>
                <label class="field">
                  <span>Instruções de uso</span>
                  <input bind:value={mcpInstructions} placeholder="Instruções breves em Markdown" />
                </label>
              </div>
              <label class="field">
                <span>Configuração JSON do servidor</span>
                <textarea
                  bind:value={mcpConfigText}
                  oninput={() => { if (mcpConfigError) mcpConfigError = ''; }}
                  rows="3"
                  aria-invalid={Boolean(mcpConfigError)}
                  placeholder={'{"command": "python", "args": ["server.py"]}'}
                ></textarea>
                {#if mcpConfigError}
                  <small class="error-text" role="alert">{mcpConfigError}</small>
                {/if}
              </label>
            </fieldset>

            <fieldset class="action-group" data-recommended={type === 'skill'}>
              <legend>Skill para agentes</legend>
              <div class="form-row">
                <label class="field">
                  <span>Arquivo principal</span>
                  <input bind:value={skillEntry} placeholder="SKILL.md" />
                </label>
                <label class="field">
                  <span>Instruções da skill</span>
                  <input bind:value={skillInstructions} placeholder="Como instalar ou usar a skill" />
                </label>
              </div>
            </fieldset>
          </div>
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

<style>
  .form { padding: 19px 22px 22px; }
  .form-intro-row { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 8px 14px; margin-bottom: 16px; }
  .form-intro-row .form-intro { margin-bottom: 0; flex: 1; min-width: 220px; }
  .batch-link { padding: 0; border: 0; background: none; color: var(--color-accent-hover); font-size: 12px; font-weight: 600; white-space: nowrap; }
  .batch-link:hover:not(:disabled) { text-decoration: underline; }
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
  .identity-section { margin-bottom: 14px; }
  .field { display: grid; gap: 6px; margin-bottom: 12px; }
  .field-last { margin-bottom: 0; }
  .field > span, legend { color: var(--color-text); font-size: 12px; font-weight: 600; }
  input:not([type='checkbox']), select, textarea { width: 100%; min-height: 36px; padding: 7px 10px; border: 1px solid var(--color-border); border-radius: 7px; background: var(--color-surface); color: var(--color-text); font-size: 12px; }
  input:disabled { opacity: .6; cursor: not-allowed; }
  textarea { resize: vertical; font-family: inherit; }
  .field small { color: var(--color-text-muted); font-size: 11px; font-weight: 400; }
  .error-text { color: var(--color-danger) !important; }
  .user-options { display: flex; gap: 18px; margin: 0 0 13px; padding: 0; border: 0; }
  .user-options legend { margin-bottom: 7px; }
  .user-options label { display: inline-flex; align-items: center; gap: 7px; color: var(--color-text-muted); font-size: 12px; }
  .user-options input { accent-color: var(--color-accent); }
  .section-details { margin-top: 10px; border: 1px solid var(--color-border); border-radius: var(--radius-md); background: var(--color-surface); }
  .section-details summary { padding: 11px 13px; cursor: pointer; color: var(--color-text); font-size: 12px; font-weight: 600; }
  .section-body { display: grid; gap: 12px; padding: 13px; border-top: 1px solid var(--color-border); }
  .actions-body .muted { color: var(--color-text-muted); font-size: 11px; }
  .action-groups { display: flex; flex-direction: column; gap: 12px; }
  .action-group { margin: 0; padding: 11px 12px 2px; border: 1px solid var(--color-border); border-radius: 8px; background: var(--color-bg-elevated); }
  .action-group[data-recommended='true'] { order: -1; border-color: var(--color-accent); }
  .action-group legend { padding: 0 6px; color: var(--color-accent-hover); font-size: 11px; }
  .form-error { margin-top: 10px; padding: 9px 10px; border: 1px solid rgba(248,113,113,.25); border-radius: 7px; background: var(--color-danger-soft); color: var(--color-danger); font-size: 12px; }
  .form-actions { display: flex; justify-content: flex-end; gap: 9px; margin-top: 18px; }
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 6px; min-height: 36px; padding: 0 13px; border: 1px solid var(--color-border); border-radius: 7px; font-size: 12px; font-weight: 600; white-space: nowrap; }
  .button:disabled { cursor: not-allowed; opacity: .5; }
  .secondary { background: var(--color-surface-2); color: var(--color-text); }
  .subtle { background: transparent; color: var(--color-text-muted); border-color: transparent; }
  .subtle:hover:not(:disabled) { background: var(--color-surface-2); color: var(--color-text); border-color: var(--color-border); }
  .primary { border-color: var(--color-accent-strong); background: var(--color-accent-strong); color: white; }
  :global(.spin) { animation: spin .8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  @media(max-width: 560px) { .form-row { grid-template-columns: 1fr; gap: 0; } }
</style>
