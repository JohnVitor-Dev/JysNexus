#!/usr/bin/env python3
"""Valida as notas geradas pelos workers de capítulo do isidore-curator.

Verifica, para cada arquivo .md da pasta de notas:
- regras no formato "## R-NN — título" (ou declaração explícita de nenhuma regra);
- os seis campos obrigatórios por regra, não vazios:
  Regra, Quando usar, Quando não usar, Exemplo certo, Exemplo errado, Fonte;
- ausência de marcadores de placeholder (TODO, TBD, [preencher], <inserir>, XXX).

Conta regras por arquivo e no total. Retorna código 1 se alguma nota for inválida.
Apenas biblioteca padrão do Python 3, sem rede.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

RULE_HEADING_RE = re.compile(r"^##\s+R-(\d+)\s*(?:—|-|:)\s*(.+?)\s*$", re.MULTILINE)
H2_RE = re.compile(r"^##\s+", re.MULTILINE)

FIELD_PATTERNS = {
    "Regra": re.compile(r"^\s*[-*]\s+\*\*Regra:\*\*\s*(.*)$", re.IGNORECASE | re.MULTILINE),
    "Quando usar": re.compile(r"^\s*[-*]\s+\*\*Quando usar:\*\*\s*(.*)$", re.IGNORECASE | re.MULTILINE),
    "Quando não usar": re.compile(r"^\s*[-*]\s+\*\*Quando n(?:ã|a)o usar:\*\*\s*(.*)$", re.IGNORECASE | re.MULTILINE),
    "Exemplo certo": re.compile(r"^\s*[-*]\s+\*\*Exemplo certo:\*\*\s*(.*)$", re.IGNORECASE | re.MULTILINE),
    "Exemplo errado": re.compile(r"^\s*[-*]\s+\*\*Exemplo errado:\*\*\s*(.*)$", re.IGNORECASE | re.MULTILINE),
    "Fonte": re.compile(r"^\s*[-*]\s+\*\*Fonte:\*\*\s*(.*)$", re.IGNORECASE | re.MULTILINE),
}

PLACEHOLDER_RE = re.compile(
    r"\bTODO\b|\bTBD\b|\[preencher[^\]]*\]|<inserir[^>]*>|\bXXX\b",
    re.IGNORECASE,
)

NO_RULES_RE = re.compile(r"nenhuma regra aplic[aá]vel neste cap[ií]tulo\.?", re.IGNORECASE)


def split_rule_sections(text: str) -> list[tuple[str, str]]:
    headings = list(RULE_HEADING_RE.finditer(text))
    sections: list[tuple[str, str]] = []
    for index, match in enumerate(headings):
        start = match.end()
        next_h2 = H2_RE.search(text, start)
        next_rule = headings[index + 1].start() if index + 1 < len(headings) else -1
        end = len(text)
        if next_h2:
            end = next_h2.start()
        if next_rule != -1:
            end = min(end, next_rule)
        sections.append((f"R-{match.group(1)}", text[start:end]))
    return sections


def validate_file(path: Path) -> dict:
    errors: list[str] = []
    text = path.read_text(encoding="utf-8", errors="replace")
    sections = split_rule_sections(text)

    if not sections:
        if NO_RULES_RE.search(text):
            return {"file": path.name, "valid": True, "rules": 0, "errors": []}
        return {
            "file": path.name,
            "valid": False,
            "rules": 0,
            "errors": ["nenhuma regra '## R-NN — título' encontrada"],
        }

    valid_rules = 0
    for rule_id, body in sections:
        rule_errors: list[str] = []
        for field, pattern in FIELD_PATTERNS.items():
            match = pattern.search(body)
            if not match:
                rule_errors.append(f"{rule_id}: campo obrigatório ausente: {field}")
                continue
            value = match.group(1).strip()
            if not value:
                rule_errors.append(f"{rule_id}: campo vazio: {field}")
            elif PLACEHOLDER_RE.search(value):
                rule_errors.append(f"{rule_id}: placeholder em {field}")
        if not rule_errors:
            valid_rules += 1
        errors.extend(rule_errors)

    return {
        "file": path.name,
        "valid": not errors,
        "rules": valid_rules,
        "errors": errors,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Valida notas de capítulos do isidore-curator.")
    parser.add_argument("pasta", help="pasta de notas (com um .md por capítulo)")
    parser.add_argument("--json", action="store_true", help="imprime JSON")
    args = parser.parse_args(argv)

    folder = Path(args.pasta)
    if not folder.is_dir():
        print(f"erro: pasta não encontrada: {folder}", file=sys.stderr)
        return 1

    files = sorted(path for path in folder.glob("*.md") if path.is_file())
    if not files:
        print(f"erro: nenhum arquivo .md encontrado em: {folder}", file=sys.stderr)
        return 1

    results = [validate_file(path) for path in files]
    total_rules = sum(item["rules"] for item in results)
    all_valid = all(item["valid"] for item in results)
    payload = {
        "folder": str(folder.resolve()),
        "files": results,
        "total_rules": total_rules,
        "valid": all_valid,
    }

    if args.json:
        print(json.dumps(payload, ensure_ascii=False, indent=2))
    else:
        print(f"Pasta: {payload['folder']}")
        for item in results:
            status = "OK" if item["valid"] else "ERRO"
            print(f"  [{status}] {item['file']} — {item['rules']} regra(s)")
            for error in item["errors"]:
                print(f"      - {error}")
        print(f"Total de regras válidas: {total_rules}")
    return 0 if all_valid else 1


if __name__ == "__main__":
    raise SystemExit(main())
