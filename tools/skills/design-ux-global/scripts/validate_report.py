#!/usr/bin/env python3
"""Validador determinístico do relatório do modo AUDITAR da skill design-ux-global.

O formato de achados com severidade vale apenas para auditoria (ou para a etapa
de auditoria de um redesenho); não valida as saídas dos modos criar/redesenhar.

Verifica:
- Seções obrigatórias: Contexto avaliado, Achados, Tensões avaliadas, Lacunas e limitações
- Campos obrigatórios por achado (### ACH-XX): Severidade, Regra/Fonte, Evidência, Recomendação
- Severidades permitidas: Crítica, Alta, Média, Baixa, Informativa
- Ausência de marcadores de placeholder (TODO, TBD, [preencher], <inserir>, XXX)

Apenas biblioteca padrão do Python 3, sem rede.
"""

from __future__ import annotations

import argparse
import json
import re
import sys

REQUIRED_SECTIONS = [
    ("contexto", re.compile(r"^##\s+Contexto avaliado\b", re.IGNORECASE | re.MULTILINE)),
    ("achados", re.compile(r"^##\s+Achados\b", re.IGNORECASE | re.MULTILINE)),
    ("tensoes", re.compile(r"^##\s+Tens(?:ões|oes) avaliadas\b", re.IGNORECASE | re.MULTILINE)),
    ("lacunas", re.compile(r"^##\s+Lacunas e limita(?:ções|coes)\b", re.IGNORECASE | re.MULTILINE)),
]

FINDING_HEADER_RE = re.compile(r"^###\s+(ACH-\d+)\b", re.MULTILINE)
VALID_SEVERITIES = {"crítica", "critica", "alta", "média", "media", "baixa", "informativa"}

FIELD_PATTERNS = {
    "severidade": re.compile(r"^\s*[-*]\s+\*\*Severidade:\*\*\s*(.+)$", re.IGNORECASE | re.MULTILINE),
    "regra_fonte": re.compile(r"^\s*[-*]\s+\*\*Regra/Fonte:\*\*\s*(.+)$", re.IGNORECASE | re.MULTILINE),
    "evidencia": re.compile(r"^\s*[-*]\s+\*\*Evid(?:ê|e)ncia:\*\*\s*(.+)$", re.IGNORECASE | re.MULTILINE),
    "recomendacao": re.compile(r"^\s*[-*]\s+\*\*Recomenda(?:çã|ca)o:\*\*\s*(.+)$", re.IGNORECASE | re.MULTILINE),
}

PLACEHOLDER_PATTERNS = [
    re.compile(r"\bTODO\b"),
    re.compile(r"\bTBD\b"),
    re.compile(r"\[preencher[^\]]*\]", re.IGNORECASE),
    re.compile(r"<inserir[^>]*>", re.IGNORECASE),
    re.compile(r"\bXXX\b"),
]


def extract_section(text: str, start_match: re.Match[str]) -> str:
    start = start_match.end()
    next_heading = re.search(r"^##\s+", text[start:], re.MULTILINE)
    if next_heading:
        return text[start : start + next_heading.start()].strip()
    return text[start:].strip()


def validate_report(text: str) -> dict:
    errors: list[str] = []
    warnings: list[str] = []
    findings_checked = 0

    if not text.strip():
        return {
            "valid": False,
            "errors": ["Relatório vazio."],
            "warnings": [],
            "findings_count": 0,
        }

    section_bodies: dict[str, str] = {}
    for key, pattern in REQUIRED_SECTIONS:
        match = pattern.search(text)
        if not match:
            errors.append(f"Seção obrigatória ausente: '{key}'.")
        else:
            body = extract_section(text, match)
            if not body:
                errors.append(f"Seção obrigatória vazia: '{key}'.")
            section_bodies[key] = body

    achados_body = section_bodies.get("achados", "")
    if achados_body:
        matches = list(FINDING_HEADER_RE.finditer(achados_body))
        if not matches:
            if not re.search(r"nenhum achado", achados_body, re.IGNORECASE):
                errors.append(
                    "Seção 'Achados' deve conter itens '### ACH-XX' ou declarar explicitamente 'Nenhum achado'."
                )
        else:
            seen_ids: set[str] = set()
            for idx, m in enumerate(matches):
                finding_id = m.group(1)
                findings_checked += 1
                if finding_id in seen_ids:
                    errors.append(f"ID de achado duplicado: {finding_id}.")
                seen_ids.add(finding_id)

                block_start = m.end()
                block_end = matches[idx + 1].start() if idx + 1 < len(matches) else len(achados_body)
                block = achados_body[block_start:block_end]

                for field_name, field_re in FIELD_PATTERNS.items():
                    fm = field_re.search(block)
                    if not fm or not fm.group(1).strip():
                        errors.append(f"{finding_id}: campo obrigatório ausente ou vazio '{field_name}'.")
                    elif field_name == "severidade":
                        sev_raw = fm.group(1).strip().lower()
                        if sev_raw not in VALID_SEVERITIES:
                            errors.append(
                                f"{finding_id}: severidade inválida '{fm.group(1).strip()}'. "
                                "Use: Crítica, Alta, Média, Baixa ou Informativa."
                            )

    for ph_re in PLACEHOLDER_PATTERNS:
        pm = ph_re.search(text)
        if pm:
            errors.append(f"Placeholder encontrado no relatório: '{pm.group(0)}'.")

    return {
        "valid": len(errors) == 0,
        "errors": errors,
        "warnings": warnings,
        "findings_count": findings_checked,
    }


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Valida o formato Markdown do relatório de auditoria (modo auditar) da skill design-ux-global."
    )
    parser.add_argument("path", nargs="?", help="Caminho do arquivo Markdown a validar.")
    parser.add_argument("--stdin", action="store_true", help="Lê o relatório a partir de stdin.")
    parser.add_argument("--json", action="store_true", help="Emite resultado em JSON.")
    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)

    if args.stdin and args.path:
        print("Erro: use um arquivo ou --stdin, não ambos.", file=sys.stderr)
        return 2
    if not args.stdin and not args.path:
        print("Erro: informe o caminho do arquivo ou --stdin.", file=sys.stderr)
        return 2

    try:
        content = sys.stdin.read() if args.stdin else open(args.path, "r", encoding="utf-8").read()
    except OSError as exc:
        print(f"Erro ao ler relatório: {exc}", file=sys.stderr)
        return 2

    result = validate_report(content)
    if args.json:
        print(json.dumps(result, ensure_ascii=False, indent=2))
    else:
        if result["valid"]:
            print(f"OK: relatório válido ({result['findings_count']} achado(s)).")
        else:
            print(f"INVÁLIDO: {len(result['errors'])} erro(s) encontrado(s).")
            for err in result["errors"]:
                print(f"- {err}")

    return 0 if result["valid"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
