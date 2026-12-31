#!/usr/bin/env python3
"""Servidor MCP stdio mínimo do JysNexus, sem dependências externas.

Implementa o subconjunto do protocolo MCP (JSON-RPC 2.0 sobre stdin/stdout, uma mensagem
por linha) necessário para handshake, listagem e chamada de ferramentas:

- initialize
- notifications/initialized
- ping
- tools/list
- tools/call (echo, soma)

Mensagens de log vão para stderr; stdout é reservado ao protocolo.
"""

from __future__ import annotations

import json
import sys
from typing import Any

SERVER_NAME = "exemplo-mcp"
SERVER_VERSION = "0.1.0"
DEFAULT_PROTOCOL_VERSION = "2025-06-18"

TOOLS: list[dict[str, Any]] = [
    {
        "name": "echo",
        "description": "Devolve o texto recebido, replicando o prefixo opcional.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "texto": {"type": "string", "description": "Texto a devolver."},
                "prefixo": {"type": "string", "description": "Prefixo opcional."},
            },
            "required": ["texto"],
            "additionalProperties": False,
        },
    },
    {
        "name": "soma",
        "description": "Soma dois números e devolve o resultado.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "a": {"type": "number", "description": "Primeiro número."},
                "b": {"type": "number", "description": "Segundo número."},
            },
            "required": ["a", "b"],
            "additionalProperties": False,
        },
    },
]


def log(message: str) -> None:
    print(f"[{SERVER_NAME}] {message}", file=sys.stderr, flush=True)


def send(message: dict[str, Any]) -> None:
    sys.stdout.write(json.dumps(message, ensure_ascii=False) + "\n")
    sys.stdout.flush()


def result_response(request_id: Any, result: dict[str, Any]) -> dict[str, Any]:
    return {"jsonrpc": "2.0", "id": request_id, "result": result}


def error_response(request_id: Any, code: int, message: str) -> dict[str, Any]:
    return {
        "jsonrpc": "2.0",
        "id": request_id,
        "error": {"code": code, "message": message},
    }


def tool_result(text: str, is_error: bool = False) -> dict[str, Any]:
    return {"content": [{"type": "text", "text": text}], "isError": is_error}


def call_tool(name: str, arguments: dict[str, Any]) -> dict[str, Any]:
    if name == "echo":
        texto = arguments.get("texto")
        if not isinstance(texto, str):
            return tool_result("argumento 'texto' (string) é obrigatório", is_error=True)
        prefixo = arguments.get("prefixo", "")
        if not isinstance(prefixo, str):
            return tool_result("argumento 'prefixo' deve ser string", is_error=True)
        return tool_result(f"{prefixo}{texto}")

    if name == "soma":
        a = arguments.get("a")
        b = arguments.get("b")
        if isinstance(a, bool) or isinstance(b, bool):
            return tool_result("argumentos 'a' e 'b' devem ser números", is_error=True)
        if not isinstance(a, (int, float)) or not isinstance(b, (int, float)):
            return tool_result("argumentos 'a' e 'b' (números) são obrigatórios", is_error=True)
        total = a + b
        if isinstance(total, float) and total.is_integer():
            total = int(total)
        return tool_result(str(total))

    return tool_result(f"ferramenta desconhecida: {name}", is_error=True)


def handle_request(message: dict[str, Any]) -> dict[str, Any] | None:
    method = message.get("method")
    request_id = message.get("id")
    params = message.get("params") or {}

    # Notificações não têm resposta.
    if request_id is None:
        if method == "notifications/initialized":
            log("cliente inicializado")
        return None

    if method == "initialize":
        requested = params.get("protocolVersion") if isinstance(params, dict) else None
        protocol = requested if isinstance(requested, str) and requested else DEFAULT_PROTOCOL_VERSION
        return result_response(
            request_id,
            {
                "protocolVersion": protocol,
                "capabilities": {"tools": {"listChanged": False}},
                "serverInfo": {"name": SERVER_NAME, "version": SERVER_VERSION},
            },
        )

    if method == "ping":
        return result_response(request_id, {})

    if method == "tools/list":
        return result_response(request_id, {"tools": TOOLS})

    if method == "tools/call":
        if not isinstance(params, dict):
            return error_response(request_id, -32602, "params inválidos")
        name = params.get("name")
        arguments = params.get("arguments") or {}
        if not isinstance(name, str) or not isinstance(arguments, dict):
            return error_response(request_id, -32602, "params inválidos")
        return result_response(request_id, call_tool(name, arguments))

    return error_response(request_id, -32601, f"método não suportado: {method}")


def main() -> int:
    log("servidor iniciado (stdio)")
    for raw_line in sys.stdin:
        line = raw_line.strip()
        if not line:
            continue
        try:
            message = json.loads(line)
        except json.JSONDecodeError as exc:
            send(error_response(None, -32700, f"JSON inválido: {exc}"))
            continue
        if not isinstance(message, dict):
            send(error_response(None, -32600, "requisição inválida"))
            continue
        try:
            response = handle_request(message)
        except Exception as exc:  # noqa: BLE001 - o servidor nunca deve cair por uma chamada
            log(f"erro ao tratar mensagem: {exc}")
            request_id = message.get("id")
            if request_id is not None:
                response = error_response(request_id, -32603, "erro interno")
            else:
                response = None
        if response is not None:
            send(response)
    log("stdin encerrado; servidor finalizado")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
