<script lang="ts">
  import { onMount } from 'svelte';
  import { errorMessage, type ScaffoldSpec, type ScaffoldTemplate, type UserType } from '../lib/api';
  import { trapFocus } from '../lib/presentation';
  import ModalFrame from './ModalFrame.svelte';

  let {
    createTool,
    onClose,
    onCreated,
  }: {
    createTool: (spec: ScaffoldSpec) => Promise<{ toolId: string }>;
    onClose: () => void;
    onCreated: (id: string) => void;
  } = $props();

  const templates: Array<{ id: ScaffoldTemplate; label: string; description: string; files: string[] }> = [
    { id: 'cli-python', label: 'CLI Python', description: 'Comando Python com formulário de argumentos.', files: ['jys.json', 'README.md', 'main.py'] },
    { id: 'mcp-python', label: 'Servidor MCP Python', description: 'Servidor MCP stdio em Python sem dependências externas.', files: ['jys.json', 'README.md', 'server.py'] },
    { id: 'skill', label: 'Skill de agente', description: 'Instruções em SKILL.md para agentes compatíveis.', files: ['jys.json', 'README.md', 'SKILL.md'] },
    { id: 'app-html', label: 'App HTML', description: 'Tela HTML autocontida em sandbox.', files: ['jys.json', 'README.md', 'ui/index.html'] },
  ];
  let template = $state<ScaffoldTemplate>('cli-python');
  let id = $state('');
  let name = $state('');
  let description = $state('');
  let category = $state('ferramentas');
  let users = $state<UserType[]>(['human']);
  let busy = $state(false);
  let error = $state('');
  let dialog: HTMLElement;
  let selectedTemplate = $derived(templates.find((item) => item.id === template)!);
  let idValid = $derived(id.length >= 2 && id.length <= 48 && /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/.test(id));
  let canSubmit = $derived(idValid && name.trim().length > 0 && description.trim().length > 0 && category.trim().length > 0 && users.length > 0 && !busy);

  onMount(() => dialog?.focus());

  function toggleUser(user: UserType, checked: boolean): void {
    users = checked ? [...new Set([...users, user])] : users.filter((item) => item !== user);
    error = '';
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!canSubmit) return;
    busy = true;
    error = '';
    const spec: ScaffoldSpec = {
      template,
      id: id.trim(),
      name: name.trim(),
      description: description.trim(),
      category: category.trim(),
      users,
    };
    try {
      const result = await createTool(spec);
      onCreated(result.toolId);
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
  <ModalFrame title="Nova ferramenta" onClose={onClose}>
    <form bind:this={dialog} class="form" onsubmit={submit} tabindex="-1">
      <p class="form-intro">Crie a estrutura inicial de uma ferramenta neste projeto.</p>
      <label class="field">
        <span>Modelo</span>
        <select bind:value={template}>
          {#each templates as item}
            <option value={item.id}>{item.label}</option>
          {/each}
        </select>
        <small>{selectedTemplate.description}</small>
      </label>
      <div class="form-row">
        <label class="field">
          <span>Id da ferramenta</span>
          <input bind:value={id} aria-label="Id da ferramenta" placeholder="minha-ferramenta" minlength="2" maxlength="48" aria-invalid={id.length > 0 && !idValid} />
          <small class={id.length > 0 && !idValid ? 'error-text' : ''}>2–48 caracteres; kebab-case, começando por uma letra.</small>
        </label>
        <label class="field">
          <span>Nome</span>
          <input bind:value={name} aria-label="Nome" maxlength="80" placeholder="Minha ferramenta" />
        </label>
      </div>
      <label class="field">
        <span>Descrição</span>
        <textarea bind:value={description} aria-label="Descrição" maxlength="280" rows="2" placeholder="O que esta ferramenta faz?"></textarea>
      </label>
      <label class="field">
        <span>Categoria</span>
        <input bind:value={category} aria-label="Categoria" maxlength="48" placeholder="produtividade" />
      </label>
      <fieldset class="user-options">
        <legend>Usuários compatíveis <span>(selecione pelo menos um)</span></legend>
        <label><input type="checkbox" checked={users.includes('human')} onchange={(event) => toggleUser('human', event.currentTarget.checked)} /> Humano</label>
        <label><input type="checkbox" checked={users.includes('agent')} onchange={(event) => toggleUser('agent', event.currentTarget.checked)} /> Agente</label>
      </fieldset>
      <div class="summary">
        <strong>Arquivos que serão criados</strong>
        <span>tools/{id || '<id>'}/</span>
        <ul>{#each selectedTemplate.files as file}<li>{file}</li>{/each}</ul>
      </div>
      {#if error}<p class="form-error" role="alert">{error}</p>{/if}
      <footer class="form-actions">
        <button type="button" class="button secondary" onclick={onClose} disabled={busy}>Cancelar</button>
        <button type="submit" class="button primary" disabled={!canSubmit}>{busy ? 'Criando…' : 'Criar ferramenta'}</button>
      </footer>
    </form>
  </ModalFrame>
</div>

<style>
  .form { padding: 19px 22px 22px; }
  .form-intro { margin-bottom: 17px; color: var(--color-text-muted); }
  .form-row { display: grid; grid-template-columns: 1fr 1fr; gap: 13px; }
  .field { display: grid; gap: 6px; margin-bottom: 13px; }
  .field > span, legend { color: var(--color-text); font-size: 12px; font-weight: 600; }
  input:not([type='checkbox']), select, textarea { width: 100%; min-height: 38px; padding: 8px 10px; border: 1px solid var(--color-border); border-radius: 7px; background: var(--color-surface); color: var(--color-text); }
  textarea { resize: vertical; }
  .field small, legend span { color: var(--color-text-faint); font-size: 10px; font-weight: 400; }
  .error-text { color: var(--color-danger) !important; }
  .user-options { display: flex; gap: 18px; margin: 0 0 14px; padding: 0; border: 0; }
  .user-options legend { margin-bottom: 8px; }
  .user-options label { display: inline-flex; align-items: center; gap: 7px; color: var(--color-text-muted); font-size: 12px; }
  .user-options input { accent-color: var(--color-accent); }
  .summary { padding: 12px; border: 1px solid var(--color-border); border-radius: var(--radius-md); background: var(--color-surface); font-size: 11px; }
  .summary strong, .summary span { display: block; }
  .summary > span { margin-top: 6px; color: var(--color-accent-hover); font-family: var(--font-mono); }
  ul { display: flex; flex-wrap: wrap; gap: 4px 18px; margin: 6px 0 0; padding-left: 18px; color: var(--color-text-muted); }
  .form-error { margin-top: 12px; padding: 9px 10px; border: 1px solid rgba(248,113,113,.25); border-radius: 7px; background: var(--color-danger-soft); color: var(--color-danger); font-size: 12px; }
  .form-actions { display: flex; justify-content: flex-end; gap: 9px; margin-top: 19px; }
  .button { min-height: 38px; padding: 0 13px; border: 1px solid var(--color-border); border-radius: 7px; font-weight: 600; }
  .button:disabled { cursor: not-allowed; opacity: .5; }
  .secondary { background: var(--color-surface); color: var(--color-text); }
  .primary { border-color: var(--color-accent); background: var(--color-accent); color: white; }
  @media(max-width: 560px) { .form-row { grid-template-columns: 1fr; gap: 0; } }
</style>
