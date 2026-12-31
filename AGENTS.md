# AGENTS.md — JysNexus

Guia para pessoas e agentes de IA que trabalham neste repositório. Leia antes de alterar qualquer arquivo. As decisões de arquitetura estão em [`docs/arquitetura.md`](docs/arquitetura.md), o contrato da ficha em [`docs/jys-json.md`](docs/jys-json.md), o JSON Schema em [`docs/jys.schema.json`](docs/jys.schema.json) e o plano de refatoração atual em [`docs/refatoracao-catalogo.md`](docs/refatoracao-catalogo.md).

## O que é

JysNexus é um **catálogo local** desktop para reunir ferramentas independentes, skills e MCPs usados pelo humano, por agentes de IA ou por ambos. O Nexus lê, organiza, mostra e ajuda a abrir, rodar ou instalar — **nunca dita** como uma ferramenta é criada, estruturada ou executada. Cada ferramenta continua independente e funcionando sem o Nexus, em qualquer linguagem e em qualquer pasta do computador.

- **Stack:** Tauri 2 (Rust) + Svelte 5 + TypeScript + Vite; SQLite local via `rusqlite` (`bundled`).
- **Alvos:** Windows e Linux nativos. Web é etapa futura.
- **Idioma:** documentação e textos de UI em português (pt-BR); identificadores de código, schema e códigos de erro em inglês.

## Estrutura

```text
app/                  interface Svelte 5 + TypeScript (workspace npm)
src-tauri/            casca Tauri 2: comandos, eventos, estado, diálogo de pasta, opener
crates/core/          lógica pura em Rust, sem dependência de Tauri
tools/<id>/           ferramentas de exemplo/locais do workspace (opcional; ferramentas podem ficar em qualquer pasta do computador)
.jysnexus/            organização versionável do catálogo (organization.json)
docs/                 arquitetura, contrato jys.json, JSON Schema e planos
AGENTS.md             este guia
```

## Invariantes (não negociáveis)

1. **`crates/core` não depende de Tauri.** Nada de `tauri::*` no core. A camada Tauri é só adaptação fina (comandos, eventos, diálogo nativo de pasta, opener, paths do sistema). O core deve poder ser embutido em um servidor web no futuro.
2. **O Nexus é só um catálogo e nunca exige arquivos dentro da pasta da ferramenta.** Uma pasta sem `jys.json` pode ser catalogada normalmente; nesse caso, o Nexus guarda a ficha fora da pasta da ferramenta (`<data_dir>/catalog.json`). Ferramentas podem estar em `tools/` ou em qualquer lugar do computador.
3. **Confirmação simples antes de executar ou alterar configs.** Nenhuma ação que executa comando (`run`, `install.command`, `open.command`) roda sem confirmação explícita do humano mostrando o comando exato e o diretório de trabalho. Não há aprovação por hash SHA-256 de manifesto.
4. **Sem shell implícito.** Comandos declarados em `actions` e atalhos externos são `argv` executados diretamente, nunca via `cmd`, `powershell` ou `sh -c`. `argv[0]` é resolvido pelo core antes do spawn (nome simples via `PATH`; relativo a partir do `cwd`; absoluto como está).
5. **Integrações nunca destroem configuração existente.** Ao aplicar MCP ou instalar/copiar skill, faça sempre com confirmação explícita e merge seguro preservando chaves, entradas e comentários (JSONC). Nunca sobrescreva entrada que não tenha sido criada pelo JysNexus ou que o usuário tenha modificado; nesse caso retorne conflito e não escreva. Toda escrita de config é atômica e só remove o que o ledger comprova que é nosso.
6. **Segredos e caminhos locais da máquina nunca vão para o git.** Não commite `.env`, tokens, chaves, bancos locais, logs, artefatos de ativação nem `<data_dir>/catalog.json` (veja `.gitignore`). O JysNexus não persiste segredos em SQLite.
7. **A interface nunca bloqueia.** Varredura, banco, leitura de arquivos e processos rodam fora da thread da UI; execuções são assíncronas e logs chegam por eventos em lote. O app abre e mostra a lista mesmo com fichas inválidas ou pastas ausentes.
8. **Erros de uma ferramenta não derrubam o app.** Uma ficha inválida ou pasta ausente vira um item em "Problemas" (com caminho, código e mensagem). Nunca `panic`/`unwrap` em entrada do usuário.
9. **`docs/jys.schema.json` e `docs/jys-json.md` são o contrato.** Mudou o schema? Atualize os dois, o validador do core e os testes na mesma entrega.

