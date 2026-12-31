# Arquitetura — JysNexus

Status: aprovada em 2026-12-31, com as correções solicitadas (dependências de T3, erro para `cli` sem `run` e resolução explícita de `argv[0]` em §5.1.1).

## 1. Visão e princípios

JysNexus é um sistema modular local: cada ferramenta é uma pasta independente em `tools/` com um manifesto `jys.json`, documentação e, opcionalmente, uma ou mais interfaces (`app`, `cli`, `mcp`, `skill`). O aplicativo desktop descobre essas pastas e oferece catálogo, documentação, execução controlada, logs e ativação de MCPs/skills para agentes.

Princípios que guiam as decisões:

1. **Core puro e reutilizável.** Toda regra de negócio mora em `crates/core` (`jysnexus-core`), sem Tauri. A futura versão web/servidor reutiliza o mesmo crate; só a casca de transporte muda.
2. **Ferramentas são independentes.** Cada pasta pode usar qualquer linguagem e é descrita apenas pelo `jys.json`. O app não precisa de cadastro central: a pasta é a fonte da verdade.
3. **Humano no controle.** Execução exige aprovação na primeira vez e sempre que o manifesto mudar. Ativação de integrações é explícita e reversível.
4. **Nada existente é apagado.** Atualizações de configuração de agentes são merges cirúrgicos com detecção de conflito e ledger de propriedade.
5. **Rápido e resiliente.** A janela abre sem esperar varredura; erros de uma ferramenta nunca derrubam o app; execuções longas não bloqueiam a UI.

## 2. Visão de componentes

```text
┌──────────────────────────── app/ (Svelte 5 + TS) ────────────────────────────┐
│ shell/sidebar · catálogo · busca Ctrl+K · detalhes · execução/logs ·        │
│ ativação de agentes · assistente de nova ferramenta                         │
│                        app/src/lib/api.ts (único ponto de invoke/listen)    │
└───────────────────────────────────┬──────────────────────────────────────────┘
                                    │ comandos Tauri + eventos
┌──────────────────────────── src-tauri/ (fina) ──────────────────────────────┐
│ estado gerenciado (Core), comandos async, tradução de eventos, protocolo    │
│ jys-app:// para telas de ferramentas, paths do sistema, janela             │
└───────────────────────────────────┬──────────────────────────────────────────┘
                                    │ chamadas Rust
┌──────────────────────────── crates/core/ ───────────────────────────────────┐
│ model/manifest · discovery · watcher · execution · state(SQLite) ·          │
│ integrations (OpenCode, Copilot, skills) · scaffold(templates)              │
│ Sem Tauri, sem HTTP, sem UI. Recebe paths e devolve tipos/eventos.          │
└───────────────────────────────────┬──────────────────────────────────────────┘
                                    │
             tools/<id>/jys.json + arquivos · workspace/.opencode · .mcp.json
             data_dir/jysnexus.db (preferências, aprovações, histórico, logs)
```

### 2.1 `crates/core` — `jysnexus-core`

Responsabilidades e módulos previstos:

| Módulo | Responsabilidade |
| --- | --- |
| `model` | Tipos do domínio: `Manifest`, `Interface`, `Tool`, `ToolIssue`, `RunStatus`, `ActivationStatus`, eventos. |
| `manifest` | Parse + validação do `jys.json` com mensagens precisas (caminho JSON, código, severidade). Validação manual tipada; o JSON Schema é o contrato documental/editorial. |
| `discovery` | Varredura de `tools/`, leitura de docs, verificação de arquivos de interface, detecção de duplicidade/id divergente, geração de snapshot + problemas. |
| `watcher` | Observação recursiva de `tools/` via `notify`, debounce e emissão de mudança. |
| `state` | SQLite (migrações, preferências, aprovações, histórico, logs em lote, ledger de integrações). |
| `execution` | Gerenciamento de processos assíncronos, captura de stdout/stderr, ring buffer, persistência em lote, parada de árvore de processos, eventos. |
| `integrations` | Adaptadores OpenCode e GitHub Copilot para MCP e skills, merge seguro, conflitos, ativação/desativação. |
| `scaffold` | Criação de ferramenta a partir de templates embutidos, sem sobrescrever pastas. |
| `paths` | Resolução de workspace, `tools/`, data dir e validação de caminhos relativos. |

O core expõe uma fachada (`JysNexus`/`Core`) que compõe esses módulos e recebe uma configuração explícita:

```rust
pub struct CoreConfig {
    pub workspace_dir: PathBuf, // contém tools/ e recebe .opencode/, .mcp.json, .github/skills/
    pub tools_dir: PathBuf,     // normalmente workspace_dir/tools
    pub data_dir: PathBuf,      // jysnexus.db
}

pub struct CoreEvent { /* ToolsChanged | RunLog | RunStatus */ }
```

