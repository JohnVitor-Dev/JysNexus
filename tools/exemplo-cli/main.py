#!/usr/bin/env python3
"""Exemplo CLI do JysNexus: imprime uma saudação configurável."""

from __future__ import annotations

import argparse
import sys


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        prog="exemplo-cli",
        description="Saudação por linha de comando (exemplo de ferramenta CLI do JysNexus).",
    )
    parser.add_argument("--nome", default="mundo", help="Nome a cumprimentar (padrão: mundo).")
    parser.add_argument(
        "--maiusculas",
        action="store_true",
        help="Exibe a saudação em maiúsculas.",
    )
    parser.add_argument(
        "--vezes",
        type=int,
        default=1,
        help="Quantas vezes repetir a saudação (padrão: 1).",
    )
    return parser.parse_args(argv)


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    if args.vezes < 1:
        print("erro: --vezes deve ser um inteiro maior ou igual a 1", file=sys.stderr)
        return 2

    mensagem = f"Olá, {args.nome}!"
    if args.maiusculas:
        mensagem = mensagem.upper()

    for _ in range(args.vezes):
        print(mensagem)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
