# Manifesto `jys.json` — esquema v1

Cada pasta diretamente dentro de `tools/` é uma ferramenta independente e precisa de um arquivo `jys.json` na raiz. O contrato legível por máquina está em [`jys.schema.json`](jys.schema.json) (JSON Schema Draft 2020-12). Este documento explica a semântica e as regras que o JSON Schema sozinho não consegue expressar; em caso de divergência, o validador do core e os testes são a referência de execução, e ambos devem ser atualizados junto com este contrato.

- `schemaVersion` atual: **1**.
- Codificação: UTF-8, limite de 256 KiB.
- Campos desconhecidos são **erro** (pegam erros de digitação cedo). Novos campos exigem atualização do schema.
- Todos os campos de topo listados abaixo são obrigatórios, mesmo quando vazios (`requirements: []`, `commands: {}`, `permissions: []`).
- O `id` precisa ser igual ao nome da pasta. Ex.: `tools/meu-leitor/jys.json` → `"id": "meu-leitor"`.
- Caminhos relativos usam `/`, não começam com `/`, não contêm `\`, `:` nem segmentos `.` ou `..`. O core canonicaliza e confirma que o caminho final permanece dentro da pasta da ferramenta.

## Exemplo completo

`tools/meu-leitor/jys.json`:

```json
{
  "schemaVersion": 1,
  "id": "meu-leitor",
  "name": "Meu Leitor",
  "description": "Lê textos e devolve um resumo simples.",
  "version": "0.1.0",
  "category": "produtividade",
  "users": ["human", "agent"],
  "requirements": ["Python 3.11+"],
  "commands": {
    "windows": { "run": ["python", "main.py"], "cwd": "." },
    "linux": { "run": ["python3", "main.py"], "cwd": "." }
  },
  "permissions": ["filesystem:read"],
  "interfaces": {
    "cli": {
      "args": [
        {
          "name": "texto",
          "flag": "--texto",
          "kind": "string",
          "required": true,
          "description": "Texto a resumir."
        },
        {
          "name": "maiusculas",
          "flag": "--maiusculas",
          "kind": "boolean",
          "default": false,
          "description": "Converte a saída para maiúsculas."
        }
      ]
    },
    "mcp": { "transport": "stdio" },
    "app": { "entry": "ui/index.html", "title": "Leitor" },
    "skill": { "entry": "SKILL.md" }
  }
}
```

## Campos de topo

| Campo | Tipo | Obrigatório | Regras |
| --- | --- | --- | --- |
| `schemaVersion` | inteiro | sim | Deve ser `1`. |
| `id` | string | sim | kebab-case (`^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$`), 2–48 caracteres; igual ao nome da pasta; único no workspace. |
| `name` | string | sim | 1–80 caracteres. |
| `description` | string | sim | 1–280 caracteres; aparece no card e na busca. |
| `version` | string | sim | SemVer 2.0.0 (`MAJOR.MINOR.PATCH`, pré-release/build opcionais). |
| `category` | string | sim | Mesmo padrão de `id` (kebab-case), 2–48 caracteres. Ex.: `produtividade`, `exemplos`, `automacao`. |
| `users` | string[] | sim | 1 ou 2 itens únicos de `human`, `agent`. |
| `requirements` | string[] | sim | Até 20 strings únicas de 1–120 caracteres; informativo na v1 (não instala nem bloqueia). |
| `commands` | objeto | sim | Mapa `windows` / `linux`; pode ser `{}`. Ver abaixo. |
| `permissions` | string[] | sim | Até 12 itens únicos do enum de permissões. Pode ser `[]`. |
| `interfaces` | objeto | sim | Pelo menos uma chave entre `app`, `cli`, `mcp`, `skill`; chaves desconhecidas são erro. |

### `commands`

```json
"commands": {
  "windows": {
    "run": ["python", "main.py"],
    "mcp": ["python", "server.py"],
    "cwd": "."
  },
  "linux": {
    "run": ["python3", "main.py"],
    "cwd": "."
  }
}
```

- Chaves permitidas: `windows`, `linux`.
- Cada SO aceita `run`, `mcp` e `cwd`; exige ao menos `run` ou `mcp`.
- `run`: `argv` (1–64 strings de 1–1024 caracteres), executado **sem shell**. É o comando base para executar a ferramenta e para a interface `cli` (os argumentos do formulário são anexados ao final).
- `mcp`: `argv` opcional para o servidor MCP stdio. Se ausente, a ativação MCP usa `run`.
- `cwd`: caminho relativo (ou `"."`) dentro da pasta da ferramenta; padrão `"."`. É o diretório de trabalho e a base para resolver `argv[0]` relativo.
- Se o SO atual não tem o comando necessário, a ferramenta continua válida e listada, mas executar/ativar MCP fica desabilitado com a explicação "sem comando para este sistema operacional" (warning `unsupported_os`).
- Ferramenta só com `mcp` (sem `run`) não tem botão Executar; só ativação MCP.
- Ferramentas só de `skill` ou `app` podem ter `commands: {}`.
- Interface `cli` exige ao menos um `commands.<so>.run` em `windows` ou `linux`; ter somente `mcp` não satisfaz a interface CLI (erro `missing_command`).
- Interface `mcp` exige ao menos um comando MCP efetivo em `windows` ou `linux` (`commands.<so>.mcp`, ou `run` quando `mcp` não existe); sem nenhum, erro `missing_command`.

#### Resolução de `argv[0]` (execução e MCP)

O core resolve `argv[0]` antes de executar ou de gravar config de MCP (detalhes normativos em `docs/arquitetura.md` §5.1.1):

- **Nome simples** (`python`, `node`): buscado somente no `PATH` herdado, nunca no `cwd`. No Windows valem apenas extensões nativas `.exe`/`.com` (via `PATHEXT`; `.bat`/`.cmd` são rejeitados para não invocar shell). No Linux o arquivo precisa ser regular e ter bit de execução.
- **Caminho relativo** (`bin/app`, `./app`, `bin/app.exe`): resolvido contra o `cwd` resolvido (`cwd.join(argv[0])`), canonicalizado e confinado à pasta da ferramenta. No Windows, `bin/app` tenta `bin/app.exe` e depois `bin/app.com`; no Linux, usa o arquivo exato `bin/app` (com bit `x`). Ex.: `cwd: "."` + `argv[0]: "bin/app"` → `<tool>/bin/app.exe` no Windows e `<tool>/bin/app` no Linux. Com `cwd: "dist"`, `argv[0]: "bin/app"` → `<tool>/dist/bin/app[.exe]`.
- **Caminho absoluto**: usado como está, com as mesmas verificações de executabilidade do SO.
- O caminho absoluto resolvido substitui `argv[0]` no spawn e é o `command` gravado na ativação MCP; o `cwd` gravado também é absoluto. Falhas retornam `CwdInvalid`, `ProgramNotFound`, `ProgramNotExecutable` ou `ProgramEscapesTool` antes de qualquer efeito colateral.

### `permissions`

Valores aceitos:

| Permissão | Significado |
| --- | --- |
| `filesystem:read` | Lê arquivos do projeto/usuário. |
| `filesystem:write` | Cria, altera ou remove arquivos. |
| `network` | Acessa a rede. Em telas `app`, libera `connect-src`; sem ela, a CSP bloqueia rede. |
| `process:spawn` | Inicia processos filhos. |
| `environment:read` | Lê variáveis de ambiente (que podem conter segredos). |
| `clipboard` | Lê ou escreve a área de transferência. |

As permissões são exibidas no detalhe e no diálogo de confirmação. Na v1, para comandos CLI/MCP são declarativas (não há sandbox de SO); para telas `app`, `network` é aplicada pela CSP do protocolo `jys-app`.

### `interfaces`

Pelo menos uma interface é obrigatória. Todas são opcionais individualmente e podem coexistir.

#### `app` — tela própria

```json
"app": { "entry": "ui/index.html", "title": "Meu Painel" }
```

- `entry` (obrigatório): HTML relativo à pasta da ferramenta.
- `title` (opcional): título curto da aba (1–60 caracteres); padrão é o nome da ferramenta.
- A tela é servida em iframe sandbox (`allow-scripts`, sem same-origin) pelo protocolo `jys-app://` da casca Tauri. Recursos locais relativos ao HTML funcionam; não há acesso ao contexto Tauri.
- `entry` inexistente gera warning `missing_app_entry`; a aba é desabilitada com a explicação.