A camada Tauri (ou um futuro servidor) assina os eventos por um `broadcast::Receiver` do core. O core não conhece janelas, IPC nem Tauri.

### 2.2 `src-tauri` — casca desktop

- Cria o estado gerenciado com `Core` inicializado a partir dos paths resolvidos.
- Expõe comandos Tauri finos e assíncronos: `list_tools`, `get_tool`, `read_tool_doc`, `start_run`, `confirm_and_start_run`, `stop_run`, `get_run_logs`, `set_activation`, `list_activations`, `scaffold_tool`, `get_preferences`, `set_preference`, `rescan`.
- Traduz eventos do core para eventos Tauri: `workspace://changed`, `run://log`, `run://status`.
- Registra o protocolo customizado `jys-app://` para servir arquivos da pasta de uma ferramenta dentro de um iframe sandbox (ver §7).
- Resolve paths padrão do sistema (dados do app, diretório atual, `JYSNEXUS_HOME`).
- No fechamento da janela, encerra execuções ativas antes de sair.
- Nada de regra de negócio: sem validação de manifesto, sem SQL, sem merge de config aqui.

### 2.3 `app` — interface

Svelte 5 + TypeScript + Vite, sem framework de UI pesado. Estrutura prevista:

```text
app/
  index.html
  package.json
  vite.config.ts
  tsconfig.json
  src/
    main.ts
    App.svelte
    styles/            tokens.css, base.css
    lib/
      api.ts           tipos TS + wrappers de invoke/listen
      stores/          estado (ferramentas, filtros, execução, toasts, preferências)
      search.ts        busca ranqueada (id, nome, descrição, categoria, interfaces)
      format.ts        rótulos, datas, paths
    components/        Sidebar, Topbar, CommandPalette, ToolCard, Filters,
                       ToolDetail, RunPanel, LogViewer, ActivationPanel,
                       AppFrame, ScaffoldDialog, IssuesView, Toasts, ...
```

- A UI nunca chama `invoke` diretamente: tudo passa por `api.ts`, o que permite testes com mock e a troca futura do transporte.
- Stores mantêm o snapshot atual; após `workspace://changed`, recarregam a lista (com debounce curto no backend).
- Logs ao vivo: buffer limitado por execução (5.000 linhas na UI), append em lote via `requestAnimationFrame`/microtask para não travar com saída intensa.
- Navegação por teclado é requisito funcional, não extra (ver §6).

## 3. Resolução de workspace e dados

O core recebe paths prontos. A casca Tauri resolve `workspace_dir` nesta ordem:

1. Variável de ambiente `JYSNEXUS_HOME`, se definida.
2. Preferência `workspace_root` no SQLite, se existir e contiver `tools/`.
3. Em desenvolvimento (`cfg!(debug_assertions)`): raiz do repositório (`CARGO_MANIFEST_DIR/..`).
4. Diretório atual, se contiver `tools/`.
5. Em build instalado, `data_dir/workspace` (criado com `tools/` vazio). O usuário pode apontar para o repositório via `JYSNEXUS_HOME` ou preferência.

`data_dir` é o diretório de dados do app (Tauri `app_data_dir`, ex.: `%APPDATA%/com.jysnexus.app` no Windows, `~/.local/share/com.jysnexus.app` no Linux). Arquivos:

```text
<data_dir>/jysnexus.db        SQLite (preferências, aprovações, histórico, logs, ledger)
<data_dir>/workspace/tools/   apenas fallback de build instalado sem workspace
```

O workspace é a raiz do projeto JysNexus: contém `tools/` e recebe os artefatos locais de integração (`.opencode/`, `.mcp.json`, `.github/skills/`), todos ignorados pelo git.

## 4. Descoberta, validação e atualização

### 4.1 Varredura

`discovery::scan(tools_dir)` percorre apenas os filhos diretos de `tools/` (pastas; ignora arquivos soltos e pastas ocultas como `.git`). Para cada pasta:

1. Lê `jys.json` (limite de 256 KiB). Ausência, JSON inválido ou falha de leitura viram `ToolIssue` de severidade `error`.
2. Valida contra o contrato do schema v1 + regras cruzadas:
   - `id` deve ser igual ao nome da pasta;
   - ids duplicados invalidam todas as ferramentas envolvidas (`duplicate_id`);
   - `interfaces` precisa ter ao menos uma chave;
   - `required` não pode ser `true` em argumento com `default`;
   - `default` precisa bater com `kind` (string/boolean);
   - flags e nomes de argumentos CLI não podem se repetir;
   - caminhos relativos (`cwd`, `app.entry`, `skill.entry`) não podem escapar da pasta da ferramenta;
   - interface `cli` exige ao menos um `commands.<so>.run` (em `windows` ou `linux`); ter apenas `mcp` não basta (`missing_command`);
   - interface `mcp` exige ao menos um comando MCP efetivo em algum SO (`commands.<so>.mcp` ou, na falta dele, `commands.<so>.run`); sem nenhum, `missing_command`;
   - ausência de comando apenas em um dos SOs não é erro de manifesto: vira warning `unsupported_os` para aquele SO.
