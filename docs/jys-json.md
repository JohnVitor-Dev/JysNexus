# Ficha `jys.json` — esquema v2

O JysNexus é apenas um catálogo: o arquivo `jys.json` é uma **ficha informativa opcional** que descreve a ferramenta e, se o autor quiser, declara atalhos para abrir, rodar ou instalar.

- **O arquivo `jys.json` não é obrigatório.** Uma pasta sem `jys.json` pode ser adicionada ao catálogo normalmente (incluindo via importação em lote ou instalação pelo Catálogo Oficial) — nesse caso o Nexus guarda a ficha fora da pasta da ferramenta (`<data_dir>/catalog.json`), sem nunca criar ou exigir arquivos dentro dela.
- **A ferramenta pode ficar em qualquer pasta do computador** (dentro ou fora de `tools/`). Pastas com `jys.json` também são auto-descobertas em `<workspace>/tools/` (1 ou 2 níveis, como `tools/<id>/jys.json` ou `tools/<categoria>/<id>/jys.json`, origem `workspace`) e em subpastas diretas das pastas vigiadas configuradas em `watchedFolders` (origem `watched`). Subpastas sem `jys.json` nessas raízes são ignoradas sem gerar erro.
- **Catálogo Oficial (`tools/catalog.json`):** cada entrada do índice oficial reutiliza exatamente este mesmo formato de ficha (`ToolCard` v2) dentro do campo `card`.
- **Apenas `id`, `name` e `type` são obrigatórios.** Todos os demais campos são opcionais.
- **Campos desconhecidos são permitidos** e não invalidam a ficha, pois o Nexus nunca dita como uma ferramenta funciona.
- Codificação: UTF-8, limite de 256 KiB.
- O contrato legível por máquina está em [`jys.schema.json`](jys.schema.json) (JSON Schema Draft 2020-12).

## Exemplo mínimo válido

```json
{
  "id": "minha-ferramenta",
  "name": "Minha Ferramenta",
  "type": "cli"
}
```

## Exemplo completo

```json
{
  "schemaVersion": 2,
  "id": "meu-leitor",
  "name": "Meu Leitor",
  "type": "cli",
  "description": "Lê textos locais e gera um resumo rápido no terminal.",
  "version": "0.2.0",
  "status": "ready",
  "tags": ["python", "resumo", "texto", "produtividade"],
  "users": ["human", "agent"],
  "link": "https://github.com/usuario/meu-leitor",
  "notes": "Requer Python 3.11+. Aceita `--texto` e `--maiusculas`.",
  "actions": {
    "open": {
      "label": "Abrir pasta de exemplos",
      "path": "exemplos"
    },
    "run": {
      "label": "Rodar resumo",
      "command": ["python", "main.py"],
      "cwd": "."
    },
    "install": {
      "label": "Instalar dependências",
      "instructions": "Instale os pacotes Python com `pip install -r requirements.txt`.",
      "command": ["pip", "install", "-r", "requirements.txt"]
    }
  }
}
```

## Campos da ficha

| Campo | Tipo | Obrigatório | Regras / Descrição |
| --- | --- | --- | --- |
| `id` | `string` | **sim** | Identificador único no catálogo em kebab-case (`^[a-z0-9]+(?:-[a-z0-9]+)*$`), 2–64 caracteres. Não precisa ser igual ao nome da pasta. |
| `name` | `string` | **sim** | Nome de exibição, 1–100 caracteres. |
| `type` | `string` | **sim** | Tipo principal: `"app"`, `"cli"`, `"mcp"`, `"skill"` ou `"other"`. |
| `schemaVersion` | `integer` | não | Versão do esquema; padrão `2` quando omitido. Fichas legadas com `schemaVersion: 1` são lidas com compatibilidade e aviso `legacy_schema_v1`. |
| `description` | `string` | não | Descrição curta exibida no card e na busca (até 500 caracteres). |
| `version` | `string` | não | Texto livre de versão (ex.: `"0.1.0"`, `"2026.1"`, `"beta"`), até 64 caracteres. |
| `status` | `string` | não | `"idea"`, `"development"`, `"ready"` ou `"archived"`. Padrão: `"development"`. |
| `category` | `string` | não | **Legado/depreciado.** Aceito para compatibilidade (até 64 caracteres) e incorporado automaticamente em `tags` na leitura, sem modificar o `jys.json` da ferramenta. Prefira usar `tags`. |
| `tags` | `string[]` | não | Lista livre de tags (até 32 itens, cada um até 32 caracteres). |
| `users` | `string[]` | não | Quem usa a ferramenta: subconjunto único de `["human", "agent"]`. |
| `link` | `string` | não | Link externo ou URL de repositório (até 512 caracteres). |
| `notes` | `string` | não | Notas livres em Markdown (até 64 KiB). |
| `actions` | `object` | não | Ações opcionais que o Nexus oferece como botões/painéis. Sem ação declarada, o botão não aparece. |

## Ações opcionais (`actions`)

Todas as chaves dentro de `actions` são opcionais e independentes do `type`.

### `actions.open` — abrir programa, arquivo, pasta ou URL

```json
"open": {
  "label": "Abrir aplicativo",
  "path": "ui/index.html"
}
```

ou executando um programa:

```json
"open": {
  "label": "Abrir GUI",
  "command": ["meu-app.exe"],
  "cwd": "."
}
```

- `label` (opcional): texto do botão (padrão: `"Abrir"`).
- `path` (opcional): caminho relativo à pasta da ferramenta, caminho absoluto ou URL `http`/`https`, aberto via aplicativo padrão do sistema.
- `command` (opcional): `argv` (`string[]`, 1–64 itens), executado diretamente sem shell após confirmação simples.
- `cwd` (opcional): diretório de trabalho para `command` (padrão: pasta da ferramenta).
- Requer `path` ou `command`.

### `actions.run` — rodar comando de CLI

```json
"run": {
  "label": "Rodar saudação",
  "command": ["python", "main.py", "--nome", "mundo"],
  "cwd": "."
}
```

- `label` (opcional): texto do botão (padrão: `"Rodar"`).
- `command` (obrigatório quando `run` está presente): `argv` (`string[]`, 1–64 itens), executado diretamente sem shell após confirmação simples mostrando executável, argumentos e diretório. Na confirmação na UI, os argumentos após `argv[0]` podem ser ajustados pontualmente (`argsOverride`), mantendo o executável (`argv[0]`) e o `cwd` originais (limite total de 1–64 tokens).
- `cwd` (opcional): diretório de trabalho (padrão: pasta da ferramenta).

### `actions.install` — instruções e/ou comando de instalação

```json
"install": {
  "label": "Instalar dependências",
  "instructions": "Requer Node 20+.\n\n```bash\nnpm install\n```",
  "command": ["npm", "install"],
  "cwd": "."
}
```

- `label` (opcional): texto do botão (padrão: `"Instalar"`).
- `instructions` (opcional): passos em Markdown exibidos ao usuário.
- `command` (opcional): `argv` (`string[]`) executado após confirmação simples.
- `cwd` (opcional): diretório de trabalho para `command` (padrão: pasta da ferramenta).
- Requer `instructions` ou `command`.

### `actions.mcp` — configuração e instruções de MCP

```json
"mcp": {
  "serverName": "meu-mcp",
  "instructions": "Adicione este servidor ao OpenCode, GitHub Copilot ou Cursor.",
  "config": {
    "command": "python",
    "args": ["server.py"]
  }
}
```

- `serverName` (opcional): nome da chave no arquivo de config do agente (padrão: `id` da ferramenta).
- `instructions` (opcional): instruções em Markdown.
- `config` (opcional): objeto JSON com o trecho de configuração do servidor MCP. O Nexus exibe para cópia e oferece aplicar nos arquivos dos agentes suportados — **OpenCode** (`.opencode/opencode.json[c]` → `mcp.servers.<key>`), **GitHub Copilot** (`.mcp.json` → `mcpServers.<key>`) e **Cursor** (`.cursor/mcp.json` → `mcpServers.<key>`) — sempre com confirmação explícita e merge seguro preservando comentários e chaves existentes. Para **Claude Code** e **Agentes (`.agents`)**, a ação MCP fica indisponível para evitar conflitos sobre `.mcp.json`.
- Requer `config` ou `instructions`.

### `actions.skill` — skill para agentes

```json
"skill": {
  "entry": "SKILL.md",
  "instructions": "Instale como link ou copie para a pasta de skills do agente."
}
```

- `entry` (opcional): arquivo principal da skill (padrão: `"SKILL.md"` se existir na pasta).
- `instructions` (opcional): instruções em Markdown.
- O Nexus oferece **instalar (link/junction)** ou **copiar** para a pasta de skills dos 5 agentes (**OpenCode** em `.opencode/skills/<id>`, **GitHub Copilot** em `.github/skills/<id>`, **Cursor** em `.cursor/skills/<id>`, **Claude Code** em `.claude/skills/<id>` e **Agentes (`.agents`)** em `.agents/skills/<id>`) ou para outra pasta escolhida, sempre com confirmação e sem sobrescrever nada existente.

## Problemas e avisos

Erros (impedem o uso da ficha até correção; nunca derrubam o app):

| Código | Quando |
| --- | --- |
| `read_error` / `manifest_too_large` | Falha ao ler `jys.json` ou arquivo acima de 256 KiB. |
| `invalid_json` | JSON sintaticamente inválido. |
| `schema_error` | Falta `id`, `name` ou `type`, ou tipo/valor inválido em algum campo conhecido. |
| `duplicate_id` | Mais de uma ferramenta no catálogo com o mesmo `id`. |

Avisos (ferramenta continua no catálogo, com alerta visível):

| Código | Quando |
| --- | --- |
| `missing_path` | A pasta cadastrada para a ferramenta não foi encontrada no disco (a tela **Problemas** oferece `Relocalizar pasta…` e `Remover do catálogo`). |
| `legacy_schema_v1` | Ficha ainda usa `schemaVersion: 1` (lida automaticamente em modo de compatibilidade). |
| `missing_manifest` | Ferramenta cadastrada como interna cujo `jys.json` foi removido da pasta. |

Na tela **Problemas**, erros e avisos de leitura/ficha (`read_error`, `invalid_json`, `schema_error`, `legacy_schema_v1`, `missing_manifest`, `duplicate_id`) também oferecem atalho direto para **Abrir pasta** e **Ver ferramenta** quando disponível.