#### `cli` — comando com argumentos

```json
"cli": {
  "args": [
    { "name": "texto", "flag": "--texto", "kind": "string", "required": true, "description": "Texto de entrada." },
    { "name": "n", "flag": "-n", "kind": "boolean", "default": false }
  ]
}
```

Cada argumento:

| Campo | Regras |
| --- | --- |
| `name` | Obrigatório; `^[A-Za-z_][A-Za-z0-9_-]*$`, 1–32 caracteres; único na lista. |
| `flag` | Opcional; `^--?[A-Za-z][A-Za-z0-9-]*$`; única na lista. |
| `kind` | `string` (padrão) ou `boolean`. |
| `required` | Booleano, padrão `false`. |
| `default` | Opcional; string se `kind=string`, booleano se `kind=boolean`. Proibido junto com `required=true`. |
| `description` | Opcional; 1–160 caracteres; vira label/ajuda no formulário. |

Montagem do `argv` final (feita pelo core, nunca pela UI):

- Argumento com `flag` e `kind=string`: se informado (ou com `default`), anexa `[flag, valor]`; se vazio e não obrigatório, omite.
- Argumento com `flag` e `kind=boolean`: anexa `[flag]` somente quando verdadeiro.
- Argumento sem `flag` (posicional): anexa apenas o valor, na ordem de declaração, quando informado (ou com `default`). Posicional booleano é inválido (erro `invalid_cli_arg`).
- Valores são sempre tokens únicos; nada é interpretado por shell.
- Requer `commands.<so>.run` para o SO atual (ausência em um SO gera warning `unsupported_os`; ausência de `run` em todos os SOs é erro `missing_command`).