3. Um manifesto com qualquer erro de schema/regra é **inválido**: não entra no catálogo executável, mas aparece em "Problemas" com pasta, código, caminho JSON e mensagem.
4. Ferramenta válida recebe verificações de runtime que geram `warning` (não invalidam):
   - `README.md` ausente (e sem `SKILL.md` de fallback) → `missing_docs`;
   - `app.entry` inexistente → `missing_app_entry` (aba Tela desabilitada com explicação);
   - `skill.entry` inexistente → `missing_skill_entry` (ativação de skill desabilitada);
   - comando sem entrada para o SO atual → `unsupported_os` (executar/ativar MCP fica desabilitado com explicação).
5. Documentação: `README.md` da raiz da ferramenta; se ausente, `SKILL.md`. Conteúdo limitado a 512 KiB e devolvido como Markdown bruto para renderização sanitizada na UI.
6. Uma pasta sem `jys.json` gera `error` (`missing_manifest`) — não é silenciosamente ignorada, pois indica ferramenta incompleta.

O snapshot retornado contém `tools` (válidas), `issues` (erros e avisos, inclusive das válidas) e `scanned_at`. A UI mostra badge de aviso no card quando a ferramenta tem warnings.

### 4.2 Watcher

- `notify` observa `tools/` recursivamente e também o pai para detectar remoção/recreação de `tools/`.
- Debounce de 250 ms agrupa rajadas de eventos; ao disparar, o core reexecuta a varredura completa (barato para dezenas/centenas de pastas) e publica `CoreEvent::ToolsChanged { snapshot }` somente se o snapshot mudou (comparação de hash/estrutura).
- Eventos são filtrados para caminhos relevantes (`jys.json`, `README.md`, `SKILL.md`, `ui/`/entradas de app, criação/remoção de pasta de primeiro nível) para evitar varreduras causadas por logs ou artefatos.
- Falha ao criar o watcher não derruba o app: vira aviso e o botão "Reescanear" continua funcionando.

## 5. Execução de ferramentas

### 5.1 Modelo de comando

- `commands.<so>.run` é o comando de execução; `commands.<so>.mcp` é um override opcional para o servidor MCP (se ausente, usa `run`). `cwd` é relativo à pasta da ferramenta, padrão `.`.
- `argv` é executado diretamente, sem shell. A UI nunca monta linha de comando; ela envia valores dos argumentos declarados em `interfaces.cli.args` e o core monta o `argv` final (append dos argumentos após o comando base).
- O core nunca interpola strings em um shell. Valores de argumentos são tokens únicos, mesmo com espaços, aspas ou `;`.
- No Windows, `python` é o executável usual; no Linux, `python3`. Os exemplos declaram ambos em `commands`.

#### 5.1.1 Resolução de `argv[0]`

A resolução acontece no core, antes de qualquer spawn ou escrita de config de MCP, e produz sempre um caminho absoluto para o programa. Ela depende do SO-alvo e do `cwd` já resolvido. Seja `tool_dir` a pasta real da ferramenta (canonicalizada) e `cwd = canonical(tool_dir / commands[so].cwd.unwrap_or("."))`; `cwd` precisa existir, ser diretório e permanecer dentro de `tool_dir`.

