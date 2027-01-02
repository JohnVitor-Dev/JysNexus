import { beforeEach, describe, expect, it } from 'vitest';
import { api, errorMessage, isCoreError } from '../src/lib/api';
import { mockApi, resetMockState } from '../src/lib/mock';
import {
  activationStateLabels,
  agentLabels,
  agentValues,
  formatArgv,
  formatDateTime,
  formatRunSummary,
  parseCommandInput,
  toolSourceLabels,
} from '../src/lib/presentation';

describe('api: erros do core', () => {
  it('reconhece o payload { code, message }', () => {
    const payload = { code: 'program_not_found', message: 'programa não encontrado' };
    expect(isCoreError(payload)).toBe(true);
    expect(errorMessage(payload)).toBe('programa não encontrado');
  });

  it('trata Error, string e valores desconhecidos', () => {
    expect(errorMessage(new Error('falhou'))).toBe('falhou');
    expect(errorMessage('texto simples')).toBe('texto simples');
    expect(errorMessage(42)).toBe('Erro inesperado.');
    expect(isCoreError({ code: 1, message: 'x' })).toBe(false);
  });
});

describe('api & mock: paridade e novos contratos v0.2.0', () => {
  beforeEach(() => resetMockState());

  it('espelha todos os comandos de api em mockApi sem fallback para invoke', () => {
    const apiKeys = Object.keys(api) as Array<keyof typeof api>;
    expect(apiKeys).toEqual(
      expect.arrayContaining([
        'listOfficialCatalog',
        'installOfficialTool',
        'listAllActivations',
        'listToolRuns',
        'listWatchedFolders',
        'addWatchedFolder',
        'removeWatchedFolder',
        'inspectBatchFolder',
        'addToolsBatch',
        'relocateTool',
        'openPathFolder',
        'pickSaveFile',
        'pickOpenFile',
        'exportBackup',
        'inspectBackup',
        'importBackup',
      ]),
    );
    for (const key of apiKeys) {
      expect(typeof mockApi[key]).toBe('function');
      expect(mockApi[key]).not.toBe(api[key]);
    }
  });

  it('lista e instala ferramentas do Catálogo Oficial sem duplicatas', async () => {
    const catalog = await mockApi.listOfficialCatalog();
    expect(catalog.available).toBe(true);
    expect(catalog.categories.map((c) => c.id)).toEqual(['skills', 'cli']);
    expect(catalog.items.map((item) => item.card.id)).toEqual([
      'design-ux-global',
      'diakosmo',
      'isidore-curator',
      'scriptorium',
    ]);
    expect(catalog.items.every((item) => !item.installed)).toBe(true);

    const installed = await mockApi.installOfficialTool({ toolId: 'scriptorium' });
    expect(installed.source).toBe('external');
    expect(installed.dir).toBe('C:/Users/JysNexus/installed-tools/cli/scriptorium');

    const custom = await mockApi.installOfficialTool({
      toolId: 'diakosmo',
      targetParentDir: 'D:/MinhasSkills/',
    });
    expect(custom.dir).toBe('D:/MinhasSkills/diakosmo');

    const updatedCatalog = await mockApi.listOfficialCatalog();
    const scriptoriumItem = updatedCatalog.items.find((item) => item.card.id === 'scriptorium');
    expect(scriptoriumItem?.installed).toBe(true);
    expect(scriptoriumItem?.installedDir).toBe('C:/Users/JysNexus/installed-tools/cli/scriptorium');

    await expect(mockApi.installOfficialTool({ toolId: 'scriptorium' })).rejects.toMatchObject({
      code: 'already_exists',
    });
  });

  it('suporta 5 agentes, bloqueia MCP em Claude/Agents e lista ativações globais', async () => {
    const mcpStatuses = await mockApi.listActivations('exemplo-mcp');
    expect(mcpStatuses).toHaveLength(10);
    expect(mcpStatuses.filter((s) => s.kind === 'mcp' && s.available).map((s) => s.agent)).toEqual([
      'opencode',
      'copilot',
      'cursor',
    ]);
    const claudeMcp = mcpStatuses.find((s) => s.agent === 'claude' && s.kind === 'mcp');
    expect(claudeMcp?.available).toBe(false);
    expect(claudeMcp?.targetPath).toBeNull();

    await expect(mockApi.applyMcpConfig('exemplo-mcp', 'claude')).rejects.toMatchObject({
      code: 'activation_not_allowed',
    });
    await expect(mockApi.removeMcpConfig('exemplo-mcp', 'agents')).rejects.toMatchObject({
      code: 'activation_not_allowed',
    });

    const cursorMcp = await mockApi.applyMcpConfig('exemplo-mcp', 'cursor');
    expect(cursorMcp.state).toBe('active');
    expect(cursorMcp.targetPath).toBe('.cursor/mcp.json');

    const agentsSkill = await mockApi.installSkill('exemplo-skill', 'agents');
    expect(agentsSkill.state).toBe('active');
    expect(agentsSkill.targetPath).toBe('.agents/skills/exemplo-skill');

    const global = await mockApi.listAllActivations();
    const mcpSummary = global.find((item) => item.toolId === 'exemplo-mcp');
    expect(mcpSummary).toMatchObject({
      toolId: 'exemplo-mcp',
      type: 'mcp',
      inCatalog: true,
    });
    expect(
      mcpSummary?.activations.find((a) => a.agent === 'cursor' && a.kind === 'mcp')?.state,
    ).toBe('active');

    // Remover ferramenta preservando ledger deve aparecer como órfã em listAllActivations
    await mockApi.removeTool('exemplo-mcp');
    const afterRemove = await mockApi.listAllActivations();
    const orphanSummary = afterRemove.find((item) => item.toolId === 'exemplo-mcp');
    expect(orphanSummary?.inCatalog).toBe(false);
    expect(orphanSummary?.activations).toHaveLength(1);
    expect(orphanSummary?.activations[0]).toMatchObject({
      agent: 'cursor',
      kind: 'mcp',
      state: 'modified',
      available: false,
      message: 'ferramenta ausente do catálogo (registro órfão no ledger)',
    });
  });

  it('assume useInternalManifest = true por padrão em addTool e addToolsBatch', async () => {
    const added = await mockApi.addTool({
      path: 'C:/projetos/default-internal',
      card: { id: 'default-internal', name: 'Default Internal', type: 'cli' },
    });
    expect(added.source).toBe('internal');

    const batchCreated = await mockApi.addToolsBatch([
      {
        path: 'C:/projetos/batch-internal',
        card: { id: 'batch-internal', name: 'Batch Internal', type: 'other' },
      },
    ]);
    expect(batchCreated[0].source).toBe('internal');
  });

  it('executa ação com argsOverride preservando program/cwd e registra histórico de execuções', async () => {
    const first = await mockApi.runToolAction({
      toolId: 'exemplo-cli',
      action: 'run',
      argsOverride: ['--help'],
    });
    expect(first.command).toEqual({ program: 'python', args: ['--help'], cwd: '.' });

    const second = await mockApi.runToolAction({
      toolId: 'exemplo-cli',
      action: 'run',
      argsOverride: [],
    });
    expect(second.command).toEqual({ program: 'python', args: [], cwd: '.' });

    await expect(
      mockApi.runToolAction({
        toolId: 'exemplo-cli',
        action: 'run',
        argsOverride: Array.from({ length: 64 }, (_, idx) => `arg-${idx}`),
      }),
    ).rejects.toMatchObject({ code: 'invalid_args' });

    const history = await mockApi.listToolRuns('exemplo-cli', 1);
    expect(history).toHaveLength(1);
    expect(history[0].id).toBe(second.id);

    const fullHistory = await mockApi.listToolRuns('exemplo-cli');
    expect(fullHistory.map((r) => r.id)).toEqual([second.id, first.id]);
  });

  it('gerencia pastas vigiadas, inspeção/importação em lote e relocalização/abertura de pasta', async () => {
    expect(await mockApi.listWatchedFolders()).toEqual([]);
    const added = await mockApi.addWatchedFolder('C:/Ferramentas/Extras/');
    expect(added).toEqual(['C:/Ferramentas/Extras']);
    // Deduplicação case-insensitive
    expect(await mockApi.addWatchedFolder('c:\\ferramentas\\extras')).toEqual(['C:/Ferramentas/Extras']);

    const batch = await mockApi.inspectBatchFolder('C:/Lote');
    expect(batch.exists).toBe(true);
    expect(batch.candidates).toHaveLength(3);
    expect(batch.skippedExisting).toBe(0);

    const created = await mockApi.addToolsBatch(
      batch.candidates.slice(0, 2).map((candidate) => ({
        path: candidate.path,
        card: candidate.suggestedCard,
        useInternalManifest: false,
      })),
    );
    expect(created).toHaveLength(2);

    const reinspected = await mockApi.inspectBatchFolder('C:/Lote');
    expect(reinspected.skippedExisting).toBe(2);
    expect(reinspected.candidates).toHaveLength(1);

    const relocated = await mockApi.relocateTool(created[0].id, 'D:/NovoCaminho/alpha');
    expect(relocated.dir).toBe('D:/NovoCaminho/alpha');
    expect(relocated.pathExists).toBe(true);

    await expect(mockApi.openPathFolder('D:/NovoCaminho/alpha')).resolves.toBeUndefined();
    await expect(mockApi.openPathFolder('C:/missing/path')).rejects.toMatchObject({
      code: 'cwd_invalid',
    });

    expect(await mockApi.removeWatchedFolder('C:/Ferramentas/Extras')).toEqual([]);
  });

  it('exporta, inspeciona e importa backup nos modos merge e replace', async () => {
    const savePath = await mockApi.pickSaveFile('meu-backup.json');
    expect(savePath).toBe('C:/Users/JysNexus/Backups/meu-backup.json');
    expect(await mockApi.pickOpenFile()).toBe('C:/Users/JysNexus/Backups/jysnexus-backup.json');

    await mockApi.installOfficialTool({ toolId: 'scriptorium' });
    await mockApi.addWatchedFolder('C:/Vigiada');
    await mockApi.createCollection({ id: 'uteis', name: 'Úteis' });
    await mockApi.setPreference('shortcut.editor.argv', '["code", "{path}"]');

    const exported = await mockApi.exportBackup(savePath!);
    expect(exported.appVersion).toBe('0.2.0');
    expect(exported.catalogEntries).toBe(1);
    expect(exported.watchedFolders).toBe(1);
    expect(exported.collections).toBe(1);

    // Inspetar no estado atual detecta conflito de ID
    const inspected = await mockApi.inspectBackup(savePath!);
    expect(inspected.conflictingToolIds).toEqual(['scriptorium']);

    // Limpar estado e importar em modo merge
    await mockApi.removeTool('scriptorium');
    await mockApi.removeWatchedFolder('C:/Vigiada');
    const merged = await mockApi.importBackup(savePath!, 'merge');
    expect(merged.addedTools).toBe(1);
    expect(merged.addedWatchedFolders).toBe(1);

    // Adicionar item extra e restaurar em modo replace
    await mockApi.installOfficialTool({ toolId: 'diakosmo' });
    const replaced = await mockApi.importBackup(savePath!, 'replace');
    expect(replaced.addedTools).toBe(1);
    const snapshot = await mockApi.listTools();
    expect(snapshot.tools.some((t) => t.id === 'scriptorium')).toBe(true);
    expect(snapshot.tools.some((t) => t.id === 'diakosmo')).toBe(false);
  });

  it('limpa todo o novo estado em resetMockState', async () => {
    await mockApi.addWatchedFolder('C:/Vigiada');
    await mockApi.installOfficialTool({ toolId: 'scriptorium' });
    await mockApi.runToolAction({ toolId: 'exemplo-cli', action: 'run' });

    resetMockState();

    expect(await mockApi.listWatchedFolders()).toEqual([]);
    expect(await mockApi.listToolRuns('exemplo-cli')).toEqual([]);
    const catalog = await mockApi.listOfficialCatalog();
    expect(catalog.items.every((item) => !item.installed)).toBe(true);
  });
});

