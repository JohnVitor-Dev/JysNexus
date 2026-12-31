# Arquitetura — JysNexus (v2 — Catálogo)

Status: **em revisão (Fase 1 da refatoração para catálogo — 2026-12-31)**. Ver plano detalhado em [`docs/refatoracao-catalogo.md`](refatoracao-catalogo.md) e contrato da ficha em [`docs/jys-json.md`](jys-json.md).

## 1. Visão e princípios

JysNexus é um **catálogo local** para Windows e Linux. Ele lê, organiza, mostra e ajuda a abrir, rodar ou instalar ferramentas independentes, skills e MCPs usados pelo humano, por agentes de IA ou por ambos.

Princípios que guiam as decisões:

1. **O Nexus é só um catálogo.** Ele nunca dita como uma ferramenta é criada, estruturada ou executada. Toda ferramenta continua independente e funcionando sem o Nexus, em qualquer linguagem e em qualquer pasta do computador.
2. **Core puro e reutilizável.** Toda regra de negócio mora em `crates/core` (`jysnexus-core`), sem Tauri. A futura versão web/servidor reutiliza o mesmo crate; só a casca de transporte muda.
3. **Sem exigir mudanças na pasta da ferramenta.** Se uma pasta tem `jys.json`, o Nexus lê a ficha de lá; se não tem, o usuário pode catalogá-la mesmo assim e o Nexus salva a ficha externamente (`<data_dir>/catalog.json`).
4. **Humano no controle, sem burocracia.** Ações que executam comandos mostram uma confirmação simples (comando exato e diretório) antes de rodar. Integrações MCP/Skill só alteram arquivos após confirmação explícita e com merge seguro que nunca apaga configurações existentes.
5. **Rápido e resiliente.** A janela abre sem esperar varredura; erros de uma ferramenta ou pastas movidas nunca derrubam o app; execuções longas não bloqueiam a UI.

## 2. Visão de componentes

```text
┌──────────────────────────── app/ (Svelte 5 + TS) ────────────────────────────┐
│ shell/sidebar · catálogo · busca Ctrl+K · detalhes & ações · organização ·  │
│ adicionar ferramenta · integração MCP/Skill · logs ao vivo                  │
│                        app/src/lib/api.ts (único ponto de invoke/listen)    │
└───────────────────────────────────┬──────────────────────────────────────────┘
                                    │ comandos Tauri + eventos
┌──────────────────────────── src-tauri/ (fina) ──────────────────────────────┐
│ estado gerenciado (Core), comandos async, tradução de eventos,              │
│ diálogo nativo de pasta (tauri-plugin-dialog), opener, paths do sistema     │
└───────────────────────────────────┬──────────────────────────────────────────┘
                                    │ chamadas Rust
┌──────────────────────────── crates/core/ ───────────────────────────────────┐
│ model · manifest (ficha v2) · catalog (registro & fichas externas) ·        │
│ discovery · watcher · execution · state (SQLite) ·                          │
│ integrations (MCP/Skill) · organization (curadoria & busca) · paths         │
│ Sem Tauri, sem HTTP, sem UI. Recebe paths e devolve tipos/eventos.          │
└───────────────────────────────────┬──────────────────────────────────────────┘
                                    │
      pastas em qualquer lugar do computador + tools/ (opcional)
      data_dir/catalog.json · data_dir/jysnexus.db
      workspace/.jysnexus/organization.json · .opencode/ · .mcp.json · .github/skills/
```

### 2.1 `crates/core` — `jysnexus-core`

