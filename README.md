# JysNexus (v0.3.0)

Catálogo local desktop para reunir, organizar, executar e integrar ferramentas independentes, skills e MCPs usados por humanos, agentes de IA ou ambos.

- **Versão atual:** `0.3.0`
- **Stack:** Tauri 2 (Rust) + Svelte 5 + TypeScript + Vite + SQLite (`rusqlite`).
- **Alvos:** Windows e Linux nativos (web é etapa futura).
- **Núcleo:** `crates/core` em Rust puro, sem dependência de Tauri.

## Principais recursos (v0.3.0)

- **Catálogo Oficial com atualização local:** índice curado em `tools/catalog.json` (empacotado como recurso em `official-tools/`) com navegação por categorias, instalação local em um clique sem criar `jys.json` na pasta instalada, detecção de nova versão e atualização segura com backup/rollback.
- **5 agentes de IA, projeto de destino multi-workspace e limpeza de órfãos:** integração MCP (merge seguro JSON/JSONC para OpenCode, GitHub Copilot e Cursor) e instalação/cópia de Skills (OpenCode, GitHub Copilot, Cursor, Claude Code e `.agents`), com seletor de **Projeto de destino** (com projetos recentes) em *Onde está ativo* e no detalhe da ferramenta, ledger SQLite v4 multi-projeto, limpeza assistida de integrações órfãs e aviso opcional ao remover ferramenta com integrações ativas.
- **Fluxos diários sem atrito:** presets em 1 clique para Editor e Terminal em Preferências (mantendo `argv` puro sem shell), arrastar e soltar pasta na janela (drag-and-drop), relocalização de pasta ausente direto no detalhe, estado vazio com atalhos para Catálogo Oficial e lote, preservação dos filtros do catálogo ao voltar do detalhe e cópia rápida da ficha `jys.json`.
- **Organização fluida e `Ctrl+K` ampliado:** sugestões de tags existentes, indicador de alterações pendentes, relações `Usa`/`Usada por` clicáveis, busca rápida incluindo coleções e atalho `Ctrl+O` para abrir pasta.
- **Pastas vigiadas, importação em lote e backup portátil:** descoberta automática em até 16 pastas vigiadas (`watchedFolders` em `catalog.json`), importação em lote de subpastas e exportação/importação (`merge` ou `replace`) em JSON único (`JysNexusBackup` v1).
- **Execução controlada com argumentos recentes e histórico:** confirmação explícita com edição segura de argumentos (`argsOverride` preservando executável `argv[0]` e `cwd`, sempre sem shell), chips de últimos argumentos usados, histórico recente por ferramenta (até 50 execuções) e cópia de logs em texto puro.
- **Diagnóstico prático em "Problemas":** ações rápidas para relocalizar pasta (`missing_path`), remover do catálogo, abrir pasta no sistema ou ir direto à ferramenta.

## Estrutura do repositório

```text
app/                  Interface Svelte 5 + TypeScript (chamadas ao backend em app/src/lib/api.ts)
src-tauri/            Casca Tauri 2 (comandos, eventos, diálogo nativo, opener, updater)
crates/core/          Lógica de domínio em Rust (sem Tauri)
tools/                Catálogo oficial categorizado do repositório:
  catalog.json          Índice oficial (categorias e fichas ToolCard v2)
  skills/<id>/          Skills curadas para agentes de IA
  cli/<id>/             Ferramentas CLI independentes
.jysnexus/            Organização versionável do catálogo (organization.json)
docs/                 Documentação técnica ativa (arquitetura, contrato jys.json, schema)
docs/historico/       Planos e relatórios concluídos (arquivo histórico)
AGENTS.md             Guia resumido de entrada e regras de organização para agentes
DESIGN.md             Identidade visual e tokens da interface
```

## Documentação

- [`AGENTS.md`](AGENTS.md) — guia essencial para agentes, estrutura oficial e higiene de Git/workspaces.
- [`DESIGN.md`](DESIGN.md) — identidade visual, tokens, atalhos e convenções de UI.
- [`docs/arquitetura.md`](docs/arquitetura.md) — arquitetura do core, casca Tauri, armazenamento, comandos e segurança.
- [`docs/jys-json.md`](docs/jys-json.md) — contrato da ficha opcional `jys.json` v2.
- [`docs/jys.schema.json`](docs/jys.schema.json) — JSON Schema da ficha.

## Ferramentas em `tools/`

As ferramentas embarcadas no repositório ficam organizadas por categoria e indexadas em [`tools/catalog.json`](tools/catalog.json), sem exigir `jys.json` dentro das pastas:

| Pasta | Categoria | Tipo | Descrição |
| --- | --- | --- | --- |
| `tools/skills/design-ux-global` | `skills` | `skill` | Skill global de auditoria, criação e redesenho de UI/UX. |
| `tools/skills/diakosmo` | `skills` | `skill` | Skill de arquitetura, revisão e refatoração com foco em baixa complexidade. |
| `tools/skills/isidore-curator` | `skills` | `skill` | Skill para transformar PDFs e capítulos em skills estruturadas. |
| `tools/cli/scriptorium` | `cli` | `cli` | Scriptorium: conversor offline de PDF para Markdown e separador por capítulos em Python. |

## Desenvolvimento

Requisitos:
- **Node.js** 20.19+ (ou 22+ / 26+, com `npm`)
- **Rust** stable (edition 2021, `cargo`)
- **Windows:** MSVC Build Tools + Windows SDK + WebView2
- **Linux:** toolchain C/C++ + WebKitGTK (`libwebkit2gtk-4.1-dev` / dependências Tauri 2)
- **Opcional (ferramentas Python em `tools/`):** Python 3.11+ com `pymupdf4llm`

> Nota no Windows: se a política de execução do PowerShell bloquear `npm.ps1`, execute os scripts com `npm.cmd` (ex.: `npm.cmd run check`).

```bash
npm install                   # instala dependências da raiz e do workspace app/
npm run dev                   # Vite da interface (porta 1420)
npm run tauri dev             # app desktop em desenvolvimento
npm run check                 # svelte-check + TypeScript
npm run test                  # testes da interface (Vitest)
npm run build                 # build de produção da interface
npm run tauri build           # bundle desktop (v0.3.0)

cargo check --workspace       # checagem Rust completa
cargo test -p jysnexus-core   # testes unitários e de integração do core
cargo test --workspace        # todos os testes Rust (core + bridge)
```