1. **Nome simples** (`python`, `node`, `git`): não contém separador de caminho (`/`; no Windows também `\`) e não começa com `./`, `.\` ou `../`. É resolvido **somente pelo `PATH` herdado**, nunca pelo `cwd`. O primeiro arquivo executável encontrado é usado; se nenhum for encontrado → `ProgramNotFound`.
   - **Windows:** para cada diretório de `PATH`, tentar `nome + ext` para as extensões de `PATHEXT` que sejam nativas (`.exe`, `.com`, case-insensitive; padrão `.EXE;.COM` se `PATHEXT` não estiver definido). `.bat`, `.cmd`, `.ps1` e associações não são aceitos, pois exigiriam shell.
   - **Linux:** para cada diretório de `PATH` (entradas vazias são ignoradas), aceitar arquivo regular com bit de execução (`x`) para o usuário atual; scripts com shebang são válidos.
2. **Caminho relativo** (`bin/app`, `./app`, `.\app.exe`, `sub/ferramenta`): contém separador ou começa com `./`, `.\` ou `../`. É resolvido contra o `cwd` resolvido: `cwd.join(argv[0])`. O caminho é normalizado/canonicalizado e precisa permanecer dentro de `tool_dir` (tentar escapar com `..` → `ProgramEscapesTool`).
   - Exemplo: `cwd: "."`, `argv[0]: "bin/app"` → `<tool_dir>/bin/app` (Linux) / `<tool_dir>/bin/app.exe` (Windows, ver abaixo).
   - Exemplo: `cwd: "dist"`, `argv[0]: "bin/app"` → `<tool_dir>/dist/bin/app`. Para se referir ao próprio `cwd`, use `./app` ou `.\app.exe`.
   - **Windows:** aceitar somente executáveis nativos. Se o caminho já terminar em `.exe` ou `.com` (case-insensitive) e existir, usá-lo; caso contrário, tentar `caminho + ".exe"` e depois `caminho + ".com"`. Um arquivo sem extensão ou com `.bat`/`.cmd`/`.sh` não é executável direto → `ProgramNotExecutable` (ou `ProgramNotFound` se nenhuma tentativa existir). Nunca invocar `cmd.exe` implicitamente.
   - **Linux:** aceitar o arquivo exato se for regular e executável (`x`); não acrescentar extensões. Se existir mas não for executável → `ProgramNotExecutable`; se não existir → `ProgramNotFound`.
3. **Caminho absoluto** (`/usr/bin/python3`, `C:\Python\python.exe`, `\\?\...`): usado como está, sem confinamento em `tool_dir`, com as mesmas verificações de executabilidade do SO (Windows: `.exe`/`.com` ou tentativa de sufixo `.exe`/`.com`; Linux: arquivo regular com bit `x`). Caminhos absolutos tornam o manifesto específico da máquina e são desencorajados nos exemplos, mas são permitidos.
4. O programa resolvido (caminho absoluto) substitui `argv[0]` no spawn. Os demais tokens são passados literalmente, sem alteração.
5. A mesma resolução é usada na ativação MCP: o comando gravado em `.opencode/...` e em `.mcp.json` usa o caminho absoluto resolvido e `cwd` absoluto, para que o agente não dependa da própria lógica de resolução nem do diretório de onde foi iniciado.
6. O diálogo de confirmação e o histórico mostram o comando resolvido (programa absoluto + argumentos) e o `cwd` absoluto. O `fingerprint` de aprovação continua sendo o hash do manifesto; a resolução é determinística para um mesmo ambiente e é coberta por testes no Windows e em lógica Unix testável.

Erros dessa etapa: `CwdInvalid`, `ProgramNotFound`, `ProgramNotExecutable`, `ProgramEscapesTool`. Todos são retornados antes de qualquer spawn ou escrita de configuração.

### 5.2 Ciclo de vida

1. `start_run(tool_id, args)` valida ferramenta, SO, comando, argumentos e se já existe execução ativa daquela ferramenta. Se o hash do manifesto atual não está aprovado no SQLite, retorna `ApprovalRequired { fingerprint, command_preview, cwd, permissions }` sem iniciar nada.
2. A UI mostra o diálogo de confirmação (comando exato, diretório, permissões declaradas). Se o usuário cancelar, nada acontece. Se confirmar, chama `confirm_and_start_run`, que grava a aprovação para `(tool_id, fingerprint)` e inicia a execução.
3. `RunManager` (tokio) cria a execução com `Uuid`, registra no SQLite (`status = running`), lança o processo (árvore própria: Job Object no Windows / grupo de processos no Unix), e inicia leitores de stdout/stderr.
4. Linhas são lidas como bytes, decodificadas com perda de UTF-8, têm sequências ANSI removidas e são emitidas em `CoreEvent::RunLog` com `seq`, `stream`, `text`, `ts`. Um escritor em lote grava no SQLite a cada ~100 ms (ou 100 linhas) para não bloquear.
5. Ao terminar, o status vira `exited` (código 0), `failed` (código ≠ 0 ou erro de spawn) ou `stopped` (parada solicitada). A UI recebe `RunStatus`.
6. `stop_run(run_id)` pede encerramento gracioso e, após 2 s, força a árvore inteira. No Windows, o Job Object garante que filhos também sejam encerrados; no Unix, sinaliza o grupo de processos. Retorna o status final.
7. Execuções ativas no fechamento do app são encerradas; no próximo início, linhas `running` órfãs no SQLite são marcadas `interrupted`.

### 5.3 Concorrência e limites

- Uma execução ativa por ferramenta; ferramentas diferentes podem rodar em paralelo (limite padrão de 8 execuções ativas, erro `TooManyRuns` acima disso).
- Buffer em memória por execução: 10.000 linhas (ring) no core; UI exibe até 5.000. Persistência: até 20.000 linhas por execução (truncando com linha de sistema `… saída truncada …`) e retenção das últimas 200 execuções ou 30 dias, o que ocorrer primeiro, com prune no início do app.
- O comando `get_run_logs(run_id)` retorna o histórico persistido para reabrir o painel; logs ao vivo chegam por evento.
- `start_run`/`stop_run` são assíncronos e não seguram locks do SQLite durante I/O de processo.

### 5.4 Aprovação

Tabela `tool_approvals(tool_id, fingerprint, approved_at, PRIMARY KEY(tool_id, fingerprint))`. `fingerprint` = SHA-256 do JSON canônico do manifesto validado (inclui id, versão, comandos, permissões, interfaces e entrypoints). Consequências:

- primeira execução de uma ferramenta sempre pede confirmação;
- mudar qualquer campo relevante do manifesto exige nova confirmação;
- aprovações antigas podem ser mantidas para histórico/rollback, mas só o hash atual libera execução.

## 6. Interface e experiência

### 6.1 Tema e layout

- Tema escuro: fundo grafite (`#0f1117`), superfícies (`#171a22`, `#1e2230`), bordas sutis (`#2a2f3d`), destaque roxo (`#8b5cf6`, hover `#a78bfa`, fundo suave `rgba(139,92,246,.14)`), texto principal `#e8e9f0`, secundário `#9aa0b4`, sucesso `#34d399`, alerta `#fbbf24`, erro `#f87171`.
- Fonte Inter empacotada (`@fontsource/inter`), pesos 400/500/600/700. Nenhum recurso remoto.
- Layout: sidebar recolhível à esquerda (largura ~248 px; recolhida ~64 px, só ícones com tooltip/aria-label), topbar com título, gatilho de busca (`Ctrl K`) e botão "Nova ferramenta"; área principal com scroll próprio.
- Sidebar: "Ferramentas", "Problemas" (contador de erros/avisos), e ação "Nova ferramenta". Estado recolhido persiste em `preferences`.
- Breakpoint estreito: sidebar vira gaveta acessível; cards empilham; console permanece utilizável.

### 6.2 Catálogo (tela inicial)

- Grid de cards de ferramentas válidas: nome, descrição (2 linhas), versão, categoria, badges de interface (App/CLI/MCP/Skill), indicadores de usuário (Humano/Agente), ponto de aviso se houver warning.
- Filtros: tipo (Todos, App, CLI, MCP, Skill; ferramenta com múltiplas interfaces aparece em cada tipo) e usuário (Todos, Humano, Agente; corresponde a `users`). Filtros combinam com AND. Categoria é um select opcional adicional (útil quando o catálogo crescer). Contadores e estado vazio explicativo.
- A lista de problemas fica separada na visão "Problemas", nunca misturada aos cards executáveis.

### 6.3 Busca (Ctrl+K)

- `Ctrl+K` (e `Cmd+K` no macOS, por simetria) abre um command palette com campo de busca focado; `Esc` fecha; `↑/↓` navegam; `Enter` abre a ferramenta; `Tab` prende o foco no modal.
- Busca ranqueada e case-insensitive/diacrítica-insensível sobre id, nome, descrição, categoria e interfaces; destaca correspondência; busca em todas as ferramentas válidas, independentemente dos filtros atuais.
- Também acessível por botão na topbar; `Ctrl+K` funciona de qualquer tela, inclusive dentro do detalhe.

### 6.4 Detalhes da ferramenta

- Cabeçalho: voltar, nome, id, versão, categoria, badges de usuário/interface, permissões e requisitos; ações contextuais.
- Abas (somente as aplicáveis): **Documentação** (README/SKILL renderizado e sanitizado; links externos abrem no navegador do sistema), **Tela** (interface `app` em iframe sandbox; ver §7), **Executar** (formulário de argumentos CLI quando houver, botões Executar/Parar, status, console de logs com auto-scroll, limpar visualização e copiar), **Agentes** (toggles de MCP/skill por agente, status, conflitos e explicação do que será escrito).
- Executar: se falta aprovação, abre diálogo com comando/cwd/permissões; se falta comando para o SO ou há warning impeditivo, o botão explica o motivo em vez de falhar silenciosamente.
- Console: linha de comando exibida no topo, streams diferenciados por cor/prefixo acessível (não só cor), `role="log"` com `aria-live="polite"` limitado, botão "Ir para o fim" quando o usuário rola para cima. Ao reabrir a ferramenta, carrega logs da última execução via `get_run_logs`.
- Teclado: foco visível em tudo, `Esc` fecha modais, setas navegam em abas/listas, `Enter`/`Espaço` acionam. Atalhos: `Ctrl+K` busca, `?` abre ajuda de atalhos, `g` depois `h` vai para o catálogo (fora de campos de texto).

### 6.5 Nova ferramenta

- Diálogo assistente: modelo (CLI Python, MCP Python, Skill, App HTML), id (kebab-case, validado ao vivo), nome, descrição, categoria (padrão `ferramentas`), usuários (Humano/Agente, ao menos um). O resumo mostra os arquivos que serão criados.
- `scaffold_tool(spec)` no core valida o id, recusa pasta existente (`AlreadyExists`), renderiza templates embutidos, cria em diretório temporário dentro de `tools/` e renomeia para `tools/<id>` ao final; em erro, limpa o temporário. O watcher atualiza o catálogo e a UI abre o detalhe da nova ferramenta.
- Os templates são ferramentas válidas de primeira (manifesto passa no validador, README presente, exemplo mínimo funcional). O template MCP usa Python padrão da biblioteca, sem dependências externas, implementando o handshake mínimo MCP stdio.

## 7. Interface `app` (tela própria)

- `interfaces.app.entry` aponta para um HTML dentro da pasta da ferramenta (ex.: `ui/index.html`), com recursos relativos permitidos (JS/CSS/imagens locais).
- A casca Tauri registra o protocolo `jys-app://` e serve somente arquivos dentro de `tools/<id>/`, com proteção contra path traversal e sem listagem de diretório. No Windows o URL tem a forma `http://jys-app.localhost/<id>/<path>`; no Linux, `jys-app://localhost/<id>/<path>` — a conversão fica em `src-tauri` e a UI recebe o URL pronto via comando `get_app_url`.
- O iframe usa `sandbox="allow-scripts"` (sem `allow-same-origin`, `allow-top-navigation`, `allow-popups` ou `allow-forms`), `referrerpolicy="no-referrer"` e título acessível. Assim o conteúdo da ferramenta não acessa o contexto Tauri nem o DOM do app.
- CSP do documento servido pelo protocolo: `default-src 'self' 'unsafe-inline' data: blob:; connect-src 'none'` quando `network` não está nas permissões; com `network`, `connect-src *`. `'unsafe-inline'` é aceitável apenas nesse documento isolado e sandboxed, não na página principal do app.
- A UI principal mantém CSP restritiva (`default-src 'self'`; `frame-src` limitado ao protocolo `jys-app`), sem `unsafe-eval`.
- Escopo da v1: a tela é autocontida e não recebe ponte de RPC do host. Ela roda no sandbox, pode ter interatividade própria e fazer rede somente se declarar `network`. Uma ponte futura (`postMessage` com capacidades) será adicionada sem quebrar o contrato.

## 8. Integrações com agentes

### 8.1 Alvos da v1

Escopo **projeto** (workspace), para não alterar configurações globais do usuário sem pedir. Agentes suportados: `opencode` e `copilot`. Formatos verificados na documentação oficial em dez/2026 e a confirmar nos testes de implementação:

| Recurso | OpenCode | GitHub Copilot |
| --- | --- | --- |
| MCP | Config de projeto existente (`.opencode/opencode.jsonc`, `.opencode/opencode.json`, `opencode.jsonc` ou `opencode.json`, nessa ordem; senão cria `.opencode/opencode.json`), chave `mcp.servers["jysnexus-<id>"]` = `{ "type": "local", "command": [...argv], "cwd": "<dir da ferramenta>" }` | `.mcp.json` na raiz do workspace, chave `mcpServers["jysnexus-<id>"]` = `{ "type": "local", "command": "<argv[0]>", "args": [...], "cwd": "<dir>", "tools": ["*"] }` (formato portátil lido pelo Copilot CLI/VS Code) |
| Skill | Link de diretório em `.opencode/skills/<id>` apontando para `tools/<id>` | Link de diretório em `.github/skills/<id>` apontando para `tools/<id>` |

Notas:

- O comando MCP usa `commands.<so>.mcp`, se existir; senão `commands.<so>.run`, com `argv[0]` e `cwd` resolvidos conforme §5.1.1 e gravados como caminhos absolutos. Sem comando para o SO atual, a ativação de MCP retorna erro explicativo.
- Links: symlink em Unix; junction em Windows (não exige privilégio de administrador). Se a criação de link falhar, a ativação falha com erro claro (não copia silenciosamente, para evitar skill obsoleta). A desativação remove apenas o link que aponta para a ferramenta.
- Configurações e links de integração são artefatos locais e ficam no `.gitignore`. Nenhum segredo é escrito; se uma entrada precisar de token, o usuário configura a variável de ambiente no próprio agente.
- Ativar só é permitido para ferramentas com `agent` em `users` e com a interface correspondente. A UI mostra claramente o que será alterado (caminho do arquivo, chave e comando) antes de o usuário ligar o toggle.

### 8.2 Merge seguro e propriedade

- **JSON/JSONC:** editar com preservação de comentários e formatação (`jsonc-parser` com edições pontuais). Arquivo inexistente é criado; arquivo existente inválido é reportado e **não** é sobrescrito. Nunca reescrever o arquivo inteiro a partir de um `Value` genérico.
- **Ledger** em SQLite: `integrations(agent, kind, tool_id, target_path, entry_key, installed_fingerprint, created_at, PRIMARY KEY(agent, kind, tool_id))`, onde `installed_fingerprint` é o hash do valor que gravamos (JSON canônico da entrada ou caminho do link).
- Ativar/atualizar (`set_activation(..., enabled=true)`):
  1. Se a chave/link não existe: insere e registra no ledger.
  2. Se existe e é exatamente o que o ledger diz que instalamos (fingerprint atual == `installed_fingerprint`): atualiza para o valor desejado (ex.: ferramenta mudou de versão) e atualiza o ledger.
  3. Se existe e difere do que instalamos (ou não há ledger): retorna `IntegrationConflict` com o motivo e **não escreve nada**. O usuário resolve manualmente; nunca sobrescrevemos configuração alheia.
  4. Se já está igual ao desejado: idempotente, apenas garante o ledger.
- Desativar: remove a entrada/link somente se o estado atual ainda bate com o ledger; se foi modificado pelo usuário, retorna conflito e mantém tudo. Se a entrada já sumiu, apenas limpa o ledger.
- Escrita atômica: escrever em arquivo temporário no mesmo diretório e substituir o destino; em falha, o original permanece intacto. Preservar permissões do arquivo original no Unix quando possível.
- `list_activations(tool_id)` lê os alvos e o ledger e retorna, por agente/recurso: `active`, `inactive`, `modified` (entrada existe mas difere do instalado), `conflict` ou `error`.

### 8.3 Interface de ativação

```text
set_activation(tool_id, agent, kind, enabled) -> ActivationStatus
```

`agent ∈ {"opencode","copilot"}`, `kind ∈ {"mcp","skill"}`. A UI só oferece os pares aplicáveis à ferramenta (tem interface mcp/skill, usuário agent, SO suportado).

## 9. Templates e criação de ferramentas

Templates embutidos no crate (`include_str!`), cada um com `jys.json`, `README.md` e arquivos-fonte mínimos:

| Template | Interface | Conteúdo |
| --- | --- | --- |
| `cli-python` | `cli` | `main.py` com `argparse`, argumentos declarados no manifesto; comandos Windows/Linux. |
| `mcp-python` | `mcp` | Servidor MCP stdio em Python sem dependências externas (JSON-RPC por linha: `initialize`, `notifications/initialized`, `tools/list`, `tools/call` com echo). |
| `skill` | `skill` | `SKILL.md` com frontmatter `name`/`description` e instruções; `README.md`. Sem comando obrigatório. |
| `app-html` | `app` | `ui/index.html` interativo e autocontido, no tema do JysNexus. |

O template `skill` usa o `id` como `name` no frontmatter. O `jys.json` gerado é validado pelo próprio validador antes de finalizar; os testes do core garantem que todos os templates são válidos e executáveis quando aplicável.

## 10. Estado local (SQLite)

`rusqlite` com feature `bundled`. `PRAGMA journal_mode=WAL`, `foreign_keys=ON`, `busy_timeout=5000`. Migrações versionadas via `PRAGMA user_version` e aplicadas em transação. Acesso protegido por `Mutex<Connection>`; operações chamadas de forma síncrona curta ou via `spawn_blocking` para não ocupar workers do tokio.

Tabelas previstas:

- `preferences(key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at TEXT NOT NULL)` — sidebar recolhida, filtros, workspace, último snapshot não (snapshot é sempre recalculado).
- `tool_approvals(tool_id TEXT NOT NULL, fingerprint TEXT NOT NULL, approved_at TEXT NOT NULL, PRIMARY KEY(tool_id, fingerprint))`.
- `runs(id TEXT PRIMARY KEY, tool_id TEXT NOT NULL, tool_version TEXT NOT NULL, argv_json TEXT NOT NULL, cwd TEXT NOT NULL, status TEXT NOT NULL, exit_code INTEGER, started_at TEXT NOT NULL, ended_at TEXT)` com índice por `started_at`.
- `run_logs(id INTEGER PRIMARY KEY AUTOINCREMENT, run_id TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE, seq INTEGER NOT NULL, stream TEXT NOT NULL, text TEXT NOT NULL, ts TEXT NOT NULL)` com índice `(run_id, seq)`.
- `integrations(...)` conforme §8.2.

Nada de segredos no banco. Logs podem conter dados sensíveis impressos pela ferramenta; ficam apenas no banco local e não são commitados. Prune remove execuções antigas e seus logs.

## 11. Fluxos principais

### 11.1 Abertura

1. Tauri cria janela e inicializa `Core` (abre SQLite, migra, marca execuções órfãs como interrompidas, inicia watcher em background).
2. Frontend monta o shell imediatamente e chama `list_tools` (assíncrono). Enquanto isso mostra skeleton.
3. Snapshot chega; catálogo renderiza. Varredura inicial não bloqueia a criação da janela nem o paint.

### 11.2 Ciclo de uma execução

```text
UI: start_run ──► core: valida + checa aprovação
                       │
          precisa ─────┴──── aprovada ──► spawn ──► eventos RunLog/RunStatus ──► UI
             │                                         └─► writer em lote ─► SQLite
             ▼
     ApprovalRequired ──► modal ──► confirm_and_start_run ──► spawn
```

### 11.3 Atualização de ferramenta

Watcher detecta alteração → debounce → `scan` → snapshot comparado → `ToolsChanged` → UI recarrega lista e detalhe aberto (se a ferramenta aberta ficou inválida, mostra problemas; se o hash mudou, próxima execução pede aprovação).

## 12. Segurança e ameaça (v1)

- **Execução:** sem shell; `cwd` confinado à pasta da ferramenta; `argv[0]` resolvido explicitamente (§5.1.1: nome simples via `PATH`, relativo a partir do `cwd`, absoluto como está; no Windows só `.exe`/`.com`); argumentos são tokens únicos; aprovação obrigatória por hash de manifesto; árvore de processos encerrada de fato.
- **Permissões:** declaradas no manifesto e exibidas no card/detalhe/diálogo de confirmação. Para processos CLI/MCP, a v1 **não** aplica sandbox de SO (a ferramenta roda com os direitos do usuário); a declaração é informativa e orienta o consentimento. Para telas `app`, a CSP restringe rede conforme `permissions` e o iframe é sandboxed. Sandbox de processo por SO fica registrado como evolução futura.
- **Configurações de agentes:** merge sem sobrescrita, ledger de propriedade, conflito explícito, escrita atômica, nunca apaga configurações existentes.
- **Interface:** Markdown sanitizado, logs como texto, CSP restritiva, iframe sandbox sem same-origin, links externos via opener do sistema (somente http/https), nenhum segredo em logs do próprio app.
- **Caminhos:** rejeitar caminhos absolutos, `..`, backslash e drive letters nos campos relativos; ao ler arquivos, canonicalizar e confirmar que o resultado permanece dentro da pasta da ferramenta.

## 13. Estratégia de testes

- **Core (Rust):** testes unitários/integração por módulo, em diretórios temporários (`tempfile`), sem Tauri/rede. Inclui: validação de manifesto (feliz + cada regra de erro, incluindo `cli` sem `run` e `mcp` sem comando efetivo), descoberta com pastas válidas/inválidas/duplicadas, watcher com criação/alteração/remoção real, resolução de `argv[0]` (nome simples via `PATH`, relativo ao `cwd` no Windows com `.exe`/`.com` e no Linux com bit `x`, absoluto, escapes e arquivos não executáveis), execução com stdout/stderr/exit/stop de árvore, aprovação e invalidação por hash, migrações e retenção SQLite, merge JSONC preservando comentários/chaves, conflito e desativação segura, link/junction de skills, templates válidos e scaffold sem sobrescrita.
- **Frontend:** Vitest + Testing Library para busca/filtros, navegação por teclado do palette e filtros, montagem de argumentos, renderização de estados (vazio, erro, execução, aprovação) com API mockada; `svelte-check` e build de produção.
- **Integração:** `cargo check --workspace`, `npm run build`, `npm run tauri dev` com smoke manual roteirizado; `npm run tauri build` nos marcos. Verificação nativa Linux fica documentada como pendente neste host Windows.

## 14. Decisões e limites da v1

- Web/servidor fora do escopo; o core já está preparado (sem Tauri).
- Sem banco de ferramentas central: `tools/` é a fonte da verdade.
- Sem instalação automática de requisitos: `requirements` são exibidos como informação; a ferramenta é responsável por checar o que precisa ao rodar.
- Sem RPC host↔tela `app` na v1; iframe sandbox com recursos locais e rede condicionada à permissão.
- Integrações no escopo do workspace, sem alterar configs globais do usuário; sem cópia de skills (apenas link/junction).
- Aprovação por hash de manifesto, não "para sempre": qualquer alteração relevante no manifesto renova o consentimento.
- Sem verificação nativa de Linux neste host; código Linux implementado e revisto, build Linux a validar em ambiente próprio.