#### `mcp` — servidor MCP (stdio)

```json
"mcp": { "transport": "stdio" }
```

- `transport` deve ser `"stdio"` na v1.
- O comando é `commands.<so>.mcp` (ou `run`, se `mcp` não existir), executado com `cwd` resolvido para a pasta da ferramenta. Sem nenhum comando MCP efetivo em `windows`/`linux`, o manifesto é inválido (`missing_command`).
- A ativação para agentes é descrita em `docs/arquitetura.md` §8.

#### `skill` — pasta com `SKILL.md`

```json
"skill": { "entry": "SKILL.md" }
```

- `entry` (obrigatório): caminho do arquivo de skill dentro da pasta da ferramenta.
- A ativação cria um link/junction da pasta da ferramenta para o diretório de skills do agente; o nome do link é o `id`.
- `entry` inexistente gera warning `missing_skill_entry` e desabilita a ativação de skill.
- Espera-se frontmatter YAML com `name` (igual ao `id`) e `description`; a v1 não valida o frontmatter como erro de manifesto, apenas documenta e usa o modelo correto nos templates.

## Regras cruzadas e warnings

Erros (manifesto inválido; a ferramenta não entra no catálogo executável e aparece em "Problemas"):

| Código | Quando |
| --- | --- |
| `missing_manifest` | Pasta em `tools/` sem `jys.json`. |
| `read_error` / `manifest_too_large` | Falha ao ler ou arquivo acima de 256 KiB. |
| `invalid_json` | JSON sintaticamente inválido. |
| `schema_error` | Campo ausente, tipo errado, valor fora do enum/padrão/limite ou campo desconhecido (com caminho JSON). |
| `unsupported_schema_version` | `schemaVersion` diferente de 1. |
| `id_mismatch` | `id` difere do nome da pasta. |
| `duplicate_id` | Mais de uma pasta com o mesmo `id` (todas são invalidadas). |
| `invalid_path` | Caminho relativo inválido ou que escapa da pasta. |
| `invalid_cli_arg` | Nome/flag duplicado, `required` + `default`, `default` incompatível com `kind`, posicional booleano. |
| `missing_command` | Interface `cli` sem nenhum `commands.<so>.run` em `windows`/`linux` (mesmo que haja `mcp`), ou interface `mcp` sem nenhum comando MCP efetivo (`mcp` ou `run`) em `windows`/`linux`. |

Warnings (ferramenta válida, com aviso visível):

| Código | Quando |
| --- | --- |
| `missing_docs` | Sem `README.md` e sem `SKILL.md`. |
| `missing_app_entry` | `interfaces.app.entry` não existe. |
| `missing_skill_entry` | `interfaces.skill.entry` não existe. |
| `unsupported_os` | Falta comando para o SO atual na interface executável/MCP. |
| `invalid_skill_frontmatter` | `SKILL.md` sem frontmatter `name`/`description` reconhecível (informativo). |

## Versionamento do esquema

- `schemaVersion` é um inteiro monotônico. A v1 só aceita `1`.
- Mudanças compatíveis (ex.: novo valor opcional em enum, novo campo opcional) ainda exigem atualizar `jys.schema.json`, este documento, o validador, os testes e os templates na mesma entrega.
- Mudanças incompatíveis (remover/renomear campo, mudar significado) exigem `schemaVersion: 2` e um plano de migração/aviso para manifestos v1. O app nunca deve tratar um manifesto de versão futura como v1 silenciosamente: reporta `unsupported_schema_version`.