| Módulo | Responsabilidade |
| --- | --- |
| `model` | Tipos do domínio: `ToolCard`, `ToolType`, `ToolActions`, `Tool`, `ToolSource`, `ToolIssue`, `FolderInspection`, `RunRecord`, `RunStatus`, `ActivationStatus`, `CoreEvent`. |
| `manifest` | Parse + validação leve da ficha `jys.json` v2 (só `id`, `name`, `type` obrigatórios; campos desconhecidos permitidos; leitura tolerante de v1 legado). |
| `catalog` | Registro persistente de ferramentas em `<data_dir>/catalog.json` (caminhos absolutos em qualquer lugar do computador + fichas externas para pastas sem `jys.json`), escrita atômica, CRUD de entradas. |
| `discovery` | Combina ferramentas de `tools/` (quando houver) com `<data_dir>/catalog.json`, lê documentação (`README.md`/`SKILL.md`), inspeciona novas pastas (`inspect_folder`), sinaliza `missing_path` ou ficha inválida sem derrubar o app. |
| `watcher` | Observa `tools/` (se existir), `.jysnexus/organization.json` e `jys.json` das pastas externas (com limite seguro e fallback para "Reescanear"), com debounce de 250 ms. |
| `state` | SQLite (`preferences`, `runs`, `run_logs`, `integrations`, `recent_tools`; migração v3 remove `tool_approvals`). |
| `execution` | Execução assíncrona de comandos (`actions.run`, `actions.install.command`, `actions.open.command`) sem shell implícito, captura de stdout/stderr, ring buffer, persistência em lote e parada de árvore de processos. |
| `integrations` | Auxílio para MCP (gerar/copiar trecho de config e aplicar com merge seguro em JSON/JSONC para OpenCode e Copilot) e Skill (instalar via link/junction ou copiar para pasta do agente/escolhida). |
| `organization` | Curadoria versionável em `.jysnexus/organization.json` (status, coleções, tags, favoritos, página estendida, pendências, relações `uses`/`usedBy`, órfãos) e busca ampliada (`Ctrl+K`). |
| `paths` | Resolução segura de caminhos, normalização e resolução de `argv[0]`. |

O core expõe a fachada `Core` configurada com:

```rust
pub struct CoreConfig {
    pub workspace_dir: PathBuf, // contém .jysnexus/ e recebe integrações de projeto
    pub tools_dir: PathBuf,     // workspace_dir/tools (auto-descoberta opcional)
    pub data_dir: PathBuf,      // jysnexus.db e catalog.json
}
```

### 2.2 `src-tauri` — casca desktop

- Cria `AppState` com `Core` inicializado a partir dos paths resolvidos.
- Expõe comandos Tauri finos e assíncronos espelhando `app/src/lib/api.ts`:
  - Catálogo: `list_tools`, `rescan_tools`, `read_tool_doc`, `pick_folder`, `inspect_folder`, `add_tool`, `update_tool_card`, `remove_tool`.
  - Ações e execução: `open_tool_action`, `run_tool_action`, `stop_run`, `get_run_logs`, `get_latest_run`.
  - Integrações: `list_activations`, `apply_mcp_config`, `remove_mcp_config`, `install_skill`, `copy_skill`, `remove_skill`.
  - Organização e busca: `get_organization`, `update_tool_meta`, `update_tool_page`, `set_tool_relations`, `create_collection`, `update_collection`, `delete_collection`, `relink_orphan`, `delete_orphan`, `get_recent_tools`, `mark_tool_opened`, `search_catalog`.
  - Atalhos e preferências: `open_tool_folder`, `open_tool_editor`, `open_tool_terminal`, `get_preferences`, `set_preference`.
- Traduz eventos do core para eventos Tauri: `workspace://changed`, `organization://changed`, `run://log`, `run://status`.
- Usa `tauri-plugin-dialog` para o seletor nativo de pasta (Windows e Linux) e `tauri-plugin-opener` para abrir arquivos, pastas e links externos.
- Não possui protocolo `jys-app://` nem regra de negócio. No fechamento da janela, encerra execuções ativas.

### 2.3 `app` — interface

Svelte 5 + TypeScript + Vite, sem framework de UI pesado.

- `app/src/lib/api.ts` é o único ponto de `invoke`/`listen`, permitindo mocks em testes (`app/src/lib/mock.ts`).
- `app/src/styles/tokens.css` preserva integralmente o tema escuro, cores e tipografia Inter.
- Logs ao vivo com buffer limitado (5.000 linhas na UI) e append em lote.
- Navegação completa por teclado (`Ctrl+K`, `Esc`, `?`, `g h`, setas e foco visível).

## 3. Resolução de caminhos e armazenamento

`data_dir` é o diretório de dados do app (`%APPDATA%/com.jysnexus.app` no Windows; `~/.local/share/com.jysnexus.app` no Linux).

