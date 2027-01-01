# Arquitetura — JysNexus (v2 — Catálogo)

Contrato da ficha: [`docs/jys-json.md`](jys-json.md) · Schema: [`docs/jys.schema.json`](jys.schema.json) · Planos concluídos: [`docs/historico/`](historico/).

## 1. Princípios

1. **Só um catálogo:** o JysNexus nunca dita como uma ferramenta é criada ou executada. Toda ferramenta continua independente, em qualquer linguagem e em qualquer pasta do computador.
2. **Core puro:** toda regra de negócio mora em `crates/core` (`jysnexus-core`), sem dependência de Tauri, pronto para reutilização em um futuro servidor web.
3. **Sem alterar a pasta da ferramenta:** se houver `jys.json`, o Nexus lê de lá; se não houver, salva a ficha externamente em `<data_dir>/catalog.json`.
4. **Humano no controle:** ações que executam comandos pedem confirmação simples (comando exato e diretório); integrações MCP/Skill exigem confirmação e fazem merge seguro sem sobrescrever configs do usuário.
5. **Resiliência:** a janela abre sem esperar varredura; fichas inválidas ou pastas ausentes viram itens em "Problemas" sem derrubar o app.

## 2. Camadas

```text
app/ (Svelte 5 + TS)          UI densa tema escuro · app/src/lib/api.ts (único ponto de invoke/listen)
        │ comandos e eventos Tauri
src-tauri/ (casca fina)       AppState(Core) · comandos async · eventos · dialog · opener · paths
        │ chamadas Rust
crates/core/ (jysnexus-core)  model · manifest · catalog · discovery · watcher · execution ·
                              state (SQLite) · integrations · organization · paths
```

### Módulos de `crates/core`

| Módulo | Responsabilidade |
| --- | --- |
| `model` | Tipos do domínio (`ToolCard`, `Tool`, `ToolIssue`, `FolderInspection`, `RunRecord`, `CoreEvent`). |
| `manifest` | Parse e validação leve de `jys.json` v2 (apenas `id`, `name`, `type` obrigatórios; aceita campos extras e v1 legado). |
| `catalog` | Registro em `<data_dir>/catalog.json` (caminhos absolutos e fichas externas), escrita atômica e CRUD. |
| `discovery` | Combina `<data_dir>/catalog.json` com `<workspace>/tools/` (quando houver `jys.json`), lê `README.md`/`SKILL.md` e inspeciona pastas (`inspect_folder`). |
| `watcher` | Observa `tools/`, `.jysnexus/organization.json` e até 64 pastas externas (debounce 250 ms), com fallback para "Reescanear". |
| `execution` | `RunManager` (tokio) sem shell implícito, árvore isolada (Job Object / grupo de processos), limite de 8 execuções simultâneas, ring buffer e parada segura. |
| `state` | SQLite (`rusqlite` bundled, WAL, `user_version = 3`): `preferences`, `runs`, `run_logs`, `integrations`, `recent_tools`. |
| `integrations` | MCP (cópia e merge seguro em JSON/JSONC com `jsonc-parser` para OpenCode e Copilot) e Skill (link/junction ou cópia sem sobrescrever). |
| `organization` | Curadoria versionável em `.jysnexus/organization.json` (status, coleções, tags, favoritos, página estendida, relações `uses`/`usedBy`, órfãos) e busca `Ctrl+K`. |
| `paths` | Normalização segura de caminhos e resolução de `argv[0]` (`PATH`, relativo ao `cwd`, ou absoluto). |

### Casca `src-tauri` e Interface `app`

- **`src-tauri/`** expõe comandos assíncronos espelhando `app/src/lib/api.ts`, traduz eventos (`workspace://changed`, `organization://changed`, `run://log`, `run://status`) e encerra processos ativos ao fechar a janela.
- **`app/`** usa Svelte 5 (runes), TypeScript estrito, `lucide-svelte` e tokens em `app/src/styles/tokens.css` (ver [`DESIGN.md`](../DESIGN.md)). Logs são texto puro com buffer limitado na UI (5.000 linhas); Markdown é renderizado com sanitização.

## 3. Armazenamento e caminhos

`data_dir`: `%APPDATA%/com.jysnexus.app` (Windows) · `~/.local/share/com.jysnexus.app` (Linux).

```text
<data_dir>/jysnexus.db                    SQLite local (preferências, execuções, logs, ledger, recentes)
<data_dir>/catalog.json                   Registro local de ferramentas (caminhos absolutos + fichas externas — fora do git)
<workspace>/.jysnexus/organization.json   Curadoria portátil por tool_id (versionável no git)
<workspace>/tools/                        Opcional: ferramentas locais auto-descobertas quando contêm jys.json
```

## 4. Fluxos principais

- **Adicionar ferramenta:** usuário escolhe pasta (`pick_folder`) → `inspect_folder` lê em modo somente leitura (`jys.json`, `README.md`, `SKILL.md`) → `add_tool` registra como `internal` (se tem `jys.json`) ou `external` (ficha salva em `catalog.json` sem tocar na pasta). `remove_tool` remove apenas o registro, nunca a pasta do disco.
- **Execução de comandos (`actions.run`, `actions.install.command`, `actions.open.command`):** sempre `argv` direto (nunca `cmd`, `powershell` ou `sh -c`), com diálogo de confirmação mostrando comando e `cwd`. `actions.open.path` abre arquivo/pasta/URL pelo opener do sistema.
- **Integrações MCP e Skill:**
  - **MCP:** OpenCode (`.opencode/opencode.json[c]` → `mcp.servers[key]`) e Copilot (`.mcp.json` → `mcpServers[key]`). Merge preserva comentários e chaves existentes; conflitos retornam `IntegrationConflict` sem escrever. Remoção só apaga entradas registradas no ledger (`integrations`).
  - **Skill:** instala via link/junction ou copia para `.opencode/skills/<id>`, `.github/skills/<id>` ou pasta escolhida, sem sobrescrever destinos existentes.
- **Organização e busca (`Ctrl+K`):** busca case-insensitive e sem acentos no core cobrindo metadados, tags, página de organização e documentação (`README.md`/`SKILL.md`). Itens arquivados ficam ocultos por padrão.

## 5. Verificação

- **Core:** `cargo test -p jysnexus-core` (sem depender de Tauri, rede ou serviços externos).
- **Interface:** `npm run check`, `npm run test`, `npm run build`.
- **Workspace / Bundle:** `cargo check --workspace`, `cargo test --workspace`, `npm run tauri build`.