## Qualidade e comandos

Execute a partir da raiz do repositório. O ambiente de desenvolvimento usa Node 26, Rust stable (edition 2021) e MSVC no Windows.

```bash
npm install                         # instala CLI do Tauri na raiz e o workspace app/
npm run dev                         # Vite da interface (porta 1420)
npm run tauri dev                   # app desktop em desenvolvimento
npm run check                       # svelte-check + TypeScript
npm run test                        # testes da interface (Vitest)
npm run build                       # build de produção da interface
npm run tauri build                 # bundle desktop (verificação de marco/final)

cargo test -p jysnexus-core         # testes do core (obrigatório em toda tarefa de core)
cargo test --workspace              # testes Rust
cargo check --workspace             # checagem Rust completa
```

- Toda tarefa termina com os checks da sua área verdes. Tarefas de core rodam `cargo test -p jysnexus-core`; tarefas de UI rodam `npm run check`, `npm run test` e `npm run build`; a tarefa de ponte Tauri roda `cargo check --workspace` e `npm run build`.
- Testes do core não podem depender de Tauri, rede ou serviços externos. Use diretórios temporários e processos de teste simples.
- O build completo do bundle (`npm run tauri build`) é exigido nos marcos de integração e na entrega final.
- Não há verificação nativa de Linux neste host Windows; código específico de Linux deve ser isolado por `cfg` e coberto por testes de lógica independentes de SO sempre que possível.

## Convenções de código

- **Rust:** edition 2021, `rustfmt` padrão, sem `unsafe` fora de módulos de plataforma documentados. Erros com `thiserror`; códigos estáveis em `CoreError`. Funções públicas documentadas quando o contrato não for óbvio. Prefira estruturas tipadas (`serde`) a `serde_json::Value` fora dos adaptadores de config e do trecho `actions.mcp.config`.
- **TypeScript/Svelte:** `strict: true`; componentes Svelte 5 com runes; sem `any` desnecessário. Toda chamada ao backend fica em `app/src/lib/api.ts`; componentes não chamam `invoke` diretamente. Textos da UI em pt-BR, centralizados quando repetidos.
- **CSS:** preserve os tokens em `app/src/styles/tokens.css`. Tema escuro, fundo `#0f1117`, superfícies `#171a22` e `#1e2230`, bordas `#2a2f3d`, destaque roxo `#8b5cf6`, texto `#e8e9f0`, fonte Inter empacotada via `@fontsource/inter` (sem CDN). Não introduza biblioteca de UI pesada.
- **Nomes:** `id` em kebab-case; arquivos Rust em snake_case; componentes Svelte em PascalCase.
- **Markdown de documentação/notas:** renderize com sanitização (sem HTML arbitrário). Logs são exibidos como texto, nunca como HTML.
- **Dependências:** justifique dependência nova no relatório da tarefa; prefira crates já usados no workspace. Não adicione telemetria, rede ou analytics.

## Fluxo de trabalho com workers (Orca)

- O coordenador mantém `master` integrável. Workers trabalham em worktrees/branches próprios, nunca em `master`, e não fazem merge.
- Cada worker recebe uma tarefa autocontida (objetivo, caminhos permitidos, contrato, critérios de aceite, checks). Não edite arquivos fora dos caminhos da sua tarefa; se precisar, peça ao coordenador.
- Ao terminar: rode os checks, faça commit na sua branch e reporte: o que mudou, arquivos, hash do commit, comandos executados com resultado, riscos/pendências.
- O coordenador revisa o diff, roda os testes/builds e só então faz o merge em `master` conforme os portões definidos pelo humano.
- **Modelos permitidos na orquestração deste projeto:** `gemini neon medio`, `gemini helium medio`, `gemini hydrogen medio` e `deepseek-v4.1-flash`. Escolha o modelo mais adequado para cada tarefa priorizando o resultado com o mínimo de gasto possível.

## Definição de pronto

- [ ] Comportamento implementado conforme `docs/arquitetura.md`, `docs/jys-json.md` e `docs/refatoracao-catalogo.md`.
- [ ] Testes novos/atualizados cobrindo caminhos felizes e erros relevantes.
- [ ] Checks da área verdes; nenhum aviso novo relevante.
- [ ] Sem segredos, dados locais ou artefatos gerados no diff.
- [ ] Documentação atualizada se o contrato mudou.
- [ ] Commit na branch da tarefa com mensagem clara e relatório para o coordenador.
