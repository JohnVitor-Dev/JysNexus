# AGENTS.md — JysNexus

Guia inicial resumido para agentes que trabalham neste repositório.

## O que é

**JysNexus** é um catálogo local desktop (Tauri 2 + Rust + Svelte 5 + TypeScript + SQLite) para reunir, organizar, executar e integrar ferramentas independentes, skills e MCPs. O Nexus **apenas cataloga** — nunca dita como uma ferramenta é criada ou estruturada.

- **Idioma:** UI e documentação em português (pt-BR); código, schema e códigos de erro em inglês.
- **Alvos:** Windows e Linux nativos (web é etapa futura).

## Estrutura oficial do repositório

Mantenha a raiz limpa. **Nunca crie pastas soltas, rascunhos ou arquivos de referência na raiz.**

```text
app/                  Interface Svelte 5 + TypeScript (chamadas ao backend só em app/src/lib/api.ts)
src-tauri/            Casca fina Tauri 2 (comandos, eventos, dialog, opener)
crates/core/          Regra de negócio pura em Rust (sem dependência de Tauri)
tools/<id>/           Ferramentas e skills locais do repo (id em kebab-case)
.jysnexus/            Curadoria versionável do catálogo (organization.json)
docs/                 Documentação técnica ativa (arquitetura, jys-json, jys.schema.json)
docs/historico/       Planos, relatórios e verificações concluídas
DESIGN.md             Identidade visual e tokens (fonte de verdade: app/src/styles/tokens.css)
README.md             Visão geral do projeto
```

## Organização de Git, Branches e Workspaces

- **`master` é a única branch permanente** (local e no GitHub) e deve ficar sempre integrável.
- **Sem trabalho órfão:** ao usar branch ou worktree (ex.: Orca `workspaces/`), integre na `master`, remova o worktree e delete a branch local e remota assim que concluir.
- **Sem lixo versionado:** nunca commite segredos (`.env`, tokens), bancos SQLite, `<data_dir>/catalog.json`, PDFs/materiais de estudo ou artefatos gerados de agentes (`.mcp.json`, `.opencode/`, `.github/skills/`).
- **Documentação enxuta:** planos concluídos vão para `docs/historico/`; mantenha `README.md`, `docs/arquitetura.md` e `docs/jys-json.md` sincronizados e objetivos.

## Invariantes (não negociáveis)

1. **`crates/core` não depende de Tauri.** Toda lógica de domínio fica no core; `src-tauri/` é apenas ponte fina.
2. **Nunca exija arquivos na pasta da ferramenta.** Pastas sem `jys.json` usam ficha externa em `<data_dir>/catalog.json`.
3. **Confirmação simples e sem shell implícito.** Comandos são `argv` diretos (nunca `cmd`, `powershell` ou `sh -c`) e exigem confirmação mostrando comando e `cwd`.
4. **Integrações seguras.** MCP e Skill exigem confirmação, fazem merge preservando JSON/JSONC existente, nunca sobrescrevem conflitos e só removem o que o ledger comprova ser do JysNexus.
5. **UI resiliente e segura.** Nunca bloqueie a thread da UI; erros de ferramentas viram itens em "Problemas" (nunca `panic`/`unwrap` em entrada do usuário). Markdown sempre sanitizado; logs sempre texto puro.
6. **Contrato sincronizado.** Mudou o schema da ficha? Atualize `docs/jys.schema.json`, `docs/jys-json.md`, o validador do core e os testes juntos.

## Comandos de verificação

Rode os checks da sua área antes de concluir:

```bash
cargo test -p jysnexus-core                    # obrigatório para mudanças no core
cargo check --workspace                        # checagem Rust completa
npm run check; npm run test; npm run build     # obrigatório para mudanças na UI
npm run tauri build                            # verificação de marco/entrega final
```

## Referências detalhadas

- Arquitetura e armazenamento: [`docs/arquitetura.md`](docs/arquitetura.md)
- Contrato `jys.json` v2: [`docs/jys-json.md`](docs/jys-json.md) e [`docs/jys.schema.json`](docs/jys.schema.json)
- Design e tokens de UI: [`DESIGN.md`](DESIGN.md) e [`app/src/styles/tokens.css`](app/src/styles/tokens.css)

## Orquestração (Orca)

- Workers trabalham em worktree/branch própria, validam os checks, fazem commit e reportam ao coordenador; o coordenador integra na `master` e limpa worktree + branch.
- **Modelos permitidos:** `gemini neon medio`, `gemini helium medio`, `gemini hydrogen medio`, `deepseek-v4.1-flash`, `codex gpt-5.6-luna low`, `codex gpt-5.6-luna medio` (priorize resultado com o menor custo).
