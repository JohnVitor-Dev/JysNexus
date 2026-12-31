# JysNexus

Aplicativo desktop que reúne ferramentas independentes — algumas para humanos, outras para
agentes de IA, outras para ambos — em um único catálogo local. O JysNexus descobre, valida,
documenta, executa e integra essas ferramentas.

- **Stack:** Tauri 2 (Rust) + Svelte 5 + TypeScript + Vite; SQLite local via `rusqlite`.
- **Alvos:** Windows e Linux nativos (web é etapa futura).
- **Núcleo:** `crates/core`, Rust puro sem dependência de Tauri.

## Estrutura

```text
app/                  interface Svelte + TypeScript
src-tauri/            casca Tauri 2 (comandos, eventos, protocolo de tela)
crates/core/          lógica de domínio em Rust, sem Tauri
tools/<id>/           uma ferramenta independente por pasta, com jys.json
docs/                 arquitetura, contrato jys.json, schema, plano de tarefas
```

## Documentação

- [`AGENTS.md`](AGENTS.md) — guia para pessoas e agentes que trabalham no repositório.
- [`docs/arquitetura.md`](docs/arquitetura.md) — decisões de arquitetura.
- [`docs/jys-json.md`](docs/jys-json.md) — contrato do manifesto `jys.json` v1.
- [`docs/jys.schema.json`](docs/jys.schema.json) — JSON Schema do manifesto.
- [`docs/plano-de-tarefas.md`](docs/plano-de-tarefas.md) — fases, tarefas e critérios de aceite.

## Ferramentas de exemplo

| Pasta | Interface | Usuários | O que demonstra |
| --- | --- | --- | --- |
| `tools/exemplo-app` | `app` | humano | Tela HTML autocontida em iframe sandbox. |
| `tools/exemplo-cli` | `cli` | humano e agente | Argumentos com flag, padrão e booleano. |
| `tools/exemplo-mcp` | `mcp` | agente | Servidor MCP stdio em Python sem dependências. |
| `tools/exemplo-skill` | `skill` | agente | Skill com `SKILL.md` e frontmatter. |

## Desenvolvimento

Requisitos: Node 26+, Rust stable (edition 2021) e, no Windows, MSVC + Windows SDK + WebView2.

```bash
npm install                         # instala a CLI do Tauri e o workspace app/
npm run dev                         # Vite da interface (porta 1420)
npm run tauri dev                   # app desktop em desenvolvimento
npm run check                       # svelte-check + TypeScript
npm run test                        # testes da interface (Vitest)
npm run build                       # build de produção da interface
npm run tauri build                 # bundle desktop

cargo check --workspace             # checagem Rust completa
cargo test -p jysnexus-core         # testes do core
```

## Estado atual

Esqueleto da Fase 2: workspace compilando, casca Tauri mínima com `ping`, contrato de API
tipado em `app/src/lib/api.ts`, stubs documentados no core e as quatro ferramentas de
exemplo. As tarefas T1–T6 do plano preenchem o restante.
