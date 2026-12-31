# Plano de tarefas — JysNexus v1

Este plano organiza a construção da primeira versão em fases com portões de aprovação humana. O coordenador mantém `master` integrável; workers entregam branches próprios e nunca fazem merge.

## Modelos e regras de orquestração

- **Modelos permitidos (somente estes dois):**
  - **Copilot** — agente Orca `copilot`, modo Auto (sem `--model`).
  - **OpenCode / DeepSeek Flash Free** — agente Orca `opencode`, modelo `opencode/deepseek-v4.1-flash-free`. **Nunca** usar `deepseek/deepseek-v4-pro` nem qualquer modelo pago.
- Pode haver mais de um worker com o mesmo modelo, desde que em worktrees/branches diferentes.
- Cada worker recebe uma tarefa autocontida, com caminhos permitidos e critérios de aceite; tarefas só rodam em paralelo quando a coluna "Depende de" permite.
- **Portão de merge:** ao terminar uma tarefa, o coordenador revisa o diff, roda os checks, registra evidências e pede aprovação humana. Só depois do "aprovado" faz o merge em `master`. Nenhum merge acontece sem essa aprovação.
  - **Instrução vigente do humano (2026-12-31):** após aprovar a Fase 1 com as correções solicitadas, o humano autorizou iniciar e **só parar ao finalizar**. Na Fase 3, o coordenador mantém a revisão e os testes de cada entrega antes do merge e registra as evidências em `docs/verificacao.md`, mas não pausa para aprovações intermediárias.
- Se uma tarefa reprovar na revisão, o coordenador devolve os ajustes ao mesmo worker (ou reabre a tarefa) antes de pedir aprovação.

## Visão geral das fases

```text
Fase 0  Pré-requisitos do ambiente                          [concluída]
Fase 1  AGENTS.md, arquitetura, esquema, plano              [concluída e aprovada]
Fase 2  Esqueleto do projeto + 4 ferramentas de exemplo    [concluída]
Fase 3  T1–T6 (DAG abaixo)                                  [T1–T6 concluídas]
Fase 4  Organização do catálogo (O1–O5, abaixo)            [documentação em aprovação]
```

> Status em 2026-12-31: T1, T2, T3 e T4 foram entregues por workers e integradas em `master`
> após revisão; T5 (ponte Tauri) e T6 (QA/build) foram executadas pelo coordenador com modelo
> DeepSeek Flash pago, por instrução do humano após o limite do modelo gratuito. Evidências em
> [`docs/verificacao.md`](verificacao.md).
>
> Fase 4 (organização/catalogação) adicionada em 2026-12-31: arquitetura em `docs/arquitetura.md` §15
> e plano abaixo. **A implementação só começa após aprovação humana desta documentação.**

### Fase 0 — Pré-requisitos (concluída)

Verificado neste host Windows em 2026-12-31:

| Item | Situação |
| --- | --- |
| Rust | Instalado via `winget` (`Rustlang.Rustup`): `rustc 1.101.0`, `cargo 1.101.0`, toolchain `stable-x86_64-pc-windows-msvc`. |
| Node / npm | `node v26.15.1`, `npm 12.2.3` (já presentes). |
| Build Tools C++ | Visual Studio Build Tools 2026 (`18.13.2`) com `VC.Tools.x86.x64` (MSVC 14.52) e Windows SDK `10.0.26100.0` (já presentes). |
| WebView2 | Runtime `159.0.4402.78` presente. |
| Git / Python | `git`, `python` (3.15) presentes. |
| Linux | Dependências nativas (`webkit2gtk-4.1`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `patchelf`, `build-essential`, `libssl-dev`) não são instaláveis neste host; validação nativa Linux fica registrada como pendente para ambiente Linux. |

### Fase 1 — Fundação documental (este commit)

Entregáveis:

- `AGENTS.md`
- `docs/arquitetura.md`
- `docs/jys-json.md`
- `docs/jys.schema.json`
- `docs/plano-de-tarefas.md`

**Portão:** aprovada pelo humano em 2026-12-31 com as correções: T3 depende de T1 e T2; `cli` sem `run` em nenhum SO é erro; resolução de `argv[0]` relativo definida e testada. Commitada no `master`; execução segue até a finalização.

### Fase 2 — Esqueleto e ferramentas de exemplo (coordenador, antes de workers)

Objetivo: workspace compilando e executando o app mínimo, com contrato de API visível para os workers. Nenhum worker é criado antes do commit desta fase.

Entregáveis:

1. **Workspace Rust:** `Cargo.toml` na raiz com membros `crates/core` e `src-tauri`; `crates/core/Cargo.toml` sem Tauri; `src-tauri/Cargo.toml` com Tauri 2.
2. **Esqueleto do core:** módulos `model`, `manifest`, `discovery`, `watcher`, `execution`, `state`, `integrations`, `scaffold`, `paths`, `error`; tipos públicos e assinaturas da fachada compilando com stubs `unimplemented` documentados; testes mínimos de compilação.
3. **npm workspaces:** `package.json` raiz (scripts e `@tauri-apps/cli`) + `app/package.json` (Svelte 5, Vite, TypeScript, `@tauri-apps/api`, `@fontsource/inter`, `marked`, `dompurify`, Vitest); `app/` com shell mínimo no tema escuro e `src/lib/api.ts` tipado.
4. **Casca Tauri:** `src-tauri/tauri.conf.json`, `build.rs`, `capabilities/default.json`, `src/main.rs`/`lib.rs` mínimos, janela abrindo com a UI; CSP restritiva inicial.
5. **Ferramentas de exemplo (uma por interface):**
   - `tools/exemplo-app` — interface `app` (HTML autocontido, usuário `human`).
   - `tools/exemplo-cli` — interface `cli` (Python, usuários `human` + `agent`, argumentos de exemplo).
   - `tools/exemplo-mcp` — interface `mcp` (servidor MCP stdio em Python sem dependências externas, usuário `agent`; `commands.<so>.mcp`).
   - `tools/exemplo-skill` — interface `skill` (`SKILL.md` com frontmatter, usuário `agent`).
   - Todos com `jys.json` válido, `README.md` e `version: 0.1.0`, `category: "exemplos"`.
6. **`.gitignore`** cobrindo `target/`, `node_modules/`, `app/dist/`, artefatos locais de integração (`.mcp.json`, `.opencode/opencode.json*`, `.opencode/skills/`, `.github/skills/`, `.copilot/mcp-config.json`, `.copilot/skills/`), bancos/logs locais, `.env*`, chaves/certificados.
7. Verificação: `cargo check --workspace`, `npm install`, `npm run check`, `npm run build` verdes; commit `chore: cria esqueleto do projeto e ferramentas de exemplo`.
8. **Portão:** aprovação humana do esqueleto antes de criar workers.

## DAG da Fase 3

```text
F2 (esqueleto em master)
 │
 ├──► T1 (Copilot)   manifesto, descoberta, watcher ──┐
 │                                                     ├──► T3 (OpenCode Flash Free) ──┐
 ├──► T2 (OpenCode)  execução, SQLite, logs, argv[0] ─┘    integrações + scaffold       │
 │                                                                                      ├──► T5 (OpenCode) ──► T6 (Copilot)
 └──► T4 (Copilot)   frontend Svelte (API mock) ───────────────────────────────────────┘    ponte Tauri        QA + build
```

- **T1**, **T2** e **T4** são independentes entre si.
- **T3** depende de **T1 e T2** (manifesto/validação de T1; ledger SQLite e resolvedor de `argv[0]` de T2).
- **T5** depende de **T1, T2, T3 e T4**.
- **T6** depende de **T5**.

### Ondas de execução

| Onda | Tarefas em paralelo | Condição de início |
| --- | --- | --- |
| 1 | **T1**, **T2**, **T4** | F2 aprovada e commitada em `master`; cada worker em worktree próprio a partir de `master`. |
| 2 | **T3** | T1 e T2 revisadas, aprovadas e mergeadas em `master` (T3 usa o validador/manifesto de T1, o ledger SQLite e o resolvedor de `argv[0]` de T2). |
| 3 | **T5** | T1, T2, T3 e T4 revisadas, aprovadas e mergeadas. |
| 4 | **T6** | T5 revisada, aprovada e mergeada. |

T1, T2 e T4 são independentes porque:

- T1 edita `crates/core/src/{manifest,discovery,watcher}.rs` e testes correspondentes; só usa tipos de `model.rs` já definidos na F2.
- T2 edita `crates/core/src/{execution,state}.rs` (e um módulo de aprovação, se necessário) e testes correspondentes; não toca nos arquivos de T1.
- T4 edita apenas `app/**` e trabalha contra `app/src/lib/api.ts` com mocks, sem depender da implementação Rust.
- A fachada `lib.rs` e `model.rs` são congeladas na F2; se um worker precisar mudar o contrato compartilhado, deve pedir ao coordenador em vez de editar.

## Tarefas detalhadas

### T1 — Core: manifesto, descoberta e watcher

- **Modelo:** Copilot (Auto).
- **Depende de:** F2.
- **Caminhos permitidos:** `crates/core/src/manifest.rs`, `crates/core/src/discovery.rs`, `crates/core/src/watcher.rs`, `crates/core/tests/manifest_*.rs`, `crates/core/tests/discovery_*.rs`, `crates/core/tests/watcher_*.rs` (e módulos de teste privados dentro desses arquivos).
- **Objetivo:** implementar o caminho de leitura do catálogo conforme `docs/jys-json.md` e `docs/arquitetura.md` §4.
- **Escopo:**
  1. `manifest`: parse + validação completa do schema v1 e regras cruzadas (lista de erros com código, caminho JSON e mensagem); cálculo do `fingerprint` SHA-256 canônico; normalização da representação; construção de `argv` CLI a partir dos valores (validação de obrigatórios, tipos, default, flags/posicionais).
  2. `discovery`: varredura de `tools/`, detecção de pasta sem manifesto, JSON inválido, id divergente, ids duplicados, warnings de docs/entradas/SO, leitura de `README.md`/`SKILL.md`, montagem de `ToolSnapshot` e comparação para supressão de eventos redundantes.
  3. `watcher`: `notify` recursivo + observação do pai para recriação de `tools/`, debounce de 250 ms, filtro de caminhos relevantes, callback/`mpsc` de mudança e parada limpa; falha de watcher vira erro recuperável.