describe('presentation: rótulos e formatação v0.2.0', () => {
  it('fornece rótulos pt-BR para ToolSource, AgentId e ActivationState', () => {
    expect(toolSourceLabels.watched).toBe('Pasta vigiada');
    expect(agentValues).toEqual(['opencode', 'copilot', 'cursor', 'claude', 'agents']);
    expect(agentLabels.cursor).toBe('Cursor');
    expect(agentLabels.claude).toBe('Claude Code');
    expect(agentLabels.agents).toBe('Agentes (.agents)');
    expect(activationStateLabels.conflict).toBe('Conflito');
  });

  it('formata datas e resumos de execução com segurança', () => {
    expect(formatDateTime('')).toBe('—');
    expect(formatDateTime('data-invalida')).toBe('data-invalida');
    const summary = formatRunSummary({
      id: 'run-1',
      toolId: 'exemplo-cli',
      action: 'run',
      command: { program: 'python', args: [], cwd: '.' },
      status: 'exited',
      exitCode: 0,
      startedAt: '2027-01-02T10:30:00Z',
      endedAt: '2027-01-02T10:30:01Z',
    });
    expect(summary).toContain('run · Concluída (código 0)');
  });

  it('preserva round-trip de formatArgv/parseCommandInput e entradas Windows digitadas por humanos', () => {
    const edgeCases: string[][] = [
      ['C:\\dir\\'],
      ["it's \"a\"\\b\\"],
      ['', 'arg'],
      ['   '],
      ['[]'],
      ['["a"]'],
      ["['a']"],
    ];
    for (const argv of edgeCases) {
      expect(parseCommandInput(formatArgv(argv))).toEqual(argv);
    }

    expect(parseCommandInput('python "C:\\Program Files\\app.py" --flag')).toEqual([
      'python',
      'C:\\Program Files\\app.py',
      '--flag',
    ]);
    expect(parseCommandInput('python C:\\tools\\script.py')).toEqual([
      'python',
      'C:\\tools\\script.py',
    ]);
  });
});