```text
<data_dir>/jysnexus.db                    SQLite (preferências, histórico, logs, ledger, recentes)
<data_dir>/catalog.json                   Registro de ferramentas cadastradas (caminhos absolutos + fichas externas)
<workspace>/.jysnexus/organization.json   Organização versionável (coleções, favoritos, página, relações, overrides)
<workspace>/tools/                        Opcional: pastas locais auto-descobertas quando contêm jys.json
```

Por que separar `catalog.json` de `organization.json`:
- `catalog.json` contém caminhos absolutos da máquina (ex.: `C:\Users\...\meu-script` ou `/home/.../mcp`), que são locais e **não** devem ir para o git.
- `.jysnexus/organization.json` contém curadoria portátil por `tool_id` e pode ser versionada no git.

## 4. Descoberta, catálogo e "Adicionar ferramenta"

### 4.1 Fontes de ferramentas

`discovery::scan` monta o snapshot combinando duas fontes:

1. **Registro do catálogo (`<data_dir>/catalog.json`):** todas as ferramentas adicionadas pelo usuário (em qualquer pasta do computador, com ou sem `jys.json`).
   - Se `source == "internal"`, lê `<path>/jys.json`. Se a pasta não existir mais → aviso `missing_path` (a ferramenta não é apagada nem derruba o app). Se o `jys.json` sumiu → aviso `missing_manifest` com opção de converter para ficha externa.
   - Se `source == "external"`, usa a ficha salva em `catalog.json`. Se a pasta não existir mais → aviso `missing_path`, mantendo a ficha acessível para consulta, relocalização ou remoção.
2. **Auto-descoberta em `<workspace>/tools/` (compatibilidade):** subpastas diretas de `tools/` que contenham `jys.json` e ainda não estejam em `catalog.json` são incluídas automaticamente. Subpastas em `tools/` sem `jys.json` não geram erro obrigatório.

Em caso de `id` duplicado entre entradas diferentes, o conflito é reportado como `duplicate_id` em "Problemas" sem derrubar o app.

### 4.2 Fluxo "Adicionar ferramenta"

1. O usuário clica em **"Adicionar ferramenta"** e seleciona uma pasta existente (via `pick_folder` nativo ou digitando/colando o caminho).
2. O frontend chama `inspect_folder(path)`. O core lê a pasta **em modo somente leitura**:
   - se houver `jys.json`, faz o parse (incluindo conversão em memória de v1 legado) e retorna os campos já preenchidos;
   - se houver `README.md` ou `SKILL.md`, extrai sugestão de `name` (primeiro título `#`) e `description` (primeiro parágrafo);
   - sugere `id` em kebab-case a partir do nome da pasta e `type` (`skill` se existir `SKILL.md`, senão sem imposição).
3. A UI exibe os dados encontrados e pergunta o restante (obrigatórios: `id`, `name`, `type`; opcionais: descrição, versão, status, categoria, tags, usuários, link, notas e ações).
4. Ao confirmar, chama `add_tool(input)`:
   - se a pasta já tiver `jys.json` válido e o usuário mantiver como interna, registra apenas o caminho em `catalog.json` (`source: "internal"`);
   - se a pasta não tiver `jys.json`, salva a ficha em `catalog.json` (`source: "external"`) **sem criar nem modificar nenhum arquivo dentro da pasta da ferramenta**.
5. O usuário pode editar uma ficha externa a qualquer momento (`update_tool_card`) ou remover uma ferramenta do catálogo (`remove_tool`, que apaga apenas o registro em `catalog.json`, nunca a pasta no disco).

### 4.3 Watcher

- Observa `<workspace>/tools/` (se existir) e `.jysnexus/organization.json` com debounce de 250 ms.
- Para pastas externas com `source == "internal"`, observa de forma leve (até o teto de 64 pastas) para refletir edições no `jys.json` ou `README.md`.
- Falha no watcher nunca derruba o app: "Reescanear" continua sempre disponível.

## 5. Ações e execução de comandos

### 5.1 Ações opcionais na ficha

Cada ferramenta só exibe os botões correspondentes às ações declaradas em `actions`:

- **Abrir (`actions.open`):**
  - Se declarar `path` (arquivo, pasta relativa à ferramenta ou URL `http`/`https`): abre pelo aplicativo padrão do sistema via `tauri-plugin-opener`, sem confirmação de comando.
  - Se declarar `command` (`argv`): pede confirmação simples mostrando comando e diretório, e inicia o processo.