- **Critérios de aceite:**
  - Todos os códigos de erro/warning da tabela de `docs/jys-json.md` têm teste.
  - Manifestos inválidos nunca causam panic; snapshot contém os problemas e as ferramentas válidas restantes.
  - `cli` sem nenhum `commands.<so>.run` (inclusive quando só há `mcp`) é erro `missing_command`; `mcp` sem nenhum comando efetivo (`mcp` ou `run`) em nenhum SO também é erro; ausência em apenas um SO é warning `unsupported_os`.
  - `id` diferente da pasta e ids duplicados são rejeitados.
  - Caminhos `../`, absolutos, com `\` ou `:` são rejeitados; caminhos válidos são canonicalizados dentro da pasta.
  - Watcher detecta criação, alteração de `jys.json` e remoção de pasta com debounce (teste de integração real em diretório temporário, com timeout folgado e sem flakiness).
  - `cargo test -p jysnexus-core` verde.
- **Evidência de entrega:** relatório com testes executados, commit na branch e riscos.

### T2 — Core: execução, aprovação, SQLite e logs

- **Modelo:** OpenCode (`opencode/deepseek-v4.1-flash-free`).
- **Depende de:** F2.
- **Caminhos permitidos:** `crates/core/src/execution.rs`, `crates/core/src/state.rs`, `crates/core/tests/execution_*.rs`, `crates/core/tests/state_*.rs`.
- **Objetivo:** implementar execução controlada, consentimento de primeira execução, histórico/logs em SQLite e retenção, conforme `docs/arquitetura.md` §5 e §10.
- **Escopo:**
  1. `state`: abertura do SQLite, PRAGMAs, migrações via `user_version` (v1 com `preferences`, `tool_approvals`, `runs`, `run_logs`, `integrations`), preferências, aprovações por `(tool_id, fingerprint)`, histórico de execuções, gravação/leitura de logs, prune (200 execuções/30 dias), marcação de execuções órfãs como `interrupted`, métodos de ledger de integrações (CRUD) para T3.
  2. `execution`: `RunManager` em tokio com uma execução ativa por ferramenta, limite de 8, spawn direto sem shell, injeção de `argv` CLI já montado por `manifest`/`model`, captura de stdout/stderr, remoção de ANSI, eventos `RunLog`/`RunStatus`, ring buffer de 10.000 linhas, writer em lote (~100 ms/100 linhas), truncamento em 20.000 linhas persistidas, `stop_run` com encerramento gracioso e forçado de toda a árvore (Job Object no Windows, grupo no Unix), limpeza de todos os processos no shutdown.
  3. **Resolvedor de `argv[0]`** (função pública reutilizada por T3/T5), conforme `docs/arquitetura.md` §5.1.1: `cwd` resolvido e confinado; nome simples somente via `PATH` (Windows: `.exe`/`.com` via `PATHEXT`, rejeitando `.bat`/`.cmd`; Linux: arquivo regular com bit `x`); caminho relativo resolvido contra o `cwd` (Windows tenta `.exe` depois `.com`; Linux usa o arquivo exato), canonicalizado e confinado a `tool_dir`; absoluto como está; o caminho absoluto resolvido substitui `argv[0]` no spawn e é exposto no preview/histórico. Erros: `CwdInvalid`, `ProgramNotFound`, `ProgramNotExecutable`, `ProgramEscapesTool`.
  4. Fluxo de aprovação no core: `start_run` retorna `ApprovalRequired` quando o fingerprint atual não está aprovado (com comando resolvido, `cwd` absoluto e permissões no preview); `confirm_and_start_run` grava aprovação e inicia; nunca inicia processo antes disso.
- **Critérios de aceite:**
  - Testes de: stdout/stderr, exit 0, exit ≠ 0, comando inexistente, `cwd` inválido, limite de concorrência/uma execução por ferramenta, argumentos com espaços/metacaracteres sem interpretação de shell, stop de processo que gera filhos (verificar que o filho também morre), logs persistidos e recuperados, truncamento, retenção, aprovação por hash e invalidação quando o hash muda, órfãos marcados como `interrupted`.
  - Testes de resolução de `argv[0]`: no Windows, `cwd` + `bin/app` encontra `bin/app.exe` (e `.com`), caminho já com `.exe`, arquivo `.bat`/`.cmd` rejeitado, escape com `..` rejeitado, nome simples ausente do `PATH` não cai no `cwd`; em Linux (lógica Unix testável + `cfg(unix)`), `cwd` + `bin/app` usa o arquivo exato com bit `x`, sem bit `x` retorna `ProgramNotExecutable`, escape é rejeitado e nome simples é buscado só no `PATH`. Testar também `cwd` relativo diferente de `"."` e um caso real de spawn de script/executável relativo no Windows (ex.: cópia de `python.exe` ou executável de teste em `bin/`).
  - Escrita de logs em lote não bloqueia os leitores; locks de SQLite não são mantidos durante espera de processo.
  - Testes rodam em Windows; caminhos Unix compilam sob `cfg` e a lógica testável é coberta.
  - `cargo test -p jysnexus-core` verde.
- **Evidência de entrega:** relatório com testes executados, commit na branch e riscos.

### T4 — Frontend: shell, catálogo, busca, detalhes, agentes e scaffold

- **Modelo:** Copilot (Auto).
- **Depende de:** F2 (não depende de T1/T2/T3 mergeados; usa `api.ts` com mocks).
- **Caminhos permitidos:** `app/**` (exceto `app/package.json` e `app/vite.config.ts` sem autorização do coordenador), `app/src/**`, `app/tests/**`.
- **Objetivo:** entregar a interface completa da v1 conforme `docs/arquitetura.md` §6 e §8.3, pronta para a ponte Tauri de T5.
- **Escopo:**
  1. Design system em tokens CSS: tema escuro grafite/roxo, Inter local, foco visível, responsivo; shell com sidebar recolhível (persistida via preferência), topbar, toasts, estados de carregamento/erro/vazio.
  2. Catálogo: cards, filtros por tipo (App/CLI/MCP/Skill) e usuário (Humano/Agente), filtro opcional de categoria, contadores; visão "Problemas" com erros/warnings e botão Reescanear.
  3. Busca Ctrl+K (command palette) com ranqueamento, navegação por teclado, foco preso, Esc; atalhos `?` (ajuda) e `g h` (início).
  4. Detalhes: abas condicionais Documentação (Markdown sanitizado), Tela (iframe sandbox com URL fornecida pela API), Executar (formulário de args, Executar/Parar, status, console de logs com auto-scroll e limite de linhas, confirmação de primeira execução com comando/cwd/permissões, carregar logs anteriores) e Agentes (toggles OpenCode/Copilot para MCP/skill, estados active/inactive/modified/conflict/error, explicação do que será alterado, erros sem quebrar a tela).
  5. Diálogo "Nova ferramenta" com validação de id, escolha de template, campos e resumo; integração via `api.scaffoldTool`.
  6. Acessibilidade e teclado em todos os fluxos; labels ARIA; `role="log"` no console; sem HTML de log.
  7. Testes Vitest + Testing Library com API mockada: filtros/busca, palette por teclado, montagem do formulário de args, fluxo de aprovação, estados de execução/logs, toggles de integração, diálogo de scaffold. `npm run check`, `npm run test` e `npm run build` verdes.
- **Fora de escopo:** alterar o contrato de `api.ts` sem alinhar com o coordenador; implementar Tauri; editar `src-tauri/`.
- **Evidência de entrega:** relatório com checks executados, capturas/descrição dos fluxos se possível, commit na branch.

### T3 — Core: integrações de agentes e scaffold de ferramentas

- **Modelo:** OpenCode (`opencode/deepseek-v4.1-flash-free`).
- **Depende de:** T1 e T2 revisadas, aprovadas e mergeadas (T1 fornece validação/manifesto; T2 fornece o ledger SQLite em `state.rs` e o resolvedor de `argv[0]` reutilizado na ativação MCP).
- **Caminhos permitidos:** `crates/core/src/integrations.rs` (e subdiretório `integrations/` se necessário), `crates/core/src/scaffold.rs`, `crates/core/templates/**`, `crates/core/tests/integration_*.rs`, `crates/core/tests/scaffold_*.rs`; ajustes mínimos em `state.rs` apenas para ledger, se indispensável e documentados.
- **Objetivo:** implementar ativação segura de MCP/skills para OpenCode e GitHub Copilot e criação de ferramentas a partir de templates, conforme `docs/arquitetura.md` §8 e §9.
- **Escopo:**
  1. Integrações:
     - Detecção do config OpenCode de projeto (`.opencode/opencode.jsonc`, `.opencode/opencode.json`, `opencode.jsonc`, `opencode.json`; criar `.opencode/opencode.json` se nenhum existir) e edição JSONC preservando comentários/formatação (`jsonc-parser`), chave `mcp.servers["jysnexus-<id>"]`.
     - `.mcp.json` para Copilot com `mcpServers["jysnexus-<id>"]` no formato portátil (`type: "local"`, `command`, `args`, `cwd`, `tools: ["*"]`).
     - A ativação MCP resolve `argv[0]` e `cwd` pelo resolvedor de T2 (`docs/arquitetura.md` §5.1.1) e grava caminhos absolutos; os testes usam `bin/app` relativo em `cwd` e conferem o caminho gravado.
     - Skills: link/junction em `.opencode/skills/<id>` e `.github/skills/<id>` apontando para `tools/<id>`.
     - Merge seguro com ledger: idempotência, atualização somente do que é nosso, conflito sem escrita quando a entrada foi modificada ou não é nossa, desativação só do que é nosso, arquivo inválido nunca sobrescrito, escrita atômica, rollback em falha, verificação de `agent` em `users` e de interface/SO.
     - `list_activations` / `set_activation` com estados `active`, `inactive`, `modified`, `conflict`, `error`.
  2. Scaffold:
     - Templates embutidos `cli-python`, `mcp-python`, `skill`, `app-html` (manifesto, README, fontes; MCP Python sem dependências externas com handshake mínimo).
     - Validação do id, recusa de pasta existente, criação em temporário + rename, limpeza em erro, validação do manifesto gerado pelo validador do core.
  3. Testes:
     - Preservação de chaves e comentários existentes em JSONC; criação de config ausente; conflito quando entrada alheia/modificada; idempotência; desativação segura; entrada removida manualmente; arquivo malformado intacto; comando MCP com `argv[0]` relativo resolvido para caminho absoluto; links/junctions (criar, verificar destino, remover só o nosso, conflito com pasta real); todos os templates gerados passam no validador; scaffold não sobrescreve; falha limpa.
- **Critérios de aceite:** `cargo test -p jysnexus-core` verde; nenhum teste depende de configs globais reais do usuário (usar diretórios temporários e `HOME`/`COPILOT_HOME` isolados quando necessário).
- **Evidência de entrega:** relatório com testes, decisões de formato verificadas na documentação oficial, commit na branch e riscos.

### T5 — Ponte Tauri 2 e execução integrada

- **Modelo:** OpenCode (`opencode/deepseek-v4.1-flash-free`).
- **Depende de:** T1, T2, T3 e T4 revisadas, aprovadas e mergeadas.
- **Caminhos permitidos:** `src-tauri/**`, `crates/core/src/lib.rs` (somente fiação da fachada, se necessário), `app/src/lib/api.ts` (somente ajuste de tipos/transporte acordado com o coordenador), `app/src/lib/bindings.svelte.ts` se criado na F2, testes em `src-tauri/tests/**`.
- **Objetivo:** substituir os mocks pela implementação real, expondo todos os comandos/eventos e o protocolo de tela de ferramenta.
- **Escopo:**
  1. Estado gerenciado `Core` inicializado com paths resolvidos (`JYSNEXUS_HOME` > preferência > dev > cwd > data_dir/workspace), migrações, prune e watcher em background; eventos do core → eventos Tauri (`workspace://changed`, `run://log`, `run://status`).
  2. Comandos Tauri finos e assíncronos para todo o contrato de `api.ts`: listar/detalhar/ler doc, iniciar/confirmar/parar execução (com preview do comando já resolvido: `argv[0]` absoluto + `cwd` absoluto), logs, integrações, scaffold, preferências, rescan, URL da tela `app`.
  3. Protocolo `jys-app://` (ou `http://jys-app.localhost` no Windows) servindo apenas arquivos dentro de `tools/<id>/`, com canonicalização/path traversal, cabeçalhos corretos e CSP condicionada por `network`; iframe sandbox em T4 compatível.
  4. CSP da janela principal restritiva; capabilities mínimas; plugin opener apenas para http/https; shutdown encerra execuções ativas.
  5. Abertura rápida: janela não espera a varredura; UI recebe snapshot via comando assíncrono e eventos; nenhuma chamada bloqueia a thread principal.
  6. Testes de unidade da casca onde possível (resolução de paths, montagem de URL, validação de caminho no protocolo) e smoke manual com `npm run tauri dev`.
- **Critérios de aceite:** `cargo check --workspace`, `cargo test --workspace`, `npm run check`, `npm run test`, `npm run build` verdes; app abre, lista os 4 exemplos, executa `exemplo-cli` com aprovação, para um processo, mostra logs, renderiza `exemplo-app` no iframe, ativa/desativa MCP e skill em workspace de teste sem perder config existente e cria ferramenta pelos 4 templates.
- **Evidência de entrega:** relatório com checks, roteiro do smoke e resultados, commit na branch.

### T6 — QA final, hardening e build de bundle

- **Modelo:** Copilot (Auto).
- **Depende de:** T5 revisada, aprovada e mergeada.
- **Caminhos permitidos:** testes em `crates/core/tests/**`, `app/tests/**`, `src-tauri/tests/**`, `tools/exemplo-*/**` (somente correções e testes), `docs/verificacao.md` (novo). Não corrigir código de produção diretamente: reportar ao coordenador para devolver ao dono.
- **Objetivo:** verificação independente da v1 contra os critérios de aceite do usuário.
- **Escopo:**
  1. Roteiro de smoke completo em `docs/verificacao.md`: abertura, catálogo, filtros, Ctrl+K, detalhes, docs, execução com aprovação, cancelamento, logs, stop de árvore, tela app em sandbox, ativação MCP/skill com config pré-existente preservada, desativação, scaffold dos 4 templates, ferramenta inválida aparecendo em Problemas, watcher criando/alterando/removendo pastas.
  2. Teste real do servidor MCP de exemplo via stdio (initialize → tools/list → tools/call) e validação dos manifestos das 4 ferramentas de exemplo.
  3. Testes de carga simples de logs (processo que imprime muitas linhas) para confirmar UI responsiva e limites de buffer/persistência.
  4. `npm run tauri build` completo no Windows e registro do artefato gerado.
  5. Relatório de defeitos encontrados (com passos de reprodução) e lista de riscos residuais; correções de produção voltam aos donos das tarefas.
- **Critérios de aceite:** todos os checks verdes; build de bundle gerado; relatório de QA sem defeitos bloqueantes abertos ou com bloqueios explicitamente aceitos pelo humano.
- **Evidência de entrega:** `docs/verificacao.md`, commit na branch e relatório de QA.

## Fase 4 — Organização do catálogo (pós-v1)

**Objetivo:** catalogar as ferramentas do usuário (status, coleções e tags, favoritos e recentes, página da ferramenta, relações, busca ampliada e atalhos externos). **Fora de escopo:** verificações, instalações, automações, alterações em `tools/`/`jys.json`/fingerprint/aprovações ou redesenho visual.

**Regras de arquitetura (fonte: `docs/arquitetura.md` §15):**
- Organização versionável em `<workspace>/.jysnexus/organization.json`, fora de `tools/`, fora do `.gitignore`; só recentes no SQLite (`recent_tools`, migração `user_version` 2).
- Dados de ferramentas renomeadas/removidas nunca são apagados: aparecem como órfãos e podem ser religados ou excluídos só por ação explícita.
- Lógica (parse, validação, CRUD, órfãos, relações, busca, atalhos) no core; ponte Tauri fina; UI mantém tokens/visual atual.
- Sem novas dependências obrigatórias; usar crates já presentes no workspace quando possível (justificar qualquer exceção).

**Ordem de implementação (instrução do humano):** começar por **status, coleções e página da ferramenta** (Onda A). Relações, favoritos/recentes, Ctrl+K ampliado e atalhos entram na Onda B.

```text
Onda A (primeira entrega): O1 (core) ──► O2 (ponte Tauri) ──► O3 (UI status/coleções/página/órfãos)
Onda B (complemento):      O4 (UI favoritos/recentes/relações/busca/atalhos) ──► O5 (QA + build)
```

### O1 — Core: organização versionável, órfãos, recentes, busca e atalhos

- **Caminhos permitidos:** `crates/core/src/organization.rs` (novo), `crates/core/src/{lib,model,state,error,watcher,paths}.rs` (ajustes mínimos), `crates/core/tests/organization_*.rs`, `crates/core/tests/state_*.rs` (migração v2). Sem tocar em `manifest.rs`/`discovery.rs` além do necessário para expor docs para busca; `jys.json` intocado.
- **Escopo:**
  1. `organization`: esquema tipado do §15.2, leitura/validação/escrita atômica de `.jysnexus/organization.json` (arquivo ausente = vazio; inválido/versão desconhecida/campos desconhecidos → `InvalidConfig` sem sobrescrita), saída estável ordenada; limites defensivos do §15.2.
  2. Operações: status (padrão `development`; `archived` oculto por padrão na UI), coleções (CRUD, múltiplas por ferramenta), tags normalizadas, favorito, página (`purpose`, `howTo`, `examples`, `notes`, `pending` com ids estáveis), relações `uses` + inversa calculada (`usedBy`), com rejeição de autorelação/duplicatas e preservação de alvos órfãos.
  3. Órfãos: detectar entradas sem ferramenta válida no snapshot, expor `OrganizationView` com órfãos e resumo; `relink_orphan(old, new)` (erro `OrganizationConflict` se destino já tiver dados, sem escrita), `delete_orphan(id)` explícito; nunca apagar automaticamente; ferramenta recriada com mesmo id religa sozinha.
  4. Eventos/watcher: observar `.jysnexus/organization.json` (criar/alterar/remover, debounce 250 ms) e publicar `CoreEvent::OrganizationChanged { organization }`; mutações também emitem.
  5. Recentes no SQLite: migração `user_version` 2 com `recent_tools(tool_id PRIMARY KEY, opened_at NOT NULL)`; `mark_tool_opened`, `get_recent_tools` (máx. 12, deduplicado, somente ferramentas válidas e não arquivadas); preservar migração v1.
  6. Busca: `search_catalog(query, include_archived) -> Vec<SearchHit>` case/diacrítica-insensível sobre metadados, tags, página/pendências e `README.md`/`SKILL.md` (limite 512 KiB), com ranqueamento, origem (`metadata`/`tag`/`page`/`docs`), snippet, exclusão de arquivadas por padrão; leitura de docs em `spawn_blocking`.
  7. Atalhos: helper puro para validar/substituir `{path}` em templates de argv (preferências `shortcut.editor.argv`/`shortcut.terminal.argv` como JSON array; sem shell; resolver `argv[0]` pelas regras do §5.1.1) — o spawn fica na ponte O2.
  8. Novo erro `CoreError::OrganizationConflict` (`organization_conflict`).
- **Critérios de aceite:** todos os casos de §15 e §13 (estratégia de testes) cobertos; regressão explícita de que gravar organização mantém `fingerprint` e aprovação existente; `cargo test -p jysnexus-core` e `cargo check --workspace` verdes.

### O2 — Ponte Tauri: comandos de organização, eventos e atalhos externos

- **Caminhos permitidos:** `src-tauri/**`, `app/src/lib/api.ts` (extensão do contrato; tipos existentes preservados), `app/src/lib/mock.ts`/`bindings.ts` se necessário para o contrato.
- **Escopo:**
  1. Comandos do §15.8: `get_organization`, `update_tool_meta`, `update_tool_page`, `set_tool_relations`, `create_collection`, `update_collection`, `delete_collection`, `relink_orphan`, `delete_orphan`, `get_recent_tools`, `mark_tool_opened`, `search_catalog`, `open_tool_folder`, `open_tool_editor`, `open_tool_terminal`; todos async/finos, I/O em `spawn_blocking`, erros `CoreError`.
  2. Encaminhar `CoreEvent::OrganizationChanged` para `organization://changed` (payload `OrganizationView`), junto aos eventos existentes.
  3. Atalhos: abrir pasta via API Rust do opener (sem shell, id validado no snapshot); editor/terminal leem preferências, resolvem argv no core e fazem spawn direto destacado com `cwd` = pasta da ferramenta; sem preferência → `InvalidConfig`; nenhum capability novo além do necessário (se necessário, restringir ao mínimo).
  4. Testes de serialização camelCase e de lógica pura (validação de id, montagem de argv/ambiente), sem abrir janela.
- **Critérios de aceite:** `cargo check --workspace`, `cargo test --workspace` verdes; contrato `api.ts`/mock refletindo os novos comandos.

### O3 — UI Onda A: status, coleções, tags, página da ferramenta e órfãos

- **Depende de:** O1, O2.
- **Caminhos permitidos:** `app/**` (exceto `app/package.json`/`vite.config.ts` sem autorização), `app/src/**`, `app/tests/**`.
- **Escopo:**
  1. Catálogo: badge de status e filtro de status; `archived` oculto por padrão com toggle "Mostrar arquivadas"; filtro por coleção e por tag (combinando em AND com tipo/usuário/categoria); chips de tags/coleções nos cards; CRUD de coleções em diálogo próprio.
  2. Página da ferramenta: nova aba **Organização** (Documentação permanece separada) com status, coleções, tags, "Para que serve", "Como usar", "Exemplos", "Anotações" e "Pendências" (checkboxes + adicionar/remover), com edição explícita Salvar/Cancelar, Markdown sanitizado na leitura e salvamento via API; erro de arquivo inválido exibido sem quebrar a tela.
  3. Órfãos: visão "Órfãos" (sidebar quando houver) listando entradas sem ferramenta válida com resumo, ação "Religar a…" (tratando conflito com mensagem clara) e "Excluir dados" com confirmação explícita; nunca exclusão automática.
  4. Mocks e testes Vitest cobrindo status/arquivadas/filtros, edição de página/pendências, coleções, órfãos; teclado e acessibilidade; manter tokens/visual atual. `npm run check`, `npm run test`, `npm run build` verdes.
- **Fora de escopo desta onda:** favoritos/recentes, relações editáveis, busca ampliada e atalhos (vêm em O4), embora os tipos do contrato já possam existir.

### O4 — UI Onda B: favoritos/recentes, relações, Ctrl+K ampliado e atalhos

- **Depende de:** O3.
- **Caminhos permitidos:** `app/**` (mesmas restrições de O3), `app/tests/**`.
- **Escopo:**
  1. Tela inicial: seções **Favoritos** e **Recentes** acima do catálogo (quando houver itens), toggle de favorito no card e no detalhe; registrar `mark_tool_opened` ao abrir detalhe; respeitar arquivadas ocultas e recarga por eventos.
  2. Aba Organização: seção de relações "Usa" (adicionar/remover com seletor de ferramentas, sem duplicar/autorelação) e "Usada por" (calculada, somente leitura), marcando alvos órfãos.
  3. Ctrl+K: busca assíncrona via `search_catalog` (debounce), mostrando origem (`tag`, `página`, `documentação`, etc.) e snippet; opção "incluir arquivadas"; query vazia mantém ações/recentes; navegação por teclado atual preservada.
  4. Atalhos: botões **Abrir pasta**, **Abrir no editor**, **Abrir terminal** no cabeçalho do detalhe, com erro amigável quando editor/terminal não configurados; diálogo **Preferências** para editar `shortcut.editor.argv` e `shortcut.terminal.argv` (validação de JSON array e aviso de que não há shell/detecção automática).
  5. Mocks e testes Vitest para favoritos/recentes, relações nos dois sentidos, busca em tags/anotações/documentação com origem, atalhos e preferências. Checks verdes.
- **Critérios de aceite:** todos os requisitos 1–7 da fase atendidos; `npm run check`, `npm run test`, `npm run build` verdes.

### O5 — QA final da organização e documentação

- **Depende de:** O4.
- **Caminhos permitidos:** testes em `crates/core/tests/**`, `src-tauri/tests/**`, `app/tests/**`, `docs/verificacao.md`, `docs/arquitetura.md`/`docs/plano-de-tarefas.md` (status).
- **Escopo:** rodar `cargo check --workspace`, `cargo test --workspace`, `npm run check`, `npm run test`, `npm run build` e `npm run tauri build`; smoke manual do fluxo (status/arquivadas, coleções/tags, página, órfãos, favoritos/recentes, relações, Ctrl+K com tags/notas/docs, atalhos com e sem preferência); confirmar que gravar organização não muda fingerprint nem pede aprovação; registrar evidências e riscos em `docs/verificacao.md`.
- **Critérios de aceite:** checks verdes, bundle gerado, evidências registradas; nenhuma verificação/instalação/automação adicionada.

## Matriz de rastreabilidade da organização

| Requisito da fase | Onde é atendido |
| --- | --- |
| 1. Status (ideia, em desenvolvimento, pronta, arquivada; arquivadas ocultas) | O1 + O2 + O3 |
| 2. Coleções e tags (várias por ferramenta) | O1 + O2 + O3 |
| 3. Favoritos e recentes no topo da tela inicial | O1 (recentes SQLite, favorito no arquivo) + O2 + O4 |
| 4. Página da ferramenta (para que serve, como usar, exemplos, anotações, pendências) | O1 + O2 + O3 |
| 5. Relações "usa"/"usada por" | O1 + O2 + O4 |
| 6. Ctrl+K sobre documentação, tags e anotações | O1 + O2 + O4 |
| 7. Atalhos para pasta, editor e terminal | O1 (resolução) + O2 (spawn) + O4 (UI) |
| Organização versionável fora de `tools/`, sem afetar fingerprint/aprovação | O1 + §15.1; teste de regressão em O1 |
| Renomeada/removida vira órfão religável, sem apagar dados | O1 + O2 + O3 |
| Lógica no core e visual atual preservado | O1/O2 + O3/O4 |

## Matriz de rastreabilidade (requisito → tarefas)

| Requisito da v1 | Onde é atendido |
| --- | --- |
| 1. Varrer `tools/`, validar `jys.json`, mostrar erros sem travar | T1 (core) + T4 (Problemas) + T5 (fiação) |
| 2. Atualizar lista em criação/alteração/remoção de pasta | T1 (watcher) + T4 (recarga) + T5 (evento) |
| 3. Tela inicial com cards, filtros por tipo/usuário e busca Ctrl+K | T4 (+ T5) |
| 4. Detalhes com documentação, executar, parar e logs | T2 (execução/logs) + T3 (docs no core) + T4 (UI) + T5 (fiação) |
| 5. Ativar MCPs e skills sem apagar configurações existentes | T3 (core) + T4 (toggles) + T5 (fiação) |
| 6. Criar nova ferramenta a partir de modelo | T3 (templates/scaffold) + T4 (diálogo) + T5 (fiação) |
| Design: tema escuro grafite/roxo, sidebar recolhível, Inter, teclado | T4 |
| Abertura rápida e UI que não trava em execuções | T2 + T4 + T5 |
| Confirmação na primeira execução (e por mudança de manifesto) | T2 + T4 + T5 |
| Segredos fora do git | F2 (`.gitignore`), T3 (sem credenciais), revisão do coordenador em todo merge |
| Testes no core e build verificado a cada tarefa | Critérios de aceite de T1–T6 + revisão do coordenador |

## Riscos e mitigações

| Risco | Impacto | Mitigação |
| --- | --- | --- |
| Formatos de config de OpenCode/Copilot mudarem | Integração grava formato errado | Formatos documentados na arquitetura (verificados em dez/2026), adaptadores isolados e testados; conflito nunca sobrescreve; fácil atualizar. |
| Edição de JSONC remover comentários | Perda de configuração do usuário | `jsonc-parser` com edições pontuais; testes explícitos de preservação; conflito em vez de rewrite. |
| Parada não matar processos filhos | Processo órfão | Job Object no Windows / grupo no Unix; teste com processo pai que gera filho. |
| Logs intensos travarem UI | Congelamento | Buffer limitado, writer em lote, eventos em lote, truncamento persistido, teste de carga em T6. |
| Watcher falhar ou gerar eventos duplicados | Lista desatualizada ou recargas excessivas | Debounce, comparação de snapshot, fallback manual "Reescanear", teste de integração real. |
| Implementação Linux não verificada nativamente | Regressão específica de Linux | Código específico isolado por `cfg`, testes de lógica independentes de SO, build Linux documentado como pendência para ambiente próprio. |
| Protocolo customizado `jys-app` divergir entre Windows/Linux | Tela `app` não carrega | Isolar montagem de URL e headers em `src-tauri`; testar no smoke; fallback documentado de iframe sandbox se necessário, com aprovação do coordenador. |
| Escopo grande de T4/T5 atrasar a onda | Bloqueio de dependentes | Contrato `api.ts` e tipos congelados na F2; T4 trabalha com mocks; revisão antecipada do coordenador. |

## Próximo passo imediato

1. Aprovação humana da documentação da Fase 4 (`docs/arquitetura.md` §15 e seção "Fase 4" deste plano).
2. Após a aprovação, começar pela Onda A: O1 (core) → O2 (ponte Tauri) → O3 (UI de status, coleções/tags, página da ferramenta e órfãos), seguindo depois O4 (favoritos/recentes, relações, Ctrl+K, atalhos) e O5 (QA/build).
3. A Fase 1–3 (v1) está concluída e verificada em `docs/verificacao.md`.
