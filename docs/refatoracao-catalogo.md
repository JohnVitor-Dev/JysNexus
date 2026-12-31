# Plano de Refatoração — JysNexus como Catálogo (v2)

Data: 2026-12-31  
Status: **Aguardando aprovação humana (Fase 1)**

---

## 1. Nova Visão

O JysNexus deixa de ser um gerenciador prescritivo de estrutura de ferramentas e passa a ser **exclusivamente um catálogo local**:

- **Lê, organiza, mostra e ajuda a abrir, rodar ou instalar** ferramentas, skills e MCPs do usuário e de seus agentes de IA.
- **Nunca dita** como uma ferramenta é criada, estruturada, empacotada ou executada.
- Cada ferramenta é independente e continua funcionando sem o Nexus, em qualquer linguagem e em qualquer pasta do computador.
- **O que é preservado:** core puro em Rust (`crates/core`) sem dependência de Tauri, interface Svelte 5 + TypeScript que nunca trava, erros de uma ferramenta sem derrubar o app, segredos fora do git, navegação por teclado, tema escuro com tokens intactos (`app/src/styles/tokens.css`, fundo `#0f1117`, superfícies `#171a22` / `#1e2230`, bordas `#2a2f3d`, roxo `#8b5cf6`, texto `#e8e9f0`, fonte Inter), textos de UI em pt-BR, testes no core/UI e build verificado.

---

## 2. O que será removido

| Camada | Item removido | Motivo |
| --- | --- | --- |
| **Contrato (`jys.json`)** | Obrigatoriedade de `schemaVersion`, `description`, `version`, `category`, `users`, `requirements`, `commands`, `permissions`, `interfaces` | Só `id`, `name` e `type` são obrigatórios; tudo o mais é opcional. |
| **Contrato (`jys.json`)** | Mapa obrigatório `commands.windows` / `commands.linux` | O Nexus não exige comandos separados por sistema operacional. |
| **Contrato (`jys.json`)** | Campo `permissions` e enum de permissões | Removido do contrato prescritivo. |
| **Contrato (`jys.json`)** | Campo `requirements` obrigatório | Substituível por `notes` ou `actions.install.instructions`. |
| **Contrato (`jys.json`)** | Objeto rígido `interfaces` (`app`, `cli`, `mcp`, `skill`) e `interfaces.cli.args` (argumentos estruturados e formulário dinâmico de flags) | Substituído por `type` + `actions` opcionais e livres. |
| **Contrato (`jys.json`)** | Rejeição de campos desconhecidos (`deny_unknown_fields` / `additionalProperties: false`) | A ficha é informativa; campos extras não podem invalidar uma ferramenta. |
| **Contrato (`jys.json`)** | Validações prescritivas (`id_mismatch` com nome da pasta, `missing_manifest` obrigatório em pastas, `missing_app_entry`, `missing_skill_entry`, `missing_command`, `invalid_cli_arg`, `unsupported_os`) | Pastas sem `jys.json` são catalogáveis; a ficha não dita estrutura interna. |
| **Core (`crates/core`)** | `crates/core/src/scaffold.rs` e `crates/core/src/templates/**` | Removida a criação de ferramentas a partir de modelos. |
| **Core (`crates/core`)** | Aprovação por hash SHA-256 do manifesto (`fingerprint` de aprovação, tabela `tool_approvals` no SQLite, `ApprovalRequired` / `confirm_and_start_run`) | Substituído por confirmação simples na UI/execução mostrando comando e diretório. |
| **Casca Tauri (`src-tauri`)** | `src-tauri/src/protocol.rs` (protocolo `jys-app://`), comando `get_app_url`, cache de permissões no `AppState` | Ferramentas `app` são abertas pela ação `open` (programa, arquivo ou URL), sem exigir iframe sandbox nem `interfaces.app.entry`. |
| **Casca Tauri (`src-tauri`)** | Comandos `scaffold_tool` e `confirm_and_start_run` | Substituídos por `inspect_folder`, `add_tool`, `update_tool_card`, `remove_tool` e execução direta após confirmação simples. |
| **Frontend (`app`)** | Botão "Nova ferramenta" e `ScaffoldDialog.svelte` | Substituído por "Adicionar ferramenta" (`AddToolDialog.svelte`). |
| **Frontend (`app`)** | Aba **Tela** (iframe `jys-app://`), formulário dinâmico de argumentos CLI, exibição de permissões/requisitos obrigatórios, diálogo de aprovação por hash | Substituídos por painel de **Ações** (só aparece o que a ficha declarar) e diálogo de confirmação simples antes de executar. |

