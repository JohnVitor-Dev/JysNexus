# Verificação — JysNexus v1 (T6)

Data: 2026-12-31. Host: Windows 11, Rust stable MSVC, Node 26, Python 3.15.

## 1. Checks automatizados

| Check | Resultado |
| --- | --- |
| `cargo check --workspace` | OK (apenas o warning pré-existente de `workspace.package.authors` não usado) |
| `cargo test --workspace` | OK — 105 testes (96 do core + 9 de `src-tauri/tests/bridge.rs`), 0 falhas |
| `cargo test -p jysnexus-core` | OK — 0 falhas |
| `npm run check` | OK — 0 erros, 0 avisos |
| `npm run test` | OK — 2 arquivos, 11 testes |
| `npm run build` | OK |
| `npm run tauri build` | Ver seção 5 |

Cobertura relevante já exercitada pela suíte:

- Manifesto/discovery/watcher (T1): 4 ferramentas de exemplo válidas, todos os códigos de erro/warning, watcher real com criação/alteração/remoção/recriação de `tools/`.
- Execução/SQLite/logs/`argv[0]` (T2): aprovação por fingerprint, stdout/stderr, exit codes, argumentos literais sem shell, uma execução por ferramenta, limite global, stop de árvore de processos (filho morto), truncamento em 20.000 linhas, retenção/poda, órfãos `interrupted`, banco não travado durante execução, spawn real de executável/script relativo.
- Integrações/scaffold (T3): merge JSONC preservando comentários, conflito sem escrita, idempotência, desativação segura, arquivo malformado intacto, ativamento MCP com `argv[0]` relativo resolvido, skills via junction/symlink, 4 templates gerados e executados, scaffold sem sobrescrita.
- Ponte Tauri (T5): precedência de resolução de workspace, URL `jys-app` por SO, CSP com/sem `network`, rejeição de traversal/codificação/ids inválidos/diretórios/métodos, escape por link, round-trip do contrato camelCase de `api.ts`.

## 2. Roteiro de smoke

| Item | Resultado |
| --- | --- |
| Abertura do app sem bloquear | Binário de debug iniciado com `JYSNEXUS_HOME` em workspace temporário; processo permaneceu vivo após 5 s (janela aberta), sem crash. A abertura do `Core` roda em task assíncrona e a janela não espera a varredura. |
| Catálogo com 4 exemplos | Confirmado por `discovery` (testes) e pelo binário em smoke; 4 pastas em `tools/` copiadas para o workspace temporário. |
| Filtros, busca Ctrl+K, Problemas, detalhes | Cobertos pelos 11 testes Vitest de UI (filtros/busca, palette por teclado, formulário de args, aprovação, logs/status, toggles, scaffold). |
| Execução com aprovação, parada e logs | Cobertos pelos testes de `RunManager` + UI; contrato `start_run`/`confirm_and_start_run`/`stop_run`/`get_run_logs` exposto na ponte. |
| Tela `app` no iframe sandbox | `get_app_url` + protocolo `jys-app` validados por testes (HTML/CSS/JS/JSON, CSP sem rede e com `network`, HEAD). `exemplo-app` permanece autocontido com `sandbox="allow-scripts"`. |
| Ativar/desativar MCP e skill preservando config | Coberto por 32 testes de integração (config pré-existente, comentários, conflito, desativação). |
| Scaffold dos 4 templates | Coberto por 11 testes de scaffold (4 templates válidos, CLI/MCP executados de fato). |
| Ferramenta inválida em Problemas | Coberto pelos testes de discovery/UI. |
| Watcher criando/alterando/removendo pastas | Testes reais de watcher em diretório temporário. |
| Fechar o app encerra execuções | `RunEvent::ExitRequested`/`Exit` chama `core.shutdown()` uma única vez (`shutdown_done` atômico). |
| `npm run tauri dev` com janela visível | Não executado de forma interativa neste host; smoke limitado ao binário de debug e aos testes/checks. Registrado como pendência de validação visual manual. |

## 3. MCP de exemplo via stdio

Execução real de `python server.py` em `tools/exemplo-mcp` (JSON-RPC por linha):

- `initialize` → `serverInfo = { name: "exemplo-mcp", version: "0.1.0" }`
- `tools/list` → `["echo", "soma"]`
- `tools/call echo { texto: "oi", prefixo: "<" }` → `<oi`
- `tools/call soma { a: 2, b: 3 }` → `5`
- Encerramento limpo (exit code 0).

