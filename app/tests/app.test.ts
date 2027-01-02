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
  await screen.findByRole('heading', { name: 'Todas as ferramentas' });
  await userEvent.click(screen.getByRole('button', { name: `Abrir ${name}` }));
}

describe('interface do JysNexus (v2 — Catálogo)', () => {
  beforeEach(() => resetMock());
  afterEach(() => cleanup());

  it('exibe o catálogo e combina navegação por tipo na sidebar, filtros no popover e busca local', async () => {
    render(App);
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });
    expect(screen.getByRole('button', { name: 'Abrir Exemplo CLI' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Abrir Exemplo App' })).toBeInTheDocument();

    const typesNav = screen.getByRole('navigation', { name: 'Tipos' });
    expect(within(typesNav).getByRole('button', { name: /^Outro/ })).toBeInTheDocument();

    await userEvent.click(within(typesNav).getByRole('button', { name: /^CLI/ }));
    expect(await screen.findByRole('heading', { name: 'CLI' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Abrir Exemplo CLI' })).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Abrir Exemplo App' })).not.toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: /^Filtros/ }));
    await userEvent.click(screen.getByRole('button', { name: 'Agente' }));
    expect(screen.getByRole('button', { name: 'Abrir Exemplo CLI' })).toBeInTheDocument();
    expect(screen.getByText('1 de 4 ferramentas')).toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: /Limpar filtros/ }));
    const viewsNav = screen.getByRole('navigation', { name: 'Visões' });
    await userEvent.click(within(viewsNav).getByRole('button', { name: /^Todas/ }));
    await userEvent.type(screen.getByPlaceholderText('Filtrar nesta visão…'), 'checklist');
    expect(screen.getByRole('button', { name: 'Abrir Exemplo App' })).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Abrir Exemplo CLI' })).not.toBeInTheDocument();
  });

  it('exibe estado vazio acolhedor sem filtros quando o catálogo não tem ferramentas', async () => {
    const emptySnapshot = { tools: [], issues: [], scannedAt: new Date().toISOString(), toolsDir: 'tools' };
    const bindings = createBindings({ listTools: vi.fn(async () => emptySnapshot) });
    render(App, { props: { bindings } });
    expect(await screen.findByText('Seu catálogo ainda está vazio')).toBeInTheDocument();
    expect(screen.queryByPlaceholderText('Filtrar nesta visão…')).not.toBeInTheDocument();
    expect(screen.getAllByRole('button', { name: /Adicionar ferramenta/ }).length).toBeGreaterThanOrEqual(2);
  });

  it('abre a palette com Ctrl+K, navega por setas e abre o resultado', async () => {
    render(App);
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });
    fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
    const palette = await screen.findByRole('dialog', { name: 'Busca rápida' });
    expect(within(palette).getByRole('listbox')).toBeInTheDocument();
    fireEvent.keyDown(palette, { key: 'ArrowDown' });
    fireEvent.keyDown(palette, { key: 'Enter' });
    expect(await screen.findByRole('heading', { name: /Exemplo CLI/ })).toBeInTheDocument();

    const overviewTab = screen.getByRole('tab', { name: 'Visão geral' });
    const docsTab = screen.getByRole('tab', { name: 'Documentação' });
    fireEvent.keyDown(overviewTab, { key: 'ArrowRight' });
    expect(docsTab).toHaveFocus();
    expect(docsTab).toHaveAttribute('aria-selected', 'true');
  });

  it('mostra ajuda por atalho e fecha com Escape', async () => {
    render(App);
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });
    fireEvent.keyDown(window, { key: '?' });
    expect(await screen.findByRole('dialog', { name: 'Atalhos de teclado' })).toBeInTheDocument();
    fireEvent.keyDown(window, { key: 'Escape' });
    await waitFor(() =>
      expect(screen.queryByRole('dialog', { name: 'Atalhos de teclado' })).not.toBeInTheDocument(),
    );
  });

  it('exibe avisos e erros em Problemas e atualiza o catálogo ao reescanear', async () => {
    const rescanTools = vi.fn(mockApi.rescanTools);
    const bindings = createBindings({ rescanTools });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });
    await userEvent.click(screen.getByRole('button', { name: /Problemas/ }));
    expect(screen.getByRole('heading', { name: 'Problemas' })).toBeInTheDocument();
    expect(screen.getByText('missing_docs')).toBeInTheDocument();
    await userEvent.click(screen.getByRole('button', { name: 'Reescanear' }));
    await waitFor(() => expect(rescanTools).toHaveBeenCalledOnce());
  });

  it('adiciona ferramenta de pasta sem jys.json salvando ficha externa sem alterar a pasta', async () => {
    const inspectFolder = vi.fn(mockApi.inspectFolder);
    const addTool = vi.fn(mockApi.addTool);
    const pickFolder = vi.fn(async () => 'C:/projetos/meu-utilitario');
    const bindings = createBindings({ inspectFolder, addTool, pickFolder });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });

    await userEvent.click(screen.getByRole('button', { name: /Adicionar ferramenta/ }));
    const dialog = await screen.findByRole('dialog', { name: 'Adicionar ferramenta' });
    await userEvent.click(within(dialog).getByRole('button', { name: /Escolher pasta/ }));

    await waitFor(() => expect(inspectFolder).toHaveBeenCalledWith('C:/projetos/meu-utilitario'));
    expect(
      within(dialog).getByText(/A ficha será salva no catálogo do JysNexus sem alterar nada na pasta/),
    ).toBeInTheDocument();
    expect(within(dialog).getByLabelText('Id da ferramenta')).toHaveValue('meu-utilitario');
    expect(within(dialog).getByLabelText('Nome')).toHaveValue('Meu Utilitario');

    await userEvent.selectOptions(within(dialog).getByLabelText('Tipo'), 'other');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Adicionar ao catálogo' }));

    await waitFor(() => expect(addTool).toHaveBeenCalled());
    expect(await screen.findByRole('heading', { name: /Meu Utilitario/ })).toBeInTheDocument();
    // Sem ações declaradas: não deve exibir botões de Rodar/Abrir/Instalar nem aba Logs
    expect(screen.getByText('Sem ações declaradas')).toBeInTheDocument();
    expect(screen.queryByRole('tab', { name: 'Logs' })).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole('button', { name: 'Mais opções' }));
    expect(screen.getByRole('menuitem', { name: /Editar ficha/ })).toBeInTheDocument();
  });

  it('adiciona ferramenta de pasta com jys.json e mostra erro inline se id for duplicado', async () => {
    const addTool = vi.fn(mockApi.addTool);
    const bindings = createBindings({ addTool });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });

    await userEvent.click(screen.getByRole('button', { name: /Adicionar ferramenta/ }));
    const dialog = await screen.findByRole('dialog', { name: 'Adicionar ferramenta' });
    await userEvent.type(within(dialog).getByLabelText('Caminho da pasta'), 'C:/projetos/com-manifest');
    await userEvent.click(within(dialog).getByRole('button', { name: /Ler pasta/ }));

    expect(await within(dialog).findByText('jys.json encontrado')).toBeInTheDocument();
    await userEvent.clear(within(dialog).getByLabelText('Id da ferramenta'));
    await userEvent.type(within(dialog).getByLabelText('Id da ferramenta'), 'exemplo-cli');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Adicionar ao catálogo' }));
    expect(await within(dialog).findByRole('alert')).toHaveTextContent(
      'Já existe uma ferramenta com esse id no catálogo.',
    );

    await userEvent.clear(within(dialog).getByLabelText('Id da ferramenta'));
    await userEvent.type(within(dialog).getByLabelText('Id da ferramenta'), 'script-manifest');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Adicionar ao catálogo' }));
    await waitFor(() => expect(addTool).toHaveBeenCalledTimes(2));
    expect(await screen.findByRole('heading', { name: /Com Manifest/ })).toBeInTheDocument();
  });

  it('exige confirmação simples mostrando comando e diretório antes de rodar e transmite logs', async () => {
    const runToolAction = vi.fn(mockApi.runToolAction);
    const bindings = createBindings({ runToolAction });
    await openTool('Exemplo CLI', bindings);

    const runButton = screen.getAllByRole('button', { name: /Rodar saudação/ })[0];
    await userEvent.click(runButton);

    const confirm = await screen.findByRole('dialog', { name: /Confirmar execução/ });
    expect(within(confirm).getByText('python main.py --nome mundo')).toBeInTheDocument();
    expect(within(confirm).getByText('.')).toBeInTheDocument();
    expect(runToolAction).not.toHaveBeenCalled();

    await userEvent.click(within(confirm).getByRole('button', { name: 'Confirmar' }));
    await waitFor(() => expect(runToolAction).toHaveBeenCalledWith({ toolId: 'exemplo-cli', action: 'run' }));

    expect(await screen.findByText(/Olá, mundo!/)).toBeInTheDocument();
    expect(screen.getByRole('log')).toHaveTextContent('Execução iniciada (run)');
    expect(screen.getByText('Concluída')).toBeInTheDocument();
  });

  it('abre ação open.path sem iframe jys-app:// e sanitiza documentação Markdown', async () => {
    const openToolAction = vi.fn(mockApi.openToolAction);
    const bindings = createBindings({
      openToolAction,
      readToolDoc: vi.fn(async (toolId: string) => ({
        toolId,
        source: 'readme' as const,
        content: '<h1>Seguro</h1><script>executa()</script><img src=x onerror="executa()">',
      })),
    });
    await openTool('Exemplo App', bindings);

    expect(screen.queryByRole('tab', { name: 'Tela' })).not.toBeInTheDocument();
    expect(screen.queryByRole('tab', { name: 'Logs' })).not.toBeInTheDocument();
    await userEvent.click(screen.getAllByRole('button', { name: /Abrir checklist/ })[0]);
    await waitFor(() => expect(openToolAction).toHaveBeenCalledWith('exemplo-app'));

    await userEvent.click(screen.getByRole('tab', { name: 'Documentação' }));
    expect(await screen.findByRole('heading', { name: 'Seguro' })).toBeInTheDocument();
    expect(document.querySelector('script')).not.toBeInTheDocument();
  });

  it('aplica e trata conflito de configuração MCP sempre com confirmação explícita', async () => {
    const applyMcpConfig = vi
      .fn()
      .mockResolvedValueOnce({
        agent: 'opencode' as const,
        kind: 'mcp' as const,
        state: 'active' as const,
        available: true,
        message: 'Configuração MCP aplicada.',
        targetPath: '.opencode/opencode.json',
        entryKey: 'exemplo-mcp',
      })
      .mockResolvedValueOnce({
        agent: 'copilot' as const,
        kind: 'mcp' as const,
        state: 'conflict' as const,
        available: true,
        message: 'A entrada existente foi modificada.',
        targetPath: '.mcp.json',
        entryKey: 'exemplo-mcp',
      });
    const bindings = createBindings({ applyMcpConfig });
    await openTool('Exemplo MCP', bindings);

    await userEvent.click(await screen.findByRole('button', { name: 'Aplicar no OpenCode' }));
    const confirmOpenCode = await screen.findByRole('dialog', { name: 'Aplicar MCP no OpenCode' });
    expect(within(confirmOpenCode).getByText('.opencode/opencode.json')).toBeInTheDocument();
    expect(within(confirmOpenCode).getByText('exemplo-mcp')).toBeInTheDocument();
    await userEvent.click(within(confirmOpenCode).getByRole('button', { name: 'Confirmar' }));
    await waitFor(() => expect(applyMcpConfig).toHaveBeenCalledWith('exemplo-mcp', 'opencode'));
    expect(await screen.findByRole('button', { name: 'Remover do OpenCode' })).toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: 'Aplicar no GitHub Copilot' }));
    const confirmCopilot = await screen.findByRole('dialog', { name: 'Aplicar MCP no GitHub Copilot' });
    await userEvent.click(within(confirmCopilot).getByRole('button', { name: 'Confirmar' }));
    expect(await screen.findAllByText('A entrada existente foi modificada.')).toHaveLength(2);
    expect(screen.getByText('Conflito')).toBeInTheDocument();
  });

  it('instala via link e copia skill para pasta após confirmação explícita', async () => {
    const installSkill = vi.fn(mockApi.installSkill);
    const copySkill = vi.fn(mockApi.copySkill);
    const bindings = createBindings({ installSkill, copySkill });
    await openTool('Exemplo Skill', bindings);

    await userEvent.click(await screen.findByRole('button', { name: /Instalar no OpenCode \(link\)/ }));
    const installDialog = await screen.findByRole('dialog', { name: 'Instalar skill no OpenCode' });
    await userEvent.click(within(installDialog).getByRole('button', { name: 'Confirmar' }));
    await waitFor(() => expect(installSkill).toHaveBeenCalledWith('exemplo-skill', 'opencode'));

    await userEvent.click(screen.getByRole('button', { name: /Copiar para GitHub Copilot/ }));
    const copyDialog = await screen.findByRole('dialog', { name: 'Copiar skill para pasta' });
    await userEvent.click(within(copyDialog).getByRole('button', { name: 'Confirmar' }));
    await waitFor(() => expect(copySkill).toHaveBeenCalledWith('exemplo-skill', '.github/skills'));
  });

  it('remove ferramenta do catálogo pelo menu de opções com confirmação clara de que a pasta não será apagada', async () => {
    const removeTool = vi.fn(mockApi.removeTool);
    const bindings = createBindings({ removeTool });
    await openTool('Exemplo App', bindings);

    await userEvent.click(screen.getByRole('button', { name: 'Mais opções' }));
    await userEvent.click(screen.getByRole('menuitem', { name: /Remover do catálogo/ }));
    const dialog = await screen.findByRole('dialog', { name: 'Remover do catálogo' });
    expect(within(dialog).getByText(/não será apagada/i)).toBeInTheDocument();
    await userEvent.click(within(dialog).getByRole('button', { name: 'Confirmar remoção' }));

    await waitFor(() => expect(removeTool).toHaveBeenCalledWith('exemplo-app'));
    expect(await screen.findByRole('heading', { name: 'Todas as ferramentas' })).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Abrir Exemplo App' })).not.toBeInTheDocument();
  });

  it('oculta ferramentas arquivadas por padrão e permite mostrá-las pelo painel de filtros', async () => {
    await mockApi.updateToolMeta('exemplo-cli', { status: 'archived' });
    render(App);
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });
    expect(screen.queryByRole('button', { name: 'Abrir Exemplo CLI' })).not.toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Abrir Exemplo App' })).toBeInTheDocument();
    await userEvent.click(screen.getByRole('button', { name: /^Filtros/ }));
    await userEvent.click(screen.getByLabelText('Mostrar arquivadas'));
    expect(screen.getByRole('button', { name: 'Abrir Exemplo CLI' })).toBeInTheDocument();
  });

  it('edita status, coleções, tags e página da ferramenta incluindo pendências', async () => {
    render(App);
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });
    await userEvent.click(screen.getByRole('button', { name: 'Gerenciar coleções' }));
    const collectionsDialog = await screen.findByRole('dialog', { name: 'Coleções' });
    await userEvent.type(within(collectionsDialog).getByLabelText('Id da coleção'), 'estudos');
    await userEvent.type(within(collectionsDialog).getByLabelText('Nome da coleção'), 'Estudos');
    await userEvent.click(within(collectionsDialog).getByRole('button', { name: 'Criar coleção' }));
    await waitFor(() => expect(within(collectionsDialog).getByText('Estudos')).toBeInTheDocument());
    await userEvent.click(within(collectionsDialog).getByRole('button', { name: 'Fechar diálogo' }));

    await userEvent.click(screen.getByRole('button', { name: 'Abrir Exemplo CLI' }));
    await userEvent.click(await screen.findByRole('tab', { name: 'Organização' }));
    await userEvent.selectOptions(screen.getByLabelText('Status da ferramenta'), 'ready');
    await userEvent.click(screen.getByLabelText('Estudos'));
    await userEvent.clear(screen.getByLabelText('Tags'));
    await userEvent.type(screen.getByLabelText('Tags'), 'python, automacao');
    await userEvent.click(screen.getByRole('button', { name: /Salvar organização/ }));
    expect(await screen.findByText('Organização salva.')).toBeInTheDocument();
    expect(screen.getByText('Pronta', { selector: '.badge' })).toBeInTheDocument();
    expect(screen.getByText('automacao')).toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: 'Editar página' }));
    await userEvent.type(screen.getByLabelText('Para que serve'), 'Serve para testar.');
    await userEvent.type(screen.getByLabelText('Anotações'), 'Anotação importante.');
    await userEvent.click(screen.getByRole('button', { name: 'Adicionar pendência' }));
    await userEvent.type(screen.getByLabelText('Texto da pendência 1'), 'Revisar saída');
    await userEvent.click(screen.getByRole('button', { name: 'Salvar página' }));
    expect(await screen.findByText('Página salva.')).toBeInTheDocument();
    expect(await screen.findByText('Serve para testar.')).toBeInTheDocument();
    const pendingCheck = await screen.findByRole('checkbox', { name: 'Revisar saída' });
    expect(pendingCheck).not.toBeChecked();
    await userEvent.click(pendingCheck);
    await waitFor(() => expect(pendingCheck).toBeChecked());
  });

  it('define relações usa e usada por entre ferramentas', async () => {
    render(App);
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });
    await userEvent.click(screen.getByRole('button', { name: 'Abrir Exemplo CLI' }));
    await userEvent.click(await screen.findByRole('tab', { name: 'Organização' }));
    await userEvent.selectOptions(screen.getByLabelText('Adicionar ferramenta usada'), 'exemplo-mcp');
    await userEvent.click(screen.getByRole('button', { name: 'Adicionar' }));
    expect(await screen.findByText('Exemplo MCP')).toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: 'Voltar ao catálogo' }));
    await userEvent.click(screen.getByRole('button', { name: 'Abrir Exemplo MCP' }));
    await userEvent.click(await screen.findByRole('tab', { name: 'Organização' }));
    expect(await screen.findByText('Exemplo CLI')).toBeInTheDocument();
  });

  it('mostra faixa Retomar com favoritos e recentes em Todas e oculta durante busca ou filtro', async () => {
    render(App);
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });
    await userEvent.click(screen.getByRole('button', { name: 'Adicionar aos favoritos Exemplo CLI' }));
    expect(await screen.findByText('Retomar')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Abrir Exemplo CLI (favorito)' })).toBeInTheDocument();

    // Durante busca local, a faixa Retomar deve desaparecer
    const filterInput = screen.getByPlaceholderText('Filtrar nesta visão…');
    await userEvent.type(filterInput, 'cli');
    expect(screen.queryByText('Retomar')).not.toBeInTheDocument();
    await userEvent.clear(filterInput);
    expect(await screen.findByText('Retomar')).toBeInTheDocument();

    // Abrir outra ferramenta para registrar em recentes
    await userEvent.click(screen.getByRole('button', { name: 'Abrir Exemplo App' }));
    await screen.findByRole('tab', { name: 'Documentação' });
    await userEvent.click(screen.getByRole('button', { name: 'Voltar ao catálogo' }));
    expect(await screen.findByRole('button', { name: 'Abrir Exemplo App (recente)' })).toBeInTheDocument();
  });

  it('lista órfãos e religa os dados a uma ferramenta existente', async () => {
    const base = await mockApi.getOrganization();
    const orphan = {
      ...base.tools['exemplo-cli'],
      toolId: 'antiga',
      favorite: true,
      purpose: 'Documento antigo',
      usedBy: [],
    };
    const withOrphan = { ...base, orphans: [orphan] };
    const relinkOrphan = vi.fn(async () => ({ ...withOrphan, orphans: [] }));
    const bindings = createBindings({
      getOrganization: vi.fn(async () => withOrphan),
      relinkOrphan,
    });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });
    await userEvent.click(await screen.findByRole('button', { name: /Órfãos/ }));
    expect(screen.getByRole('heading', { name: 'Órfãos' })).toBeInTheDocument();
    expect(screen.getByText('Documento antigo')).toBeInTheDocument();
    await userEvent.selectOptions(screen.getByLabelText('Religar antiga a'), 'exemplo-cli');
    await userEvent.click(screen.getByRole('button', { name: 'Religar' }));
    await waitFor(() => expect(relinkOrphan).toHaveBeenCalledWith('antiga', 'exemplo-cli'));
  });

  it('Ctrl+K busca em tags, anotações e documentação mostrando a origem', async () => {
    await mockApi.updateToolMeta('exemplo-cli', { tags: ['planilha'] });
    await mockApi.updateToolPage('exemplo-cli', {
      purpose: '',
      howTo: '',
      examples: '',
      notes: 'anotacao secreta',
      pending: [],
    });
    render(App);
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });
    fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
    const palette = await screen.findByRole('dialog', { name: 'Busca rápida' });
    const input = within(palette).getByRole('textbox');
    await userEvent.type(input, 'planilha');
    expect(await within(palette).findByText('tag: planilha')).toBeInTheDocument();
    expect(within(palette).getByRole('option', { name: /Exemplo CLI/ })).toBeInTheDocument();
    await userEvent.clear(input);
    await userEvent.type(input, 'anotacao');
    expect(await within(palette).findByText('Anotações')).toBeInTheDocument();
    await userEvent.clear(input);
    await userEvent.type(input, 'conciso');
    expect(await within(palette).findByText('Documentação')).toBeInTheDocument();
  });

  it('executa atalhos externos e configura editor/terminal nas preferências', async () => {
    const openToolFolder = vi.fn(async () => {});
    const openToolEditor = vi.fn(async () => {});
    const openToolTerminal = vi.fn(async () => {
      throw {
        code: 'invalid_config',
        message: 'Atalho não configurado (shortcut.terminal.argv); defina a lista de argumentos em Preferências',
      };
    });
    const setPreference = vi.fn(mockApi.setPreference);
    const bindings = createBindings({ openToolFolder, openToolEditor, openToolTerminal, setPreference });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });
    await userEvent.click(screen.getByRole('button', { name: 'Abrir Exemplo CLI' }));
    await userEvent.click(await screen.findByRole('button', { name: /Abrir pasta/ }));
    await userEvent.click(screen.getByRole('button', { name: /Abrir no editor/ }));
    await userEvent.click(screen.getByRole('button', { name: /Abrir terminal/ }));
    await waitFor(() => expect(openToolFolder).toHaveBeenCalledWith('exemplo-cli'));
    expect(openToolEditor).toHaveBeenCalledWith('exemplo-cli');
    expect(await screen.findByText(/Atalho não configurado/)).toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: /Preferências/ }));
    const dialog = await screen.findByRole('dialog', { name: 'Preferências' });
    const editorInput = await within(dialog).findByLabelText('Argumentos do editor (JSON)');
    await fireEvent.input(editorInput, { target: { value: 'invalido' } });
    await userEvent.click(within(dialog).getByRole('button', { name: /Salvar preferências/ }));
    expect(await within(dialog).findByRole('alert')).toHaveTextContent('JSON inválido');
    await fireEvent.input(editorInput, { target: { value: '["code", "{path}"]' } });
    const terminalInput = within(dialog).getByLabelText('Argumentos do terminal (JSON)');
    await fireEvent.input(terminalInput, { target: { value: '["wt", "-d", "{path}"]' } });
    await userEvent.click(within(dialog).getByRole('button', { name: /Salvar preferências/ }));
    await waitFor(() =>
      expect(setPreference).toHaveBeenCalledWith('shortcut.editor.argv', '["code", "{path}"]'),
    );
    expect(setPreference).toHaveBeenCalledWith('shortcut.terminal.argv', '["wt", "-d", "{path}"]');
  });

  it('exibe botão de atualização na sidebar, abre o diálogo com notas e trata erro/nova tentativa', async () => {
    const checkForUpdate = vi.fn(async () => ({
      version: '0.2.0',
      currentVersion: '0.1.0',
      date: '2027-01-01T12:00:00Z',
      body: '- Novo sistema de atualização automática\n- Correções gerais',
    }));
    let attempts = 0;
    const installUpdate = vi.fn(async () => {
      attempts += 1;
      if (attempts === 1) throw new Error('Conexão interrompida.');
    });
    const bindings = createBindings({ checkForUpdate, installUpdate });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });

    const updateButton = await screen.findByRole('button', { name: 'Atualização disponível: v0.2.0' });
    await userEvent.click(updateButton);

    const dialog = await screen.findByRole('dialog', { name: 'Atualização disponível' });
    expect(within(dialog).getByText('v0.1.0')).toBeInTheDocument();
    expect(within(dialog).getByText('v0.2.0')).toBeInTheDocument();
    expect(await within(dialog).findByText('Novo sistema de atualização automática')).toBeInTheDocument();

    await userEvent.click(within(dialog).getByRole('button', { name: /Atualizar e reiniciar/ }));
    expect(await within(dialog).findByRole('alert')).toHaveTextContent('Conexão interrompida.');

    await userEvent.click(within(dialog).getByRole('button', { name: /Tentar novamente/ }));
    await waitFor(() => expect(installUpdate).toHaveBeenCalledTimes(2));
  });

  it('permite verificar atualizações manualmente em Preferências e ignora falha silenciosa na inicialização', async () => {
    const checkForUpdate = vi
      .fn<() => Promise<null>>()
      .mockRejectedValueOnce(new Error('Sem internet'))
      .mockResolvedValueOnce(null);
    const bindings = createBindings({ checkForUpdate });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });

    expect(screen.queryByRole('button', { name: /Atualização disponível/ })).not.toBeInTheDocument();
    expect(screen.queryByText(/Sem internet/)).not.toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: /Preferências/ }));
    const dialog = await screen.findByRole('dialog', { name: 'Preferências' });
    expect(await within(dialog).findByText('JysNexus v0.2.0')).toBeInTheDocument();

    await userEvent.click(within(dialog).getByRole('button', { name: /Verificar atualizações/ }));
    expect(await within(dialog).findByText('Você já está na versão mais recente.')).toBeInTheDocument();
  });

  it('navega pelo Catálogo Oficial, filtra por categoria e instala localmente com confirmação', async () => {
    const installOfficialTool = vi.fn(mockApi.installOfficialTool);
    const pickFolder = vi.fn(async () => 'D:/MinhasFerramentas');
    const bindings = createBindings({ installOfficialTool, pickFolder });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });

    await userEvent.click(screen.getByRole('button', { name: 'Catálogo Oficial' }));
    expect(await screen.findByRole('heading', { name: 'Catálogo Oficial' })).toBeInTheDocument();
    expect(screen.getByText('Scriptorium')).toBeInTheDocument();
    expect(screen.getByText('Diakosmo')).toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: 'Ferramentas CLI' }));
    expect(screen.getByText('Scriptorium')).toBeInTheDocument();
    expect(screen.queryByText('Diakosmo')).not.toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: 'Todas' }));
    await userEvent.type(screen.getByPlaceholderText('Buscar no catálogo oficial…'), 'diakosmo');
    expect(screen.getByText('Diakosmo')).toBeInTheDocument();
    expect(screen.queryByText('Scriptorium')).not.toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: /Instalar localmente/ }));
    const modal = await screen.findByRole('dialog', { name: 'Instalar Diakosmo' });
    await userEvent.click(within(modal).getByRole('button', { name: /Escolher pasta/ }));
    expect(within(modal).getByText('D:/MinhasFerramentas/diakosmo')).toBeInTheDocument();

    await userEvent.click(within(modal).getByRole('button', { name: /Confirmar instalação/ }));
    await waitFor(() =>
      expect(installOfficialTool).toHaveBeenCalledWith({
        toolId: 'diakosmo',
        targetParentDir: 'D:/MinhasFerramentas',
      }),
    );

    expect(await screen.findByText('Instalada')).toBeInTheDocument();
    await userEvent.click(screen.getByRole('button', { name: /Abrir no catálogo/ }));
    expect(await screen.findByRole('heading', { name: /Diakosmo/ })).toBeInTheDocument();
  });

  it('exibe a visão global Onde está ativo com filtros de agente/estado, bloqueio de MCP indisponível e ações', async () => {
    await mockApi.applyMcpConfig('exemplo-mcp', 'cursor');
    render(App);
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });

    await userEvent.click(screen.getByRole('button', { name: 'Onde está ativo' }));
    expect(await screen.findByRole('heading', { name: 'Onde está ativo' })).toBeInTheDocument();
    expect(await screen.findByText('Exemplo MCP')).toBeInTheDocument();

    // Filtrar por Claude Code mostra que MCP é indisponível com explicação
    const agentGroup = screen.getByRole('group', { name: 'Filtrar por agente' });
    await userEvent.click(within(agentGroup).getByRole('button', { name: 'Claude Code' }));
    expect(
      await screen.findByText(/Claude Code compartilha \.mcp\.json com GitHub Copilot/i),
    ).toBeInTheDocument();

    // Filtrar por estado Ativas mostra Cursor ativo
    await userEvent.click(within(agentGroup).getByRole('button', { name: 'Todos' }));
    const stateGroup = screen.getByRole('group', { name: 'Filtrar por estado' });
    await userEvent.click(within(stateGroup).getByRole('button', { name: 'Ativas' }));
    expect(screen.getByText('.cursor/mcp.json')).toBeInTheDocument();

    // Remover diretamente com confirmação
    await userEvent.click(screen.getByRole('button', { name: /^Remover$/ }));
    const confirm = await screen.findByRole('dialog', { name: 'Remover MCP do Cursor' });
    await userEvent.click(within(confirm).getByRole('button', { name: 'Confirmar' }));
    await waitFor(() =>
      expect(screen.getByText('Nenhuma integração correspondente')).toBeInTheDocument(),
    );
  });

  it('permite editar argumentos na confirmação, restaurar padrão, alternar histórico e copiar logs', async () => {
    const runToolAction = vi.fn(mockApi.runToolAction);
    const writeText = vi.fn(async (_text: string) => {});
    Object.defineProperty(navigator, 'clipboard', {
      value: { writeText },
      configurable: true,
    });
    const bindings = createBindings({ runToolAction });
    await openTool('Exemplo CLI', bindings);

    await userEvent.click(screen.getAllByRole('button', { name: /Rodar saudação/ })[0]);
    const confirm = await screen.findByRole('dialog', { name: /Confirmar execução/ });
    const argsInput = within(confirm).getByLabelText('Argumentos do comando');
    expect(argsInput).toHaveValue('main.py --nome mundo');

    await userEvent.clear(argsInput);
    await userEvent.type(argsInput, '--help');
    expect(within(confirm).getByText('python --help')).toBeInTheDocument();

    await userEvent.click(within(confirm).getByRole('button', { name: /Restaurar padrão/ }));
    expect(argsInput).toHaveValue('main.py --nome mundo');

    await userEvent.clear(argsInput);
    await userEvent.type(argsInput, '--version');
    await userEvent.click(within(confirm).getByRole('button', { name: 'Confirmar' }));

    await waitFor(() =>
      expect(runToolAction).toHaveBeenCalledWith({
        toolId: 'exemplo-cli',
        action: 'run',
        argsOverride: ['--version'],
      }),
    );

    expect(await screen.findByText(/\(python --version\)/)).toBeInTheDocument();

    // Segunda execução para validar histórico e cópia de logs
    await userEvent.click(screen.getAllByRole('button', { name: /Rodar saudação/ })[0]);
    const secondConfirm = await screen.findByRole('dialog', { name: /Confirmar execução/ });
    await userEvent.click(within(secondConfirm).getByRole('button', { name: 'Confirmar' }));
    expect(await screen.findByText(/\(python main\.py --nome mundo\)/)).toBeInTheDocument();

    const historySelect = screen.getByLabelText('Histórico de execuções') as HTMLSelectElement;
    expect(historySelect.options).toHaveLength(2);
    await userEvent.selectOptions(historySelect, historySelect.options[1].value);
    expect(await screen.findByText(/\(python --version\)/)).toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: /Copiar logs/ }));
    await waitFor(() => expect(writeText).toHaveBeenCalled());
    expect(writeText.mock.calls[0][0]).toContain('[OUT]');
  });

  it('gerencia pastas vigiadas em Preferências e importa subpastas em lote', async () => {
    const pickFolder = vi
      .fn<() => Promise<string | null>>()
      .mockResolvedValueOnce('C:/Vigiadas/Extras')
      .mockResolvedValueOnce('C:/Lote');
    const addWatchedFolder = vi.fn(mockApi.addWatchedFolder);
    const removeWatchedFolder = vi.fn(mockApi.removeWatchedFolder);
    const addToolsBatch = vi.fn(mockApi.addToolsBatch);
    const bindings = createBindings({
      pickFolder,
      addWatchedFolder,
      removeWatchedFolder,
      addToolsBatch,
    });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });

    await userEvent.click(screen.getByRole('button', { name: /Preferências/ }));
    const prefsDialog = await screen.findByRole('dialog', { name: 'Preferências' });
    await userEvent.click(within(prefsDialog).getByRole('button', { name: /Adicionar pasta/ }));
    await waitFor(() => expect(addWatchedFolder).toHaveBeenCalledWith('C:/Vigiadas/Extras'));
    expect(await within(prefsDialog).findByText('C:/Vigiadas/Extras')).toBeInTheDocument();

    await userEvent.click(
      within(prefsDialog).getByRole('button', { name: 'Remover pasta vigiada C:/Vigiadas/Extras' }),
    );
    await waitFor(() => expect(removeWatchedFolder).toHaveBeenCalledWith('C:/Vigiadas/Extras'));
    await userEvent.click(within(prefsDialog).getByRole('button', { name: 'Fechar diálogo' }));

    // Importação em lote via Adicionar ferramenta
    await userEvent.click(screen.getByRole('button', { name: /Adicionar ferramenta/ }));
    const addDialog = await screen.findByRole('dialog', { name: 'Adicionar ferramenta' });
    await userEvent.click(within(addDialog).getByRole('button', { name: /Importar em lote/ }));

    const batchDialog = await screen.findByRole('dialog', { name: 'Importar ferramentas em lote' });
    await userEvent.click(within(batchDialog).getByRole('button', { name: /Escolher pasta/ }));
    expect(await within(batchDialog).findByText('ferramenta-alpha')).toBeInTheDocument();
    expect(within(batchDialog).getByText('skill-beta')).toBeInTheDocument();

    await userEvent.click(within(batchDialog).getByLabelText('Selecionar Util Gamma'));
    await userEvent.click(
      within(batchDialog).getByRole('button', { name: /Importar selecionadas \(2\)/ }),
    );

    await waitFor(() => expect(addToolsBatch).toHaveBeenCalledOnce());
    expect(await screen.findByRole('button', { name: 'Abrir Ferramenta Alpha' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Abrir Skill Beta' })).toBeInTheDocument();
  });

  it('exporta, inspeciona e importa backup em Preferências nos modos mesclar e substituir', async () => {
    await mockApi.installOfficialTool({ toolId: 'scriptorium' });
    const exportBackup = vi.fn(mockApi.exportBackup);
    const inspectBackup = vi.fn(mockApi.inspectBackup);
    const importBackup = vi.fn(mockApi.importBackup);
    const bindings = createBindings({ exportBackup, inspectBackup, importBackup });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });

    await userEvent.click(screen.getByRole('button', { name: /Preferências/ }));
    const dialog = await screen.findByRole('dialog', { name: 'Preferências' });

    await userEvent.click(within(dialog).getByRole('button', { name: /Exportar backup/ }));
    await waitFor(() => expect(exportBackup).toHaveBeenCalledOnce());
    expect(await within(dialog).findByText(/Backup exportado: 1 ferramenta/)).toBeInTheDocument();

    await userEvent.click(within(dialog).getByRole('button', { name: /Importar backup/ }));
    await waitFor(() => expect(inspectBackup).toHaveBeenCalledOnce());
    expect(await within(dialog).findByText('Resumo do backup selecionado')).toBeInTheDocument();
    expect(within(dialog).getByText(/1 ID\(s\) já existente\(s\): scriptorium/)).toBeInTheDocument();

    await userEvent.click(within(dialog).getByLabelText(/Substituir/));
    await userEvent.click(within(dialog).getByRole('button', { name: /Aplicar backup/ }));
    await waitFor(() =>
      expect(importBackup).toHaveBeenCalledWith(
        'C:/Users/JysNexus/Backups/jysnexus-backup.json',
        'replace',
      ),
    );
    expect(await within(dialog).findByText(/Backup importado: 1 ferramenta/)).toBeInTheDocument();
  });

  it('oferece ações práticas em Problemas para relocalizar, remover, abrir pasta e ver ferramenta', async () => {
    const pickFolder = vi.fn(async () => 'D:/NovaPasta/exemplo-app');
    const relocateTool = vi.fn(mockApi.relocateTool);
    const openPathFolder = vi.fn(mockApi.openPathFolder);
    const removeTool = vi.fn(mockApi.removeTool);
    const baseSnapshot = await mockApi.listTools();
    const issueSnapshot = {
      ...baseSnapshot,
      issues: [
        {
          severity: 'warning' as const,
          code: 'missing_path',
          message: 'A pasta cadastrada não existe no disco.',
          toolId: 'exemplo-app',
          path: 'tools/exemplo-app',
        },
        {
          severity: 'error' as const,
          code: 'invalid_json',
          message: 'JSON malformado no manifesto.',
          toolId: 'exemplo-cli',
          path: 'tools/exemplo-cli/jys.json',
        },
      ],
    };
    const listTools = vi.fn(async () => issueSnapshot);
    const bindings = createBindings({
      listTools,
      pickFolder,
      relocateTool,
      openPathFolder,
      removeTool,
    });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });

    await userEvent.click(screen.getByRole('button', { name: /Problemas/ }));
    expect(await screen.findByText('missing_path')).toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: /Relocalizar pasta/ }));
    await waitFor(() =>
      expect(relocateTool).toHaveBeenCalledWith('exemplo-app', 'D:/NovaPasta/exemplo-app'),
    );

    await userEvent.click(screen.getByRole('button', { name: /Remover do catálogo/ }));
    const confirm = await screen.findByRole('dialog', { name: 'Remover do catálogo' });
    await userEvent.click(within(confirm).getByRole('button', { name: 'Confirmar remoção' }));
    await waitFor(() => expect(removeTool).toHaveBeenCalledWith('exemplo-app'));

    await userEvent.click(screen.getByRole('button', { name: /Abrir pasta/ }));
    await waitFor(() => expect(openPathFolder).toHaveBeenCalledWith('tools/exemplo-cli/jys.json'));

    await userEvent.click(screen.getByRole('button', { name: /Ver ferramenta/ }));
    expect(await screen.findByRole('heading', { name: /Exemplo CLI/ })).toBeInTheDocument();
  });

  it('ordena ferramentas no catálogo e suporta atalhos Ctrl+, e Ctrl+Shift+R', async () => {
    const rescanTools = vi.fn(mockApi.rescanTools);
    const bindings = createBindings({ rescanTools });
    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });

    const sortSelect = screen.getByLabelText('Ordenar por');
    await userEvent.selectOptions(sortSelect, 'type');
    const buttonsByType = screen
      .getAllByRole('button', { name: /^Abrir Exemplo / })
      .map((btn) => btn.getAttribute('aria-label'));
    expect(buttonsByType[0]).toBe('Abrir Exemplo App');

    await userEvent.selectOptions(sortSelect, 'name');
    const buttonsByName = screen
      .getAllByRole('button', { name: /^Abrir Exemplo / })
      .map((btn) => btn.getAttribute('aria-label'));
    expect(buttonsByName).toEqual([
      'Abrir Exemplo App',
      'Abrir Exemplo CLI',
      'Abrir Exemplo MCP',
      'Abrir Exemplo Skill',
    ]);

    fireEvent.keyDown(window, { key: 'r', ctrlKey: true, shiftKey: true });
    await waitFor(() => expect(rescanTools).toHaveBeenCalledOnce());

    fireEvent.keyDown(window, { key: ',', ctrlKey: true });
    expect(await screen.findByRole('dialog', { name: 'Preferências' })).toBeInTheDocument();
  });

  it('exibe fonte Notas da ficha e estado vazio explícito para DocSource notes/none', async () => {
    const readToolDoc = vi
      .fn()
      .mockResolvedValueOnce({
        toolId: 'exemplo-app',
        source: 'notes' as const,
        content: 'Notas internas da ferramenta.',
      })
      .mockResolvedValueOnce({
        toolId: 'exemplo-cli',
        source: 'none' as const,
        content: '',
      });
    const bindings = createBindings({ readToolDoc });

    render(App, { props: { bindings } });
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });

    await userEvent.click(screen.getByRole('button', { name: 'Abrir Exemplo App' }));
    await userEvent.click(await screen.findByRole('tab', { name: 'Documentação' }));
    expect(await screen.findByText('Fonte: Notas da ficha')).toBeInTheDocument();
    expect(screen.getByText('Notas internas da ferramenta.')).toBeInTheDocument();
    expect(screen.queryByText(/Fonte: gerada/)).not.toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: 'Voltar ao catálogo' }));
    await userEvent.click(screen.getByRole('button', { name: 'Abrir Exemplo CLI' }));
    await userEvent.click(await screen.findByRole('tab', { name: 'Documentação' }));
    expect(await screen.findByText('Sem documentação disponível')).toBeInTheDocument();
    expect(screen.queryByText(/Fonte: gerada/)).not.toBeInTheDocument();
  });

  it('mantém foco no ModalFrame incluindo botão Fechar em KeyboardHelp e restaura foco ao fechar', async () => {
    render(App);
    await screen.findByRole('heading', { name: 'Todas as ferramentas' });

    const helpTrigger = screen.getByRole('button', { name: 'Atalhos de teclado' });
    helpTrigger.focus();
    await userEvent.click(helpTrigger);

    const dialog = await screen.findByRole('dialog', { name: 'Atalhos de teclado' });
    const closeBtn = within(dialog).getByRole('button', { name: 'Fechar diálogo' });
    const okBtn = within(dialog).getByRole('button', { name: 'Entendi' });
    expect(okBtn).toHaveFocus();

    await userEvent.tab();
    expect(closeBtn).toHaveFocus();

    await userEvent.click(closeBtn);
    await waitFor(() =>
      expect(screen.queryByRole('dialog', { name: 'Atalhos de teclado' })).not.toBeInTheDocument(),
    );
    await waitFor(() => expect(helpTrigger).toHaveFocus());
  });
});