---

## 3. O que será simplificado

1. **Validação da ficha (`crates/core/src/manifest.rs`):**
   - Valida apenas o essencial: JSON bem-formado (limite 256 KiB), `id` (kebab-case válido, único no catálogo), `name` (não vazio), `type` (`app | cli | mcp | skill | other`), e tipos básicos dos campos opcionais presentes (`status`, `users`, `tags`, `actions`).
   - Campos desconhecidos são aceitos sem erro.
   - `version` vira string livre opcional (sem exigir SemVer estrito).
   - `category` vira string livre opcional curta (sem exigir kebab-case estrito).
2. **Execução (`crates/core/src/execution.rs`):**
   - Continua assíncrona, sem shell implícito (`argv` direto), com logs ao vivo (stdout/stderr, ANSI removido, ring buffer, persistência em lote no SQLite) e encerramento limpo da árvore de processos (Job Object no Windows / grupo de processos no Unix).
   - Executa qualquer ação com comando (`actions.run`, `actions.install.command`, `actions.open.command`).
   - Não calcula nem verifica hash de aprovação; a UI exibe uma confirmação simples com o comando exato e o `cwd` antes de chamar `run_tool_action`.
   - `argv[0]` continua resolvido de forma segura (nome simples via `PATH`, relativo a partir do `cwd`, absoluto como está), sem confinamento rígido que impeça apontar para um binário válido no computador.
3. **Integrações MCP e Skill (`crates/core/src/integrations.rs`):**
   - Mantém o motor de merge seguro em JSON/JSONC (preservando comentários e chaves existentes, escrita atômica, ledger de propriedade e detecção de conflitos) para aplicar configurações MCP em OpenCode e Copilot.
   - Para **MCP**: lê o trecho de configuração diretamente de `actions.mcp.config` (com `serverName` opcional, padrão `id`) e oferece tanto **copiar** o trecho quanto **aplicar** no agente escolhido, sempre com confirmação explícita.
   - Para **Skill**: oferece **instalar** (link/junction para `.opencode/skills/<id>` ou `.github/skills/<id>`) ou **copiar** para a pasta do agente (ou diretório escolhido), sempre com confirmação e sem sobrescrever entradas alheias.
4. **Estado SQLite (`crates/core/src/state.rs`):**
   - Migração `user_version` 2 → 3: remove a tabela `tool_approvals` (`DROP TABLE IF EXISTS tool_approvals`).
   - Mantém `preferences`, `runs`, `run_logs`, `integrations` e `recent_tools`.
5. **Organização (`.jysnexus/organization.json`):**
   - Mantida integralmente (coleções, favoritos, página estendida `purpose`/`howTo`/`examples`/`notes`/`pending`, relações `uses`/`usedBy`, órfãos, status e tags).
   - Valores de `status`, `tags` e `notes` definidos na ficha servem como base quando não sobrescritos na organização, evitando duplicação obrigatória.

---

## 4. O que será adicionado

1. **Registro do Catálogo para pastas em qualquer lugar + fichas externas (`crates/core/src/catalog.rs`):**
   - Arquivo `<data_dir>/catalog.json` (fora do git, pois armazena caminhos absolutos da máquina), com escrita atômica e esquema versionado (`schemaVersion: 1`).
   - Cada entrada registrada guarda:
     - `id`: identificador único no catálogo;
     - `path`: caminho absoluto da pasta da ferramenta (em qualquer lugar do computador);
     - `source`: `"internal"` (lê `jys.json` dentro da pasta) ou `"external"` (ficha guardada fora da pasta, dentro do próprio `catalog.json`, sem nunca exigir ou criar arquivos na pasta da ferramenta);
     - `card`: ficha completa (obrigatória quando `source == "external"`, opcional como fallback quando `internal`).
   - Descoberta unificada (`discovery.rs`):
     - Combina automaticamente subpastas válidas em `<workspace>/tools/` (compatibilidade com o workspace atual) com todas as entradas de `<data_dir>/catalog.json`.
     - Se uma pasta cadastrada não existir mais no disco, a ferramenta não derruba o app: aparece com aviso `missing_path` e ações para relocalizar ou remover do catálogo.
     - Se uma pasta em `tools/` não tiver `jys.json`, ela **não** gera erro obrigatório — pode ser adicionada normalmente como ficha externa se o usuário desejar.
