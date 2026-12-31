# Exemplo MCP

Ferramenta de demonstração da interface `mcp`: um servidor MCP (Model Context Protocol)
mínimo, escrito em Python usando apenas a biblioteca padrão, com transporte stdio e uma
mensagem JSON-RPC 2.0 por linha.

## Ferramentas expostas

| Nome | Argumentos | Resultado |
| --- | --- | --- |
| `echo` | `texto` (string), `prefixo` (string, opcional) | `prefixo + texto`. |
| `soma` | `a` (número), `b` (número) | Soma dos dois números. |

## Métodos suportados

- `initialize` — handshake; devolve `protocolVersion`, `capabilities.tools` e `serverInfo`.
- `notifications/initialized` — notificação, sem resposta.
- `ping` — devolve `{}`.
- `tools/list` — lista as ferramentas com `inputSchema` JSON Schema.
- `tools/call` — executa `echo` ou `soma`.

Erros de protocolo usam os códigos JSON-RPC padrão (`-32700`, `-32600`, `-32601`,
`-32602`, `-32603`). Erros de ferramenta voltam como `result` com `isError: true`.

## Uso no JysNexus

A ferramenta não tem botão **Executar**: o comando é declarado em
`commands.<so>.mcp` e só a ativação MCP está disponível. Ao ativar para OpenCode ou
Copilot, o JysNexus resolve `argv[0]` e `cwd` para caminhos absolutos e grava a entrada
`jysnexus-exemplo-mcp` na configuração do agente sem apagar o que já existe.

## Teste manual

```bash
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"soma","arguments":{"a":2,"b":3}}}' | python server.py
```

## Permissões

Nenhuma. O servidor não acessa rede, arquivos nem variáveis de ambiente.

## Requisitos

Python 3.11+ (informativo; o JysNexus não instala dependências na v1).
