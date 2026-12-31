# AGENTS.md — JysNexus

Guia para pessoas e agentes de IA que trabalham neste repositório. Leia antes de alterar qualquer arquivo. As decisões de arquitetura estão em [`docs/arquitetura.md`](docs/arquitetura.md), o contrato de manifesto em [`docs/jys-json.md`](docs/jys-json.md) e o plano de execução em [`docs/plano-de-tarefas.md`](docs/plano-de-tarefas.md).

## O que é

JysNexus reúne ferramentas independentes (pasta em `tools/` com um `jys.json`) em um único aplicativo desktop. Algumas ferramentas servem ao humano, outras aos agentes de IA, outras a ambos. O app descobre, valida, documenta, executa e integra essas ferramentas.

- **Stack:** Tauri 2 (Rust) + Svelte 5 + TypeScript + Vite; SQLite local via `rusqlite` (`bundled`).
- **Alvos:** Windows e Linux nativos. Web é etapa futura.
- **Idioma:** documentação e textos de UI em português (pt-BR); identificadores de código, schema e códigos de erro em inglês.

## Estrutura

```text
app/                  interface Svelte + TypeScript (workspace npm)
src-tauri/            casca Tauri 2: comandos, eventos, estado, protocolo de app
crates/core/          lógica pura em Rust, sem dependência de Tauri
tools/<id>/           uma ferramenta independente por pasta, com jys.json
docs/                 arquitetura, contrato jys.json, JSON Schema e plano
AGENTS.md             este guia
```

## Invariantes (não negociáveis)

1. **`crates/core` não depende de Tauri.** Nada de `tauri::*` no core. A camada Tauri é só adaptação fina (comandos, eventos, paths do sistema). O core deve poder ser embutido em um servidor web no futuro.
2. **Nenhuma ferramenta executa sem confirmação explícita do humano na primeira vez.** A aprovação é vinculada ao hash SHA-256 do manifesto (id, versão, comandos, permissões e interfaces). Se o manifesto mudar, o app pede aprovação de novo. O core decide; a UI apenas mostra o diálogo e chama o comando de confirmação.
3. **Sem shell implícito.** Comandos são `argv` executados diretamente, nunca por `cmd`, `powershell` ou `sh -c`. `argv[0]` é resolvido pelo core antes do spawn: nome simples somente via `PATH`; caminho relativo a partir do `cwd` resolvido (Windows aceita apenas `.exe`/`.com`, tentando esses sufixos; Linux exige arquivo regular com bit `x`); absoluto como está. `cwd`, caminhos de interface e `argv[0]` relativo precisam ficar dentro da pasta da ferramenta. Detalhes em `docs/arquitetura.md` §5.1.1.
4. **Integrações nunca destroem configuração existente.** Ao ativar MCP/skill, faça merge preservando chaves, entradas e comentários (JSONC). Nunca sobrescreva entrada que não tenha sido criada pelo JysNexus ou que o usuário tenha modificado; nesse caso retorne conflito e não escreva. Toda escrita de config é atômica e só remove o que o ledger de integrações comprova que é nosso.
5. **Segredos nunca vão para o git.** Não commite `.env`, tokens, chaves, bancos locais, logs nem artefatos de ativação (veja `.gitignore`). O JysNexus não persiste segredos em SQLite; integrações são geradas sem credenciais e referenciam variáveis de ambiente quando necessário.
6. **A interface nunca bloqueia.** Varredura, banco, leitura de arquivos e processos rodam fora da thread da UI; execuções são assíncronas e logs chegam por eventos em lote. O app abre e mostra a lista mesmo com manifestos inválidos.
7. **Erros de ferramenta não derrubam o app.** Um `jys.json` inválido vira um item na lista de problemas, com caminho, código e mensagem. Nunca `panic`/`unwrap` em entrada do usuário.
8. **`docs/jys.schema.json` e `docs/jys-json.md` são o contrato.** Mudou o schema? Atualize os dois, o validador do core, os testes e os templates na mesma entrega. `schemaVersion` só sobe com migração documentada.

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
- Testes do core não podem depender de Tauri, rede ou serviços externos. Use diretórios temporários e processos de teste simples (o próprio binário de teste ou `python`/`node` disponíveis).
- O build completo do bundle (`npm run tauri build`) é exigido nos marcos de integração e na entrega final.
- Não há verificação nativa de Linux neste host Windows; código específico de Linux deve ser isolado por `cfg` e coberto por testes de lógica independentes de SO sempre que possível. Isso é uma limitação registrada, não um motivo para omitir o suporte.

## Convenções de código

- **Rust:** edition 2021, `rustfmt` padrão, sem `unsafe` fora de módulos de plataforma documentados. Erros com `thiserror`; códigos estáveis em `CoreError`. Funções públicas documentadas quando o contrato não for óbvio. Prefira estruturas tipadas (`serde`) a `serde_json::Value` fora dos adaptadores de config.
- **TypeScript/Svelte:** `strict: true`; componentes Svelte 5 com runes; sem `any` desnecessário. Toda chamada ao backend fica em `app/src/lib/api.ts`; componentes não chamam `invoke` diretamente. Textos da UI em pt-BR, centralizados quando repetidos.
- **CSS:** tokens em `app/src/styles/tokens.css`. Tema escuro, fundo grafite, destaque roxo, fonte Inter empacotada via `@fontsource/inter` (sem CDN). Não introduza biblioteca de UI pesada.
- **Nomes:** pastas de ferramentas e `id` em kebab-case; arquivos Rust em snake_case; componentes Svelte em PascalCase.
- **Markdown de documentação:** renderize com sanitização (sem HTML arbitrário). Logs são exibidos como texto, nunca como HTML.
- **Dependências:** justifique dependência nova no relatório da tarefa; prefira crates já usados no workspace. Não adicione telemetria, rede ou analytics.

## Fluxo de trabalho com workers (Orca)

- O coordenador mantém `master` integrável. Workers trabalham em worktrees/branches próprios, nunca em `master`, e não fazem merge.
- Cada worker recebe uma tarefa autocontida (objetivo, caminhos permitidos, contrato, critérios de aceite, checks). Não edite arquivos fora dos caminhos da sua tarefa; se precisar, peça ao coordenador.
- Ao terminar: rode os checks, faça commit na sua branch e reporte: o que mudou, arquivos, hash do commit, comandos executados com resultado, riscos/pendências.
- O coordenador revisa o diff, roda os testes/builds, pede aprovação ao humano e só então faz o merge. O merge para `master` é sempre precedido de aprovação humana explícita.
- Modelos permitidos na orquestração deste projeto: **GitHub Copilot (modo Auto)** e **OpenCode com `opencode/deepseek-v4.1-flash-free`**. Não use outros agentes nem modelos pagos da DeepSeek.

## Definição de pronto

- [ ] Comportamento implementado conforme `docs/arquitetura.md` e `docs/jys-json.md`.
- [ ] Testes novos/atualizados cobrindo caminho felizes e erros relevantes.
- [ ] Checks da área verdes; nenhum aviso novo relevante.
- [ ] Sem segredos, dados locais ou artefatos gerados no diff.
- [ ] Documentação atualizada se o contrato mudou.
- [ ] Commit na branch da tarefa com mensagem clara e relatório para o coordenador.