- **Rodar (`actions.run`):**
  - Exibe botão **Rodar**. Antes de executar, abre diálogo de **confirmação simples** mostrando o comando exato (`argv`) e o diretório de trabalho (`cwd`). Ao confirmar, executa assincronamente com logs ao vivo (stdout/stderr) e botão **Parar**.
- **Instalar (`actions.install`):**
  - Exibe instruções (`instructions`, Markdown sanitizado). Se também declarar `command`, exibe botão **Instalar** com a mesma confirmação simples e console de logs ao vivo.
- **MCP (`actions.mcp`):** ver §6.
- **Skill (`actions.skill` ou `type == "skill"`):** ver §6.

### 5.2 Execução segura sem shell implícito

- Todo comando é `argv` (`Vec<String>`) executado diretamente, nunca por `cmd`, `powershell` ou `sh -c`.
- Resolução de `argv[0]`:
  1. Nome simples (`python`, `node`, `git`): buscado no `PATH` herdado (Windows aceita `.exe`/`.com`; Linux exige arquivo regular com bit `x`).
  2. Caminho relativo (`./app`, `bin/tool`): resolvido a partir do `cwd` (padrão: pasta da ferramenta). No Windows tenta `.exe`/`.com`; no Linux exige bit `x`.
  3. Caminho absoluto: usado como está, verificando executabilidade.
- Gerenciamento de processos: `RunManager` (tokio), árvore isolada (Job Object no Windows / grupo de processos no Unix), limite de 8 execuções simultâneas (1 ativa por ferramenta), ring buffer de 10.000 linhas no core (5.000 na UI), persistência em lote no SQLite (até 20.000 linhas/execução; retenção de 200 execuções ou 30 dias).
- Não existe aprovação por hash SHA-256 (`tool_approvals` removida na migração v3 do SQLite).

## 6. Auxílio para MCP e Skill

### 6.1 MCP (`actions.mcp`)

- A ficha pode informar `serverName`, `instructions` e `config` (objeto JSON com o trecho de configuração do servidor MCP).
- Na aba/seção MCP do detalhe:
  - Exibe `instructions` (Markdown sanitizado) e o trecho JSON formatado com botão **Copiar configuração**.
  - Oferece **Aplicar em agente** (`opencode` ou `copilot`, escopo do projeto):
    - **OpenCode:** `.opencode/opencode.jsonc` / `.opencode/opencode.json` / `opencode.jsonc` / `opencode.json` → `mcp.servers["<serverName>"]`.
    - **GitHub Copilot:** `.mcp.json` → `mcpServers["<serverName>"]`.
  - Antes de escrever, mostra confirmação explícita com o caminho do arquivo alvo, a chave e o conteúdo que será inserido.
  - **Merge seguro:** usa `jsonc-parser` preservando comentários e chaves existentes, escrita atômica e ledger na tabela `integrations` do SQLite. Se a chave já existir e não pertencer ao JysNexus (ou tiver sido editada pelo usuário), retorna `IntegrationConflict` e **não escreve nada**. Remover só apaga o que o ledger comprova ser nosso.

### 6.2 Skill (`actions.skill` ou `type == "skill"`)

- Exibe `instructions` (se houver) e `SKILL.md` na aba Documentação.
- Oferece duas formas de levar a skill ao agente, sempre com confirmação explícita e sem sobrescrever nada existente:
  1. **Instalar (link/junction):** cria link de diretório em `.opencode/skills/<id>` (OpenCode) ou `.github/skills/<id>` (Copilot) apontando para a pasta da ferramenta, registrado no ledger.
  2. **Copiar para pasta:** copia os arquivos da pasta da skill para `.opencode/skills/<id>`, `.github/skills/<id>` ou uma pasta escolhida pelo usuário (`pick_folder`). Se o destino já existir, retorna conflito e não sobrescreve.

## 7. Organização do catálogo, busca e atalhos

A fase de organização já implementada é **preservada integralmente**:

- **Armazenamento:** `<workspace>/.jysnexus/organization.json` (versionável, escrita atômica, saída estável) + `recent_tools` no SQLite (últimas 12 abertas).
- **Conciliação ficha × organização:** se a ficha definir `status`, `tags` ou `notes`, esses valores atuam como padrão da ferramenta; edições feitas na aba Organização são salvas em `.jysnexus/organization.json` sem alterar nenhum arquivo na pasta da ferramenta.
- **Status:** `idea`, `development`, `ready`, `archived`. Arquivadas ficam ocultas por padrão do catálogo, favoritos, recentes e Ctrl+K, com opção "Mostrar arquivadas".
- **Coleções:** CRUD completo (nome, descrição, cor `#rrggbb`).
- **Tags:** lista livre normalizada por ferramenta, com filtro e sugestões.
- **Favoritos e Recentes:** exibidos no topo da tela inicial quando houver itens.
- **Página da ferramenta (aba Organização):** Para que serve, Como usar, Exemplos, Anotações (Markdown sanitizado) e Pendências (checklist).
- **Relações:** "Usa" (editável) e "Usada por" (calculada pelo core); sem autorelação/duplicatas, ciclos permitidos.
- **Órfãos:** entradas de `organization.json` sem ferramenta correspondente no catálogo aparecem na visão **Órfãos**, com ações **Religar a…** e **Excluir dados do órfão**.
- **Busca (`Ctrl+K`):** executada no core (`search_catalog`), case-insensitive e sem acentos, cobrindo `id`, `name`, `type`, `description`, `category`, `link`, `notes`, `tags`, página de organização e documentação (`README.md`/`SKILL.md`), com ranqueamento, origem e snippet.
- **Atalhos rápidos no detalhe:** **Abrir pasta** (via opener), **Abrir no editor** e **Abrir terminal** (comandos configurados em Preferências, sem shell implícito).

## 8. Interface, tema e teclado

- **Tema preservado:** `app/src/styles/tokens.css` intacto (`#0f1117`, `#171a22`, `#1e2230`, `#2a2f3d`, `#8b5cf6`, `#e8e9f0`, fonte Inter via `@fontsource/inter`).
- **Sidebar recolhível:** "Catálogo", "Problemas" (com contador), "Órfãos" (quando houver), "Coleções", "Preferências" e botão **"Adicionar ferramenta"**.
- **Filtros do catálogo:** Tipo (`Todos`, `App`, `CLI`, `MCP`, `Skill`, `Outro`), Usuário (`Todos`, `Humano`, `Agente`), Status, Coleção, Tag, Categoria e toggle "Mostrar arquivadas".
- **Detalhe da ferramenta:** cabeçalho com nome, tipo, versão, status, favorito, link externo, caminho da pasta, atalhos (Abrir pasta / Editor / Terminal), botões de edição de ficha (quando externa) e remover do catálogo. Abas exibidas somente quando aplicáveis: **Visão geral / Ações**, **Documentação** (`README.md`/`SKILL.md`), **Organização** e **Logs** (quando houver ação executável ou histórico).
- **Teclado:** `Ctrl+K` busca, `Esc` fecha modais, `?` ajuda de atalhos, `g` + `h` volta ao catálogo, foco visível em todos os controles.

## 9. Estado local (SQLite)

`rusqlite` (`bundled`), WAL, `foreign_keys=ON`, `busy_timeout=5000`, `PRAGMA user_version = 3`:

- `preferences(key, value, updated_at)`
- `runs(id, tool_id, tool_version, argv_json, cwd, status, exit_code, started_at, ended_at)`
- `run_logs(id, run_id, seq, stream, text, ts)`
- `integrations(agent, kind, tool_id, target_path, entry_key, installed_fingerprint, created_at)`
- `recent_tools(tool_id, opened_at)`
- Migração v2 → v3: `DROP TABLE IF EXISTS tool_approvals;`.

## 10. Estratégia de testes

- **Core (Rust):** `cargo test -p jysnexus-core` cobrindo ficha v2 (mínima, completa, campos desconhecidos, v1 legado), `catalog.json` (fichas externas sem alterar pasta, pastas em qualquer lugar, pasta ausente), `inspect_folder`, execução sem shell e sem hash de aprovação, migração SQLite v3, merge JSONC MCP e link/cópia de skill, organização e busca `Ctrl+K`.
- **Frontend:** `npm run check`, `npm run test` (Vitest + Testing Library com `api.ts` mockado), `npm run build`.
- **Integração:** `cargo check --workspace`, `cargo test --workspace`, `npm run tauri build`. Validação nativa Linux documentada como pendente em host Windows.