2. **Fluxo "Adicionar ferramenta" (`inspect_folder` + `add_tool` + `AddToolDialog.svelte`):**
   - Substitui "Nova ferramenta" na sidebar e topbar.
   - Permite escolher uma pasta existente via seletor nativo (`tauri-plugin-dialog`) ou digitar/colar o caminho.
   - `inspect_folder(path)` lê sem modificar nada na pasta:
     - se houver `jys.json`, carrega os campos encontrados (inclusive migrando em memória se for v1);
     - se houver `README.md` ou `SKILL.md`, lê título e primeiro parágrafo para sugerir `name` e `description`;
     - sugere `id` (kebab-case a partir do nome da pasta) e `type` (ex.: `skill` se houver `SKILL.md`, caso contrário deixa o usuário escolher).
   - O formulário pré-preenche o que encontrou e pergunta o restante (obrigatórios: `id`, `name`, `type`; opcionais expansíveis: descrição, versão, status, categoria, tags, usuários, link, notas e ações).
   - Ao salvar: registra o caminho no catálogo; se a pasta não tiver `jys.json`, guarda a ficha externamente sem tocar na pasta da ferramenta.
3. **Edição da ficha externa e remoção do catálogo:**
   - Para ferramentas sem `jys.json` interno, o usuário pode editar a ficha diretamente na UI (`update_tool_card`), salvando em `<data_dir>/catalog.json`.
   - Qualquer ferramenta adicionada externamente pode ser **removida do catálogo** (`remove_tool`) com confirmação — remove apenas o registro no Nexus, **nunca** apaga arquivos da pasta da ferramenta.
4. **Ações opcionais na ficha e na tela de detalhe:**
   - **Abrir** (`actions.open`): abre arquivo, pasta, URL ou programa (via opener do sistema se for `path`, ou executa `command` após confirmação simples).
   - **Rodar** (`actions.run`): botão **Rodar** → confirmação simples mostrando comando e diretório → execução assíncrona com console de logs ao vivo e botão **Parar**.
   - **Instalar** (`actions.install`): mostra instruções em Markdown e, se houver `command`, botão **Instalar** com confirmação simples e console de logs.
   - **MCP** (`actions.mcp`): mostra trecho JSON de configuração e instruções; botões **Copiar configuração** e **Aplicar em agente** (OpenCode / Copilot) com diálogo de confirmação mostrando o arquivo alvo e a chave, usando merge seguro.
   - **Skill** (`actions.skill` ou ferramenta `type: "skill"`): mostra instruções; botões **Instalar (link)** e **Copiar para pasta do agente** (OpenCode / Copilot / pasta escolhida), com confirmação e sem sobrescrever nada existente.
   - **Regra de ouro:** se a ficha não declara uma ação, o botão correspondente não aparece.
5. **Busca ampliada (`Ctrl+K`):**
   - Mantém a busca no core (metadados, tags, página de organização, README/SKILL) e inclui os novos campos da ficha (`type`, `link`, `notes`).

---

## 5. Novo Esquema da Ficha (`jys.json` v2)

O contrato completo estará em `docs/jys-json.md` e `docs/jys.schema.json`. Resumo:

### Campos obrigatórios (apenas 3)

| Campo | Tipo | Regras |
| --- | --- | --- |
| `id` | `string` | kebab-case (`^[a-z0-9]+(?:-[a-z0-9]+)*$`), 2–64 caracteres, único no catálogo. |
| `name` | `string` | Nome de exibição, 1–100 caracteres. |
| `type` | `string` | `"app" \| "cli" \| "mcp" \| "skill" \| "other"`. |

### Campos opcionais

| Campo | Tipo | Descrição |
| --- | --- | --- |
| `schemaVersion` | `integer` | Opcional; padrão `2` quando omitido. |
| `description` | `string` | Descrição curta para card e busca. |
| `version` | `string` | Versão livre (ex.: `"0.1.0"`, `"2026.1"`, `"beta"`). |
| `status` | `string` | `"idea" \| "development" \| "ready" \| "archived"`. |
| `category` | `string` | Categoria livre curta (ex.: `"produtividade"`, `"exemplos"`). |
| `tags` | `string[]` | Lista livre de tags. |
| `users` | `string[]` | Subconjunto de `["human", "agent"]`. |
| `link` | `string` | URL de documentação, site ou repositório Git. |
| `notes` | `string` | Notas livres em Markdown. |
| `actions` | `object` | Ações opcionais: `open`, `run`, `install`, `mcp`, `skill`. |

