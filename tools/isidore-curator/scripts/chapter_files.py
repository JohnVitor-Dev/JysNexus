#!/usr/bin/env python3
"""Lista os arquivos de capítulo gerados pelo Scriptorium e separa os auxiliares.

A pasta de capítulos (<nome>_capitulos) contém um .md por item de nível 1 do
sumário, incluindo capa, copyright, sumário, índice, sobre o autor, contracapa,
prefácio etc. Este script classifica os arquivos pelo nome:

- chapters: capítulos que devem ser processados pelos workers;
- ignored: arquivos auxiliares (front/back matter), com o motivo.

Use --incluir/--excluir para sobrescrever a classificação padrão pelo nome do
arquivo. A classificação é um padrão determinístico: em caso de dúvida, confira
o sumário do livro.

Apenas biblioteca padrão do Python 3, sem rede.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import unicodedata
from pathlib import Path

AUXILIARY_TOKENS = (
    "title-page",
    "capa",
    "copyright",
    "direitos-autorais",
    "contents",
    "table-of-contents",
    "sumario",
    "index",
    "indice",
    "indice-remissivo",
    "preface",
    "prefacio",
    "foreword",
    "apresentacao",
    "about-the-author",
    "sobre-o-autor",
    "back-cover",
    "contracapa",
    "dedication",
    "dedicatoria",
    "acknowledgments",
    "acknowledgements",
    "agradecimentos",
    "epigraph",
    "epigrafe",
    "bibliography",
    "bibliografia",
    "references",
    "referencias",
    "glossary",
    "glossario",
    "summary-of",
    "resumo-de",
    "appendix",
    "apendice",
    "errata",
    "lista-de-figuras",
    "lista-de-tabelas",
)


def normalize(text: str) -> str:
    decomposed = unicodedata.normalize("NFKD", text)
    without_accents = "".join(ch for ch in decomposed if not unicodedata.combining(ch))
    return without_accents.lower()


def title_part(stem: str) -> str:
    """Remove o prefixo de ordem NN- gerado pelo Scriptorium, se houver."""
    return re.sub(r"^\d{2,}-", "", stem, count=1)


def auxiliary_reason(stem: str) -> str | None:
    normalized = normalize(title_part(stem))
    for token in AUXILIARY_TOKENS:
        if normalized == token or normalized.startswith(token + "-"):
            return f"arquivo auxiliar: '{token}' não é capítulo"
    return None


def classify(folder: Path, include: set[str], exclude: set[str]) -> dict:
    if not folder.is_dir():
        raise ValueError(f"pasta não encontrada: {folder}")
    files = sorted(path for path in folder.glob("*.md") if path.is_file())
    if not files:
        raise ValueError(f"nenhum arquivo .md encontrado em: {folder}")

    chapters: list[dict] = []
    ignored: list[dict] = []
    for path in files:
        stem = path.stem
        if stem in include:
            chapters.append({"file": path.name, "path": str(path.resolve()), "reason": "incluído manualmente"})
            continue
        if stem in exclude:
            ignored.append({"file": path.name, "path": str(path.resolve()), "reason": "excluído manualmente"})
            continue
        reason = auxiliary_reason(stem)
        if reason:
            ignored.append({"file": path.name, "path": str(path.resolve()), "reason": reason})
        else:
            chapters.append({"file": path.name, "path": str(path.resolve()), "reason": "capítulo"})

    return {
        "folder": str(folder.resolve()),
        "total": len(files),
        "chapters": chapters,
        "ignored": ignored,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Lista capítulos .md e separa arquivos auxiliares do Scriptorium."
    )
    parser.add_argument("pasta", help="pasta <nome>_capitulos (ou pasta com capítulos em .md)")
    parser.add_argument("--incluir", action="append", default=[], metavar="NOME_SEM_EXT",
                        help="força um arquivo a ser tratado como capítulo (nome sem .md)")
    parser.add_argument("--excluir", action="append", default=[], metavar="NOME_SEM_EXT",
                        help="força um arquivo a ser ignorado (nome sem .md)")
    parser.add_argument("--json", action="store_true", help="imprime JSON")
    args = parser.parse_args(argv)

    try:
        result = classify(Path(args.pasta), set(args.incluir), set(args.excluir))
    except ValueError as exc:
        print(f"erro: {exc}", file=sys.stderr)
        return 1

    if args.json:
        print(json.dumps(result, ensure_ascii=False, indent=2))
        return 0

    print(f"Pasta: {result['folder']}")
    print(f"Capítulos ({len(result['chapters'])}):")
    for item in result["chapters"]:
        print(f"  - {item['file']}")
    print(f"Ignorados ({len(result['ignored'])}):")
    for item in result["ignored"]:
        print(f"  - {item['file']} ({item['reason']})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
