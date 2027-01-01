# JysNexus

Catálogo local desktop para reunir, organizar, executar e integrar ferramentas independentes, skills e MCPs usados por humanos, agentes de IA ou ambos.

- **Stack:** Tauri 2 (Rust) + Svelte 5 + TypeScript + Vite + SQLite (`rusqlite`).
- **Alvos:** Windows e Linux nativos (web é etapa futura).
- **Núcleo:** `crates/core` em Rust puro, sem dependência de Tauri.

## Estrutura do repositório

```text
app/                  Interface Svelte 5 + TypeScript
src-tauri/            Casca Tauri 2 (comandos, eventos, diálogo nativo, opener)
crates/core/          Lógica de domínio em Rust (sem Tauri)
tools/<id>/           Ferramentas e skills locais do repositório (opcional)
.jysnexus/            Organização versionável do catálogo (organization.json)
docs/                 Documentação técnica ativa (arquitetura, contrato jys.json, schema)
docs/historico/       Planos e relatórios concluídos (arquivo histórico)
AGENTS.md             Guia resumido de entrada e regras de organização para agentes
DESIGN.md             Identidade visual e tokens da interface
```

## Documentação

- [`AGENTS.md`](AGENTS.md) — guia essencial para agentes, estrutura oficial e higiene de Git/workspaces.
- [`DESIGN.md`](DESIGN.md) — identidade visual, tokens e convenções de UI.
- [`docs/arquitetura.md`](docs/arquitetura.md) — arquitetura do core, casca Tauri, armazenamento e segurança.
- [`docs/jys-json.md`](docs/jys-json.md) — contrato da ficha opcional `jys.json` v2.
- [`docs/jys.schema.json`](docs/jys.schema.json) — JSON Schema da ficha.

## Ferramentas em `tools/`

| Pasta | Tipo | Descrição |
| --- | --- | --- |
| `tools/design-ux-global` | `skill` | Skill global de auditoria, criação e redesenho de UI/UX. |
| `tools/scriptorium` | `cli` | Scriptorium: conversor offline de PDF para Markdown e separador por capítulos em Python. |
| `tools/exemplo-app` | `app` | Exemplo de ferramenta com tela HTML. |
| `tools/exemplo-cli` | `cli` | Exemplo de CLI em Python. |
| `tools/exemplo-mcp` | `mcp` | Exemplo de servidor MCP stdio em Python. |
| `tools/exemplo-skill` | `skill` | Exemplo de skill com `SKILL.md`. |

## Desenvolvimento

Requisitos: Node 26+, Rust stable (edition 2021) e, no Windows, MSVC + Windows SDK + WebView2.

```bash
npm install                   # instala dependências da raiz e do workspace app/
npm run dev                   # Vite da interface (porta 1420)
npm run tauri dev             # app desktop em desenvolvimento
npm run check                 # svelte-check + TypeScript
npm run test                  # testes da interface (Vitest)
npm run build                 # build de produção da interface
npm run tauri build           # bundle desktop

cargo check --workspace       # checagem Rust completa
cargo test -p jysnexus-core   # testes do core
cargo test --workspace        # todos os testes Rust
```