## 4. Ferramentas de exemplo

| Ferramenta | Manifesto | Verificação |
| --- | --- | --- |
| `exemplo-app` | `schemaVersion: 1`, `app`, `human` | HTML/JS/CSS servidos pelo protocolo com CSP sem rede |
| `exemplo-cli` | `schemaVersion: 1`, `cli`, `human+agent` | `python tools/exemplo-cli/main.py --nome Ana --maiusculas` → `OLÁ, ANA!` |
| `exemplo-mcp` | `schemaVersion: 1`, `mcp`, `agent` | Handshake, listagem e chamadas por stdio (seção 3) |
| `exemplo-skill` | `schemaVersion: 1`, `skill`, `agent` | `SKILL.md` com frontmatter validado por discovery/scaffold |

## 5. Bundle de produção

`npm run tauri build` executado neste host com sucesso (release compilado em 5m23s; MSI e NSIS gerados e verificados). Artefatos:

- Binário: `target/release/jysnexus-app.exe`
- `target/release/bundle/msi/JysNexus_0.1.0_x64_en-US.msi` (5,92 MiB)
- `target/release/bundle/nsis/JysNexus_0.1.0_x64-setup.exe` (4,37 MiB)

O binário release foi iniciado com `JYSNEXUS_HOME` apontando para workspace temporário e permaneceu vivo até ser encerrado pelo smoke (sem crash na abertura).

## 5.1 Correção pós-QA (tela `app` em branco no Windows)

O `wry`/WebView2 reverte `http://jys-app.localhost/...` para `jys-app://localhost/...` antes de chamar o handler do protocolo; o handler tratava `localhost` como id de ferramenta e respondia 404. `extract_tool_and_path` passou a aceitar `localhost` e `jys-app.localhost` como hosts do protocolo nas duas plataformas, com teste de regressão em `src-tauri/tests/bridge.rs` (`f668baf`).

## 6. Riscos e pendências residuais

- **Linux nativo não verificado:** todo o código específico de Linux (symlinks, permissões de execução, `jys-app://localhost`, dependências WebKitGTK) está isolado por `cfg` e coberto por testes de lógica independentes de SO, mas não foi compilado/executado em host Linux.
- **Smoke visual interativo:** a janela abriu no host (processo vivo), porém a navegação manual completa (cliques, iframe renderizado, diálogo de aprovação) não foi inspecionada visualmente; coberta por testes de UI com mocks e testes de core/ponte.
- **Formato de config de agentes:** formatos OpenCode/Copilot documentados em dez/2026; adaptadores isolados e testados, conflito nunca sobrescreve.
- **Custo/modelo:** T5 e T6 foram executadas pelo coordenador com DeepSeek Flash pago (instrução do humano após o limite do modelo gratuito), sem novos workers.

## 7. Fase 4 — Organização do catálogo (verificação)

Implementada conforme `docs/arquitetura.md` §15; sem alterações em `tools/`/`jys.json`, sem novas verificações, instalações ou automações.

| Check | Resultado |
| --- | --- |
| `cargo check --workspace` | OK (apenas o warning pré-existente de `authors`) |
| `cargo test --workspace` | OK — **118 testes** (108 do core + 10 da ponte), 0 falhas — inclui `organization_core` (12 testes) |
| `npm run check` | OK — 0 erros, 0 avisos |
| `npm run test` | OK — **18 testes** (11 originais + 7 novos de organização) |
| `npm run build` | OK |
| `npm run tauri build` | OK — binário release + MSI/NSIS atualizados |

Cobertura nova:

- **Core (`crates/core/tests/organization_core.rs`):** arquivo ausente/vazio e saída estável/atômica; arquivo inválido (JSON, `schemaVersion`, campo desconhecido, status inválido) nunca sobrescrito e visão com `error`; status/favorito/coleções/tags normalizadas; CRUD de coleções e remoção de referências; página (para que serve, como usar, exemplos, anotações, pendências com ids únicos); relações `uses`/`usedBy`, autorelação/duplicatas rejeitadas, ciclos e alvos órfãos; órfãos preservados, religação automática pelo mesmo id, conflito sem escrita, religação com reescrita de relações e exclusão explícita; regressão de `fingerprint`/aprovação/`jys.json` intactos; recentes SQLite (migração v2, limite 12, filtro de arquivadas); busca em metadados/tags/página/pendências/documentação com acentos, origem, snippet e `include_archived`; watcher do `.jysnexus/organization.json` emitindo `OrganizationChanged`; atalhos com `{path}`, validação de argv JSON e resolução sem shell.
- **Ponte (`src-tauri/tests/bridge.rs`):** round-trip camelCase dos tipos de organização (`ToolPageInput`, `ToolOrgPatch`, `OrganizationView`, `CollectionInput`).
- **UI (`app/tests/app.test.ts`):** arquivadas ocultas + toggle; criação de coleção, edição de status/coleções/tags e página com pendências (marcar/desmarcar); relações usa/usada por; favoritos e recentes no topo; visão de órfãos e religação; Ctrl+K com tag, anotação e documentação mostrando origem; atalhos pasta/editor/terminal e diálogo de Preferências com validação de JSON.

Observações: recentes ficam no SQLite (`recent_tools`, `user_version` 2); toda a demais organização em `<workspace>/.jysnexus/organization.json` (versionável, fora do `.gitignore`). Persistência real em disco testada no core; a interação visual completa na janela nativa continua coberta por testes de UI + bridge, sem smoke visual interativo dedicado.


## 8. Refatoração para Catálogo (v2) — 2026-12-31

### Commits integrados em `master`
- `17dfb2c` — Fase 1: plano em `docs/refatoracao-catalogo.md`, atualização de `AGENTS.md`, `docs/arquitetura.md`, `docs/jys-json.md` e `docs/jys.schema.json`.
- `2dfbc53` — Recuperação da coleção `Key OpenCode` de `design-fase4/.jysnexus/organization.json` antes da limpeza segura dos 5 worktrees anteriores.
- `8e9f003` — **R1** (`gemini-helium` médio): modelo v2, ficha informativa (apenas `id`, `name`, `type` obrigatórios; campos desconhecidos permitidos; leitura tolerante de v1 legado), `catalog.rs` (`<data_dir>/catalog.json` para pastas em qualquer lugar + fichas externas sem alterar a pasta), `discovery.rs` (`scan_catalog`, `inspect_folder`, `read_doc`), remoção de `scaffold.rs` + `templates/` e migração das 4 fichas em `tools/exemplo-*/jys.json`.
- `3abdb34` — **R2** (`gemini-helium` médio): execução direta (`open`/`run`/`install`) sem aprovação por hash SHA-256, migração SQLite v2 → v3 removendo `tool_approvals`, integrações MCP (copiar/aplicar via `actions.mcp.config` com merge JSONC seguro) e Skill (instalar link/junction e copiar para pasta sem sobrescrever), organização/busca ampliada e fachada `Core`.
- `c7e4751` — **R3** (`gemini-4-neon` médio): interface Svelte 5 v2 (`AddToolDialog.svelte`, remoção de `ScaffoldDialog`, aba Tela, formulário CLI, permissões e hash de aprovação; ações opcionais só quando declaradas com confirmação simples; filtros por tipo; `tokens.css`, fonte Inter, teclado e organização preservados).
- `4fd5f71` — **R4** (`gemini-4-hydrogen` médio): ponte Tauri v2 espelhando `app/src/lib/api.ts`, adição de `tauri-plugin-dialog` (`pick_folder`), remoção de `protocol.rs` (`jys-app://`) e comandos obsoletos.

### Verificação final em `master`
| Check | Resultado |
| --- | --- |
| `cargo test --workspace` | **63/63 passando** (60 testes em `jysnexus-core` + 3 testes de contrato em `src-tauri/tests/bridge.rs`) |
| `npm run check` (`svelte-check`) | **0 erros, 0 avisos** |
| `npm run test` (`vitest`) | **20/20 testes passando** |
| `npm run tauri build` | **Sucesso** — `target/release/jysnexus-app.exe`, `JysNexus_0.1.0_x64_en-US.msi` (5.81 MiB) e `JysNexus_0.1.0_x64-setup.exe` (4.30 MiB) |

Limitações conhecidas: verificação nativa em Linux segue pendente neste host Windows (código específico de Linux isolado por `cfg` e lógica compartilhada coberta por testes unitários).
