# Arquitetura — JysNexus (v0.3.0 — Catálogo v2)

Contrato da ficha: [`docs/jys-json.md`](jys-json.md) · Schema: [`docs/jys.schema.json`](jys.schema.json) · Planos concluídos: [`docs/historico/`](historico/).

## 1. Princípios

1. **Só um catálogo:** o JysNexus nunca dita como uma ferramenta é criada ou executada. Toda ferramenta continua independente, em qualquer linguagem e em qualquer pasta do computador.
2. **Core puro:** toda regra de negócio mora em `crates/core` (`jysnexus-core`), sem dependência de Tauri, pronto para reutilização em um futuro servidor web.
3. **Sem alterar a pasta da ferramenta:** se houver `jys.json`, o Nexus lê de lá; se não houver (inclusive para ferramentas instaladas pelo Catálogo Oficial ou importadas em lote), salva a ficha externamente em `<data_dir>/catalog.json`.
4. **Humano no controle:** ações que executam comandos pedem confirmação simples mostrando executável, argumentos (editáveis via `argsOverride` sem alterar `argv[0]` nem `cwd`) e diretório; integrações MCP/Skill e importação de backup exigem confirmação explícita e nunca sobrescrevem arquivos sem permissão.
5. **Resiliência:** a janela abre sem esperar varredura; fichas inválidas ou pastas ausentes viram itens acionáveis em "Problemas" sem derrubar o app.

## 2. Camadas

```text
app/ (Svelte 5 + TS)          UI densa tema escuro · app/src/lib/api.ts (único ponto de invoke/listen)
        │ comandos e eventos Tauri
src-tauri/ (casca fina)       AppState(Core) · comandos async · eventos · dialog · opener · updater · paths
        │ chamadas Rust
crates/core/ (jysnexus-core)  model · manifest · catalog · discovery · watcher · official_store ·
                              backup · execution · state (SQLite) · integrations · organization · paths
```

### Módulos de `crates/core`

| Módulo | Responsabilidade |
| --- | --- |
| `model` | Tipos do domínio (`CoreConfig`, `ToolCard`, `Tool`, `ToolSource` com `Watched`, `Agent` com 5 variantes, `RunActionRequest` com `args_override`, `OfficialCatalogView`, `ToolActivationSummary`, `BatchInspection`, `BackupSummary`, `BackupImportResult`, `CoreEvent`). |
| `manifest` | Parse e validação leve de `jys.json` v2 (apenas `id`, `name`, `type` obrigatórios; aceita campos extras e v1 legado) e `validate_argv` (1–64 tokens, sem NUL, até 1024 caracteres). |
| `catalog` | Registro em `<data_dir>/catalog.json` (`entries` + `watchedFolders` com limite `MAX_WATCHED_FOLDERS = 16`), escrita atômica, CRUD, `add_entries_batch`, `relocate_entry` e gestão de pastas vigiadas. |
| `discovery` | Combina `<data_dir>/catalog.json`, `<workspace>/tools/` (1 e 2 níveis com guarda de `jys.json` no nível 1 e `seen_dirs` canônico) e subpastas diretas de `watchedFolders` (`ToolSource::Watched`); lê `README.md`/`SKILL.md`; inspeciona pastas (`inspect_folder`) e subpastas em lote (`inspect_batch_folder`, até 200 candidatas). |
| `watcher` | `spawn_multi_watcher` observa `<workspace>/tools/` (recursivo), raiz + subpastas imediatas de até 16 pastas vigiadas (filtrando `.git`, `node_modules`, `target`, `__pycache__`, `.tmp`, `~`), além de `.jysnexus/organization.json` (debounce 250 ms). |
| `official_store` | Lê `<official_tools_dir>/catalog.json` (`OfficialCatalogFile`, `schemaVersion: 1`), cruza status instalado/versão (`installedVersion`, `updateAvailable`), instala em `<data_dir>/installed-tools/<category>/<id>` (ou pasta escolhida) e atualiza cópias externas via staging/backup com rollback, sem gravar `jys.json`. |
| `backup` | Exporta, valida/inspeciona integralmente em memória e importa `JysNexusBackup` v1 (limite `MAX_BACKUP_BYTES = 16 MiB`) cobrindo `catalog` (entradas + `watchedFolders`), `organization` e preferências selecionadas (`shortcut.editor.argv`, `shortcut.terminal.argv`, `sidebar.collapsed`) nos modos `merge` ou `replace`. |
| `execution` | `RunManager` (tokio) sem shell implícito, árvore isolada (Job Object / grupo de processos), limite de 8 execuções simultâneas, `args_override` mantendo `argv[0]` e `cwd` originais antes de `validate_argv`, truncamento em 20.000 linhas e parada segura. |
| `state` | SQLite (`rusqlite` bundled, WAL, `user_version = 4`): `preferences`, `runs`, `run_logs`, `integrations` (ledger multi-projeto com PK `(agent, kind, tool_id, target_path)` para os 5 agentes), `recent_tools` e `list_runs_for_tool` (até 50 execuções recentes por ferramenta). |
| `integrations` | MCP (merge seguro JSON/JSONC via `jsonc-parser` para OpenCode, GitHub Copilot e Cursor; retorna `ActivationNotAllowed` para Claude Code e Agentes `.agents`), Skill (link/junction ou cópia para os 5 agentes), `list_all_activations` (matriz global incluindo órfãos no ledger), seleção de projeto de destino (`integration.workspace_dir` + histórico recente) e `remove_orphan_integration` validando o ledger antes de limpar. |
| `organization` | Curadoria versionável em `.jysnexus/organization.json` (status, coleções, tags, favoritos, página estendida, relações `uses`/`usedBy`, órfãos) e busca `Ctrl+K`. |
| `paths` | Normalização segura de caminhos (`safe_join_within`, `is_valid_relative_path`, `atomic_write_file`) e resolução de `argv[0]`. |