### Estrutura de `actions` (todas as chaves opcionais)

```json
{
  "open": {
    "label": "Abrir aplicativo",
    "path": "ui/index.html",
    "command": ["meu-app"],
    "cwd": "."
  },
  "run": {
    "label": "Executar",
    "command": ["python", "main.py"],
    "cwd": "."
  },
  "install": {
    "label": "Instalar dependências",
    "instructions": "Requer Python 3.11+.\n\n```bash\npip install -r requirements.txt\n```",
    "command": ["pip", "install", "-r", "requirements.txt"],
    "cwd": "."
  },
  "mcp": {
    "serverName": "exemplo-mcp",
    "instructions": "Adicione ao arquivo de configuração MCP do seu agente.",
    "config": {
      "type": "local",
      "command": "python",
      "args": ["server.py"]
    }
  },
  "skill": {
    "entry": "SKILL.md",
    "instructions": "Instale como link ou copie a pasta para o diretório de skills do agente."
  }
}
```

### Exemplo mínimo válido

```json
{
  "id": "minha-ideia",
  "name": "Minha Ideia",
  "type": "other"
}
```

---

## 6. Migração das Fichas Atuais e Dados Existentes

### 6.1 As 4 fichas em `tools/`

Todas serão migradas para o esquema v2 na tarefa R1:

1. **`tools/exemplo-app/jys.json`**
   - `type: "app"`, `users: ["human"]`, `status: "ready"`, `category: "exemplos"`, `tags: ["html", "checklist"]`.
   - `actions.open`: `{ "label": "Abrir checklist", "path": "ui/index.html" }` (abre o HTML no navegador do sistema, sem exigir protocolo `jys-app://`).
   - Removidos: `interfaces`, `permissions`, `commands`, `requirements`.
2. **`tools/exemplo-cli/jys.json`**
   - `type: "cli"`, `users: ["human", "agent"]`, `status: "ready"`, `category: "exemplos"`, `tags: ["python", "cli"]`.
   - `actions.run`: `{ "label": "Rodar saudação", "command": ["python", "main.py", "--nome", "mundo"] }`.
   - `notes`: explica os flags disponíveis (`--nome`, `--maiusculas`, `--vezes`) e requisito informativo (`Python 3.11+`).
   - Removidos: `interfaces.cli.args`, `commands.windows/linux`, `permissions`, `requirements`.
3. **`tools/exemplo-mcp/jys.json`**
   - `type: "mcp"`, `users: ["agent"]`, `status: "ready"`, `category: "exemplos"`, `tags: ["python", "mcp"]`.
   - `actions.mcp`: `{ "serverName": "exemplo-mcp", "instructions": "Servidor MCP stdio em Python padrão (eco e soma).", "config": { "command": "python", "args": ["server.py"] } }`.
   - Removidos: `interfaces.mcp`, `commands.windows/linux`, `permissions`, `requirements`.
4. **`tools/exemplo-skill/jys.json`**
   - `type: "skill"`, `users: ["agent"]`, `status: "ready"`, `category: "exemplos"`, `tags: ["skill", "documentacao"]`.
   - `actions.skill`: `{ "entry": "SKILL.md", "instructions": "Instale ou copie para a pasta de skills do OpenCode ou Copilot." }`.
   - Removidos: `interfaces.skill`, `commands`, `permissions`, `requirements`.

### 6.2 Leitura tolerante de fichas v1 legadas

Se o usuário apontar uma pasta que ainda contenha um `jys.json` com `schemaVersion: 1`:
- O parser do core reconhece `schemaVersion: 1` e converte em memória para a ficha v2 (inferindo `type` a partir da primeira interface presente em `interfaces`, `actions.run` / `actions.mcp` / `actions.open` / `actions.skill` quando existirem), emitindo um `warning` leve (`legacy_schema_v1`) informando que a ficha usa o formato antigo — sem nunca quebrar nem modificar o arquivo da pasta automaticamente.

### 6.3 `.jysnexus/organization.json` e SQLite

- `.jysnexus/organization.json`: **100% compatível**, nenhuma mudança destrutiva no formato (`schemaVersion: 1`). As entradas atuais (`exemplo-app`, `exemplo-cli`, `exemplo-mcp`, `exemplo-skill`) continuam funcionando.
- `jysnexus.db`: migração automática `user_version` 2 → 3 remove `tool_approvals` e preserva `preferences`, `runs`, `run_logs`, `integrations` e `recent_tools`.

---

