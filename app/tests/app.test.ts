import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import App from '../src/App.svelte';
import type { AppBindings } from '../src/lib/bindings';
import { mockApi, mockEvents, resetMock } from '../src/lib/mock';

function createBindings(overrides: Partial<AppBindings['api']> = {}): AppBindings {
  return { api: { ...mockApi, ...overrides }, events: mockEvents };
}

async function openTool(name: string, bindings: AppBindings = createBindings()): Promise<void> {
  render(App, { props: { bindings } });
  await screen.findByRole('heading', { name: 'Catálogo de ferramentas' });
  await userEvent.click(screen.getByRole('button', { name: `Abrir ${name}` }));
}

describe('interface do JysNexus', () => {
  beforeEach(() => resetMock());
  afterEach(() => cleanup());

  it('exibe o catálogo e combina os filtros de interface e usuário', async () => {
    render(App);
    await screen.findByRole('heading', { name: 'Catálogo de ferramentas' });
    expect(screen.getByRole('button', { name: 'Abrir Exemplo CLI' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Abrir Exemplo App' })).toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: 'CLI' }));
    expect(screen.getByRole('button', { name: 'Abrir Exemplo CLI' })).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Abrir Exemplo App' })).not.toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: 'Agente' }));
    expect(screen.getByRole('button', { name: 'Abrir Exemplo CLI' })).toBeInTheDocument();
    expect(screen.getByText('1 de 4 ferramentas')).toBeInTheDocument();

    const allFilters = screen.getAllByRole('button', { name: 'Todos' });
    await userEvent.click(allFilters[0]);
    await userEvent.click(allFilters[1]);
    await userEvent.clear(screen.getByPlaceholderText('Buscar por nome, descrição ou categoria'));
    await userEvent.type(screen.getByPlaceholderText('Buscar por nome, descrição ou categoria'), 'checklist');
    expect(screen.getByRole('button', { name: 'Abrir Exemplo App' })).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Abrir Exemplo CLI' })).not.toBeInTheDocument();
  });

  it('abre a palette com Ctrl+K, navega por setas e abre o resultado', async () => {
    render(App);
    await screen.findByRole('heading', { name: 'Catálogo de ferramentas' });
    fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
    const palette = await screen.findByRole('dialog', { name: 'Busca rápida' });
    expect(within(palette).getByRole('listbox')).toBeInTheDocument();
    fireEvent.keyDown(palette, { key: 'ArrowDown' });
    fireEvent.keyDown(palette, { key: 'Enter' });
    expect(await screen.findByRole('heading', { name: /Exemplo CLI/ })).toBeInTheDocument();
    const docsTab = screen.getByRole('tab', { name: 'Documentação' });
    const runTab = screen.getByRole('tab', { name: 'Executar' });
    fireEvent.keyDown(docsTab, { key: 'ArrowRight' });
    expect(runTab).toHaveFocus();
    expect(runTab).toHaveAttribute('aria-selected', 'true');
  });

  it('mostra ajuda por atalho e fecha com Escape', async () => {
    render(App);
    await screen.findByRole('heading', { name: 'Catálogo de ferramentas' });
    fireEvent.keyDown(window, { key: '?' });
    expect(await screen.findByRole('dialog', { name: 'Atalhos de teclado' })).toBeInTheDocument();
    fireEvent.keyDown(window, { key: 'Escape' });
    await waitFor(() => expect(screen.queryByRole('dialog', { name: 'Atalhos de teclado' })).not.toBeInTheDocument());
  });

  it('exibe avisos e erros em Problemas e atualiza o catálogo ao reescanear', async () => {
    const rescanTools = vi.fn(mockApi.rescanTools);
    const bindings = createBindings({ rescanTools });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Catálogo de ferramentas' });
    await userEvent.click(screen.getByRole('button', { name: /Problemas/ }));
    expect(screen.getByRole('heading', { name: 'Problemas' })).toBeInTheDocument();
    expect(screen.getByText('missing_docs')).toBeInTheDocument();
    await userEvent.click(screen.getByRole('button', { name: 'Reescanear' }));
    await waitFor(() => expect(rescanTools).toHaveBeenCalledOnce());
  });

  it('monta a requisição CLI, solicita aprovação e transmite os logs da execução', async () => {
    const startRun = vi.fn(mockApi.startRun);
    const confirmAndStartRun = vi.fn(mockApi.confirmAndStartRun);
    const bindings = createBindings({ startRun, confirmAndStartRun });
    await openTool('Exemplo CLI', bindings);
    await userEvent.click(screen.getByRole('tab', { name: 'Executar' }));
    await userEvent.clear(screen.getByRole('textbox', { name: 'Nome a cumprimentar.' }));
    await userEvent.type(screen.getByRole('textbox', { name: 'Nome a cumprimentar.' }), 'Lia');
    await userEvent.click(within(screen.getByRole('tabpanel')).getByRole('button', { name: 'Executar' }));
    await waitFor(() => expect(startRun).toHaveBeenCalledWith({
      toolId: 'exemplo-cli',
      args: { nome: 'Lia', maiusculas: false, vezes: '' },
    }));
    expect(await screen.findByRole('dialog', { name: 'Autorizar primeira execução' })).toBeInTheDocument();
    await userEvent.click(screen.getByRole('button', { name: 'Confirmar e executar' }));
    await waitFor(() => expect(confirmAndStartRun).toHaveBeenCalled());
    expect(await screen.findByText(/Olá, Lia!/)).toBeInTheDocument();
    expect(screen.getByRole('log')).toHaveTextContent('Execução iniciada');
    expect(screen.getByText('Concluída')).toBeInTheDocument();
  });

  it('renderiza somente as abas disponíveis e sanitiza documentação não confiável', async () => {
    const bindings = createBindings({
      readToolDoc: vi.fn(async (toolId: string) => ({
        toolId,
        source: 'readme' as const,
        content: '<h1>Seguro</h1><script>executa()</script><img src=x onerror="executa()">',
      })),
    });
    await openTool('Exemplo App', bindings);
    expect(screen.getByRole('tab', { name: 'Tela' })).toBeInTheDocument();
    expect(screen.queryByRole('tab', { name: 'Executar' })).not.toBeInTheDocument();
    expect(screen.queryByRole('tab', { name: 'Agentes' })).not.toBeInTheDocument();
    expect(await screen.findByRole('heading', { name: 'Seguro' })).toBeInTheDocument();
    expect(document.querySelector('script')).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole('tab', { name: 'Tela' }));
    expect(await screen.findByTitle('Checklist de exemplo')).toHaveAttribute('sandbox', 'allow-scripts');
  });

  it('apresenta sucesso, conflito e erro no fluxo de integração', async () => {
    const setActivation = vi.fn()
      .mockResolvedValueOnce({
        agent: 'opencode' as const,
        kind: 'mcp' as const,
        state: 'active' as const,
        interfaceAvailable: true,
        message: 'Ativada.',
        targetPath: '.opencode/opencode.json',
        entryKey: 'jysnexus-exemplo-mcp',
      })
      .mockResolvedValueOnce({
        agent: 'copilot' as const,
        kind: 'mcp' as const,
        state: 'conflict' as const,
        interfaceAvailable: true,
        message: 'A entrada existente foi modificada.',
        targetPath: '.mcp.json',
      })
      .mockRejectedValueOnce(new Error('Configuração inválida.'));
    const bindings = createBindings({ setActivation });
    await openTool('Exemplo MCP', bindings);
    await userEvent.click(screen.getByRole('tab', { name: 'Agentes' }));

    const opencodeSwitch = await screen.findByRole('switch', { name: 'Ativar mcp para OpenCode' });
    await userEvent.click(opencodeSwitch);
    expect(await screen.findByText('Ativada.')).toBeInTheDocument();
    expect(screen.getByRole('switch', { name: 'Desativar mcp para OpenCode' })).toHaveAttribute('aria-checked', 'true');

    await userEvent.click(screen.getByRole('switch', { name: 'Ativar mcp para GitHub Copilot' }));
    expect(await screen.findAllByText('A entrada existente foi modificada.')).toHaveLength(2);
    expect(screen.getByText('Conflito')).toBeInTheDocument();

    const opencodeAgain = screen.getByRole('switch', { name: 'Desativar mcp para OpenCode' });
    await userEvent.click(opencodeAgain);
    expect(await screen.findByText('Configuração inválida.')).toBeInTheDocument();
    expect(setActivation).toHaveBeenCalledTimes(3);
  });

  it('valida o id do scaffold e chama a API com os campos do formulário', async () => {
    const scaffoldTool = vi.fn(mockApi.scaffoldTool);
    const bindings = createBindings({ scaffoldTool });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Catálogo de ferramentas' });
    await userEvent.click(screen.getAllByRole('button', { name: 'Nova ferramenta' })[0]);
    const dialog = await screen.findByRole('dialog', { name: 'Nova ferramenta' });
    await userEvent.type(within(dialog).getByLabelText('Id da ferramenta'), 'Id inválido');
    expect(within(dialog).getByRole('button', { name: 'Criar ferramenta' })).toBeDisabled();
    await userEvent.clear(within(dialog).getByLabelText('Id da ferramenta'));
    await userEvent.type(within(dialog).getByLabelText('Id da ferramenta'), 'nova-ferramenta');
    await userEvent.type(within(dialog).getByLabelText('Nome'), 'Nova ferramenta');
    await userEvent.type(within(dialog).getByLabelText('Descrição'), 'Descrição de exemplo.');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Criar ferramenta' }));
    await waitFor(() => expect(scaffoldTool).toHaveBeenCalledWith({
      template: 'cli-python',
      id: 'nova-ferramenta',
      name: 'Nova ferramenta',
      description: 'Descrição de exemplo.',
      category: 'ferramentas',
      users: ['human'],
    }));
    expect(await screen.findByText('nova-ferramenta · ferramentas')).toBeInTheDocument();
  });

  it('mostra inline o erro de id duplicado devolvido pelo scaffold', async () => {
    const scaffoldTool = vi.fn(mockApi.scaffoldTool).mockRejectedValue({
      code: 'already_exists',
      message: 'Já existe uma ferramenta com esse id.',
    });
    const bindings = createBindings({ scaffoldTool });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Catálogo de ferramentas' });
    await userEvent.click(screen.getAllByRole('button', { name: 'Nova ferramenta' })[0]);
    const dialog = await screen.findByRole('dialog', { name: 'Nova ferramenta' });
    await userEvent.type(within(dialog).getByLabelText('Id da ferramenta'), 'exemplo-cli');
    await userEvent.type(within(dialog).getByLabelText('Nome'), 'Duplicada');
    await userEvent.type(within(dialog).getByLabelText('Descrição'), 'Ferramenta duplicada.');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Criar ferramenta' }));
    expect(await within(dialog).findByRole('alert')).toHaveTextContent('Já existe uma ferramenta com esse id.');
    expect(dialog).toBeInTheDocument();
  });
});