### Casca `src-tauri` e Interface `app`

- **`src-tauri/`:**
  - `paths.rs`: resolve `workspace_dir`/`tools_dir` (`JYSNEXUS_HOME`, preferência `workspace_root`, raiz do repo em debug, `cwd`, fallback `data_dir/workspace`) e `official_tools_dir` na seguinte precedência:
    1. Variável `JYSNEXUS_OFFICIAL_TOOLS_DIR` (se não vazia);
    2. `<resource_dir>/official-tools` (se contiver `catalog.json`);
    3. `<repo_root>/tools` em debug (se contiver `catalog.json`);
    4. Fallback `<workspace_dir>/tools` (se contiver `catalog.json`).
  - `tauri.conf.json`: mapeia `bundle.resources` explicitamente para `official-tools/` (`../tools/catalog.json`, `../tools/skills/`, `../tools/cli/`) e limpa eventuais `__pycache__`/`*.pyc`/`*.pyo` em `tools/` no `beforeBuildCommand`.
  - `commands.rs`, `updater.rs` e `lib.rs`: expõem os comandos assíncronos espelhados em `app/src/lib/api.ts`, encaminham eventos (`workspace://changed`, `organization://changed`, `run://log`, `run://status`, `updater://progress`) e encerram execuções/watchers no fechamento (`core.shutdown()`).
  - **Comandos expostos:**
    - Catálogo: `ping`, `list_tools`, `rescan_tools`, `read_tool_doc`, `pick_folder`, `inspect_folder`, `add_tool`, `update_tool_card`, `remove_tool`.
    - Catálogo Oficial: `list_official_catalog`, `install_official_tool`, `update_official_tool`.
    - Execução e logs: `open_tool_action`, `run_tool_action`, `stop_run`, `get_run_logs`, `get_latest_run`, `list_tool_runs`.
    - Integrações: `get_integration_workspace`, `set_integration_workspace`, `list_activations`, `list_all_activations`, `apply_mcp_config`, `remove_mcp_config`, `install_skill`, `copy_skill`, `remove_skill`, `remove_orphan_integration`.
    - Pastas vigiadas, lote e diagnóstico: `list_watched_folders`, `add_watched_folder`, `remove_watched_folder`, `inspect_batch_folder`, `add_tools_batch`, `relocate_tool`, `open_path_folder`.
    - Organização, busca, atalhos e preferências: `get_preferences`, `set_preference`, `get_organization`, `update_tool_meta`, `update_tool_page`, `set_tool_relations`, `create_collection`, `update_collection`, `delete_collection`, `relink_orphan`, `delete_orphan`, `get_recent_tools`, `mark_tool_opened`, `search_catalog`, `open_tool_folder`, `open_tool_editor`, `open_tool_terminal`, `pick_executable_file`.
    - Arquivos nativos, backup e updater: `pick_save_file`, `pick_open_file`, `export_backup`, `inspect_backup`, `import_backup`, `get_app_version`, `check_for_update`, `install_update`.
- **`app/`:** usa Svelte 5 (runes), TypeScript estrito, `lucide-svelte` e tokens em `app/src/styles/tokens.css` (ver [`DESIGN.md`](../DESIGN.md)). Logs são texto puro com buffer limitado na UI (5.000 linhas); Markdown é renderizado com sanitização (`dompurify`).

## 3. Armazenamento e caminhos

`data_dir`: `%APPDATA%/com.jysnexus.app` (Windows) · `~/.local/share/com.jysnexus.app` (Linux).