## 7. Tarefas e Dependências (Fase 2)

### Modelos permitidos na orquestração (Fase 2)

Somente estes quatro modelos, priorizando resultado com o mínimo de gasto possível:
- `gemini neon medio` (tarefas complexas de arquitetura/UI/revisão)
- `gemini helium medio` (tarefas médias de core Rust e lógica de domínio)
- `gemini hydrogen medio` (tarefas leves/médias, ponte fina e QA)
- `deepseek-v4.1-flash` (tarefas bem especificadas e enxutas com menor custo)

### Etapa 0 — Limpeza pré-Fase 2 (Coordenador)

Antes de criar qualquer worker da Fase 2:
1. Inspecionar agentes/runs anteriores do projeto no Orca e as 5 worktrees/branches existentes (`design-fase4`, `t1-core-catalog`, `t2-core-exec`, `t3-integrations`, `t4-frontend`).
2. Verificar `git status` e commits não presentes em `master` em cada worktree.
3. Se houver alterações não commitadas ou não integradas relevantes, salvar em branch/commit seguro e reportar; encerrar agentes antigos e remover worktrees/branches obsoletas com segurança.

### DAG de tarefas

```text
Etapa 0 (Coordenador: limpeza segura dos agentes/worktrees antigos)
 │
 ├──► R1 (Core: modelo v2, ficha, catálogo externo, descoberta, watcher, migração das 4 fichas)
 │     │
 │     └──► R2 (Core: execução simples, SQLite v3, integrações MCP/Skill, organização/busca, fachada)
 │           │
 └──► R3 (Frontend: novo api.ts + mock, AddToolDialog, cards/filtros por tipo, ações, confirmação simples)
             │
             ▼
            R4 (Casca Tauri: novos comandos, tauri-plugin-dialog, remoção de jys-app:// e scaffold)
             │
             ▼
            R5 (QA final, testes workspace + UI, build desktop tauri build, docs/verificacao.md)
```

### Ondas de execução

| Onda | Tarefas | Paralelo? | Depende de | Modelo sugerido | Caminhos permitidos |
| --- | --- | --- | --- | --- | --- |
| **0** | Limpeza | Não | Aprovação Fase 1 | Coordenador | Worktrees/agentes antigos |
| **1** | **R1** + **R3** | **Sim** (caminhos 100% disjuntos) | Onda 0 | R1: `gemini helium medio` · R3: `gemini neon medio` | R1: `crates/core/src/{model,manifest,catalog,discovery,watcher,paths,error}.rs`, remoção de `scaffold.rs` e `templates/`, `tools/*/jys.json` · R3: `app/**` |
| **2** | **R2** | Não | R1 | `gemini helium medio` | `crates/core/src/{execution,state,integrations,organization,lib}.rs`, `crates/core/Cargo.toml` (se necessário) |
| **3** | **R4** | Não | R2, R3 | `deepseek-v4.1-flash` (ou `gemini hydrogen medio`) | `src-tauri/**` (remoção de `protocol.rs`, adição de `tauri-plugin-dialog`, capabilities, `commands.rs`, `lib.rs`, `state.rs`) |
| **4** | **R5** | Não | R4 | `gemini hydrogen medio` (ou coordenador) | Testes de integração, `docs/verificacao.md`, ajustes finais de integração |

### Critérios de aceite por tarefa

- **R1:**
  - Novo `ToolCard` / `Tool` / `ToolType` / `ToolActions` em `model.rs`; `manifest.rs` valida v2 (só `id`, `name`, `type` obrigatórios, campos desconhecidos aceitos, compatibilidade de leitura v1).
  - Novo `catalog.rs` persiste `<data_dir>/catalog.json` atomicamente (caminhos absolutos + fichas externas).
  - `discovery.rs` combina `tools/` + `catalog.json`, aceita pastas sem `jys.json`, sinaliza `missing_path` sem quebrar, e implementa `inspect_folder(path)`.
  - `scaffold.rs` e `templates/` removidos; `tools/exemplo-*/jys.json` migradas para v2.
  - Testes unitários no core cobrindo v2 mínimo, v2 completo, campos desconhecidos, v1 legado, ficha externa sem tocar na pasta da ferramenta, pasta fora de `tools/`, pasta ausente e `inspect_folder`.
- **R2:**
  - `execution.rs` executa `actions.run`, `actions.install.command` e `actions.open.command` sem shell implícito e sem checagem de hash/aprovação, mantendo logs em lote e parada de árvore de processos.
  - `state.rs` migra SQLite para v3 removendo `tool_approvals` e preservando demais tabelas.
  - `integrations.rs` suporta gerar/copiar trecho MCP e aplicar com merge seguro (OpenCode/Copilot), além de instalar (link/junction) ou copiar skill para a pasta do agente sem sobrescrever nada alheio.
  - `organization.rs` integra `status`/`tags`/`notes` da ficha como fallback e inclui `type`/`link`/`notes` na busca `Ctrl+K`.
  - `cargo test -p jysnexus-core` 100% verde.
- **R3:**
  - `app/src/lib/api.ts` e `app/src/lib/mock.ts` atualizados para o contrato v2 (espelhado em `docs/arquitetura.md`).
  - `ScaffoldDialog.svelte` removido; `AddToolDialog.svelte` implementado (escolher pasta, pré-preenchimento via `inspect_folder`, criação de ficha externa sem alterar a pasta).
  - `Catalog.svelte` filtra por `type` (App, CLI, MCP, Skill, Outro), usuário, status, coleção e tag; mantém Favoritos, Recentes e "Mostrar arquivadas".
  - `ToolDetail.svelte` remove aba Tela, formulário de argumentos CLI, permissões e aprovação por hash; mostra ações declaradas na ficha (só aparece o que existir), confirmação simples antes de rodar/instalar/aplicar, edição da ficha externa, remoção do catálogo e aba Organização intacta.
  - `app/src/styles/tokens.css`, paleta de cores e fonte Inter preservados integralmente.
  - `npm run check`, `npm run test` e `npm run build` verdes.
- **R4:**
  - `src-tauri/src/protocol.rs` removido; `tauri-plugin-dialog` adicionado para o seletor nativo de pastas (Windows/Linux) com capability configurada.
  - Comandos Tauri atualizados e alinhados 1:1 com `app/src/lib/api.ts`.
  - `open_tool_action` usa `tauri-plugin-opener` quando `actions.open.path` é arquivo/pasta/URL, e delega ao core quando `actions.open.command` é comando.
  - `cargo check --workspace` e `cargo test --workspace` verdes.
- **R5:**
  - Verificação completa: `cargo test --workspace`, `npm run check`, `npm run test`, `npm run build`, `npm run tauri build`.
  - Evidências registradas em `docs/verificacao.md`.

---

## 8. Riscos e Mitigações

| Risco | Impacto | Mitigação |
| --- | --- | --- |
| **Divergência entre R1 (Rust) e R3 (TS) rodando em paralelo na Onda 1** | Médio | Contrato completo de tipos e comandos já congelado em `docs/arquitetura.md` e `docs/jys-json.md`; R4 valida integração 1:1 na compilação e revisão antes do merge. |
| **Conflito entre `status`/`tags`/`notes` da ficha e de `.jysnexus/organization.json`** | Médio | Precedência explícita e documentada: `organization.json` sobrepõe quando editado pelo usuário; ficha fornece valores base. Nunca se escreve em `jys.json` dentro da pasta da ferramenta. |
| **Muitos watchers em pastas externas fora de `tools/`** | Baixo/Médio | Observar `<workspace>/tools/` (se existir) e `.jysnexus/organization.json` continuamente; para pastas externas em `catalog.json`, observar de forma leve o arquivo `jys.json` (limitado a um teto seguro, ex. 64 pastas) com fallback silencioso para "Reescanear". |
| **Pasta externa movida ou removida do disco** | Médio | Nunca derruba o app nem apaga ficha/organização; marca com aviso `missing_path` e oferece relocalizar pasta ou remover do catálogo. |
| **Remoção do protocolo `jys-app://` para `exemplo-app`** | Baixo | `exemplo-app` passa a declarar `actions.open.path: "ui/index.html"`, abrindo no navegador padrão do sistema via `tauri-plugin-opener`. |
| **Adição de `tauri-plugin-dialog` (dependência nova)** | Baixo | Plugin oficial do Tauri 2 para diálogo nativo de pasta; também permitimos digitar/colar o caminho manualmente na UI como fallback imediato. |
| **Caminhos absolutos da máquina irem para o git** | Alto | `catalog.json` fica exclusivamente em `<data_dir>/catalog.json` (fora do repositório), nunca em `.jysnexus/`. |
| **Verificação nativa Linux indisponível no host Windows** | Conhecido | Isolar código específico de SO por `cfg` e cobrir lógica multiplataforma em testes unitários do core; registrar limitação em `docs/verificacao.md`. |