```text
<data_dir>/jysnexus.db                         SQLite local (preferências, execuções, logs, ledger, recentes)
<data_dir>/catalog.json                        Registro local (entradas externas/internas + watchedFolders — fora do git)
<data_dir>/installed-tools/<category>/<id>/    Destino padrão ao instalar ferramentas pelo Catálogo Oficial
<workspace>/.jysnexus/organization.json        Curadoria portátil por tool_id (versionável no git)
<workspace>/tools/                             Índice oficial (catalog.json + skills/ + cli/) e auto-descoberta opcional (1 ou 2 níveis com jys.json)
```

## 4. Fluxos principais

- **Adicionar ferramenta e importação em lote:**
  - Fluxo unitário: usuário escolhe pasta (`pick_folder`) → `inspect_folder` lê em modo somente leitura (`jys.json`, `README.md`, `SKILL.md`) → `add_tool` registra como `internal` (se tem `jys.json` e usuário optou por manter) ou `external` (ficha salva em `catalog.json` sem tocar na pasta). `remove_tool` remove apenas o registro, nunca a pasta do disco.
  - Fluxo em lote (`BatchImportDialog`): `inspect_batch_folder` varre subpastas imediatas (até 200 candidatas, ignorando ocultas/sistema e pastas já catalogadas) → usuário revisa/edita e `add_tools_batch` registra atomicamente em `catalog.json`.
- **Pastas vigiadas (`watchedFolders`):** adicionadas/removidas em Preferências (até 16 raízes). O `scan_catalog` descobre subpastas imediatas com `jys.json` como `ToolSource::Watched` e `Core` atualiza o `spawn_multi_watcher` imediatamente após `add_watched_folder`, `remove_watched_folder` e `import_backup`.
- **Catálogo Oficial:** `list_official_catalog` lê `tools/catalog.json` (sem falhar caso ausente) e indica ferramentas já instaladas. `install_official_tool` verifica duplicatas antes de copiar, recusa sobrescrever destino existente (`IntegrationConflict`), ignora `.git`/`__pycache__`/`*.pyc`/`*.pyo`, registra em `catalog.json` sem gravar `jys.json` na pasta instalada e faz rollback em caso de falha.
- **Execução de comandos (`actions.run`, `actions.install.command`, `actions.open.command`):** sempre `argv` direto (nunca `cmd`, `powershell` ou `sh -c`), com diálogo de confirmação mostrando executável fixo, campo de argumentos editável (`argsOverride`) e `cwd`. `actions.open.path` abre arquivo/pasta/URL pelo opener do sistema. Logs ficam persistidos no SQLite e consultáveis pelo histórico recente (até 50 execuções).
- **Integrações MCP e Skill (5 agentes + "Onde está ativo"):**
  - **MCP:** OpenCode (`.opencode/opencode.json[c]` → `mcp.servers.<key>`), GitHub Copilot (`.mcp.json` → `mcpServers.<key>`) e Cursor (`.cursor/mcp.json` → `mcpServers.<key>`). Claude Code e Agentes (`.agents`) retornam `available: false` e `ActivationNotAllowed` para MCP (evitando conflito de dois ledgers sobre `.mcp.json`). Merge preserva comentários e chaves existentes; conflitos retornam `IntegrationConflict` sem escrever. Remoção só apaga entradas registradas no ledger (`integrations`).
  - **Skill:** instala via link/junction ou copia para `.opencode/skills/<id>` (OpenCode), `.github/skills/<id>` (GitHub Copilot), `.cursor/skills/<id>` (Cursor), `.claude/skills/<id>` (Claude Code), `.agents/skills/<id>` (Agentes `.agents`) ou pasta escolhida, sem sobrescrever destinos existentes.
  - **Visão global:** `list_all_activations` alimenta a tela "Onde está ativo", exibindo ativações por agente e eventuais registros órfãos do ledger.
- **Backup e portabilidade:** `export_backup` grava JSON único atomicamente sob travas na ordem canônica `catalog_lock` → `organization_lock`; `inspect_backup` valida integralmente em memória e resume conflitos/caminhos ausentes antes de escrever; `import_backup` aplica `merge` (sem sobrescrever conflitos) ou `replace` (substituição atômica com rollback de catálogo se falhar a organização) e reconfigura o watcher.
- **Diagnóstico prático em "Problemas":** `relocate_tool` atualiza o caminho de ferramentas com `missing_path` preservando ficha e organização; `resolve_issue_folder` resolve caminhos relativos ao workspace ou absolutos para `open_path_folder`.
- **Organização e busca (`Ctrl+K`):** busca case-insensitive e sem acentos no core cobrindo metadados, tags, página de organização e documentação (`README.md`/`SKILL.md`). Itens arquivados ficam ocultos por padrão.

## 5. Verificação

- **Core:** `cargo test -p jysnexus-core` (sem depender de Tauri, rede ou serviços externos).
- **Interface:** `npm run check`, `npm run test`, `npm run build`.
- **Workspace / Bundle:** `cargo check --workspace`, `cargo test --workspace`, `npm run tauri build`.
