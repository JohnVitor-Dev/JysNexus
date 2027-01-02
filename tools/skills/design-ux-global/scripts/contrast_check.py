#!/usr/bin/env python3
"""Calculadora determinística de razão de contraste WCAG.

Usa os limiares registrados em references/05-cor-profundidade-e-imagens.md (COR-06 / Regra 7):
- texto normal (< ~18px): razão >= 4,5:1
- texto grande: razão >= 3,0:1

Formatos de cor aceitos: #RGB, #RRGGBB, rgb(r, g, b), hsl(h, s%, l%).
Apenas biblioteca padrão do Python 3, sem rede.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from typing import Tuple

NORMAL_THRESHOLD = 4.5
LARGE_THRESHOLD = 3.0

HEX_RE = re.compile(r"^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$")
RGB_RE = re.compile(
    r"^rgb\(\s*(\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})\s*\)$", re.IGNORECASE
)
HSL_RE = re.compile(
    r"^hsl\(\s*(-?\d+(?:\.\d+)?)\s*,\s*(\d+(?:\.\d+)?)%\s*,\s*(\d+(?:\.\d+)?)%\s*\)$",
    re.IGNORECASE,
)


def hsl_to_rgb(h: float, s_pct: float, l_pct: float) -> Tuple[int, int, int]:
    """Converte HSL (graus, %, %) para RGB inteiro (0..255)."""
    if not (0.0 <= s_pct <= 100.0 and 0.0 <= l_pct <= 100.0):
        raise ValueError("Saturação e luminosidade em hsl() devem estar entre 0% e 100%.")
    h_mod = h % 360.0
    s = s_pct / 100.0
    l = l_pct / 100.0
    c = (1.0 - abs(2.0 * l - 1.0)) * s
    x = c * (1.0 - abs((h_mod / 60.0) % 2.0 - 1.0))
    m = l - c / 2.0

    if h_mod < 60.0:
        rp, gp, bp = c, x, 0.0
    elif h_mod < 120.0:
        rp, gp, bp = x, c, 0.0
    elif h_mod < 180.0:
        rp, gp, bp = 0.0, c, x
    elif h_mod < 240.0:
        rp, gp, bp = 0.0, x, c
    elif h_mod < 300.0:
        rp, gp, bp = x, 0.0, c
    else:
        rp, gp, bp = c, 0.0, x

    return (
        int(round((rp + m) * 255.0)),
        int(round((gp + m) * 255.0)),
        int(round((bp + m) * 255.0)),
    )


def parse_color(value: str) -> Tuple[int, int, int]:
    """Interpreta cor em #RGB, #RRGGBB, rgb(...) ou hsl(...)."""
    raw = value.strip()
    if not raw:
        raise ValueError("Cor vazia.")

    m = HEX_RE.match(raw)
    if m:
        digits = m.group(1)
        if len(digits) == 3:
            digits = "".join(ch * 2 for ch in digits)
        return (
            int(digits[0:2], 16),
            int(digits[2:4], 16),
            int(digits[4:6], 16),
        )

    m = RGB_RE.match(raw)
    if m:
        r, g, b = (int(m.group(1)), int(m.group(2)), int(m.group(3)))
        if any(c < 0 or c > 255 for c in (r, g, b)):
            raise ValueError(f"Componente rgb() fora de 0..255: {raw}")
        return (r, g, b)

    m = HSL_RE.match(raw)
    if m:
        h, s, l = (float(m.group(1)), float(m.group(2)), float(m.group(3)))
        return hsl_to_rgb(h, s, l)

    raise ValueError(
        f"Formato de cor inválido: '{raw}'. Use #RGB, #RRGGBB, rgb(r,g,b) ou hsl(h,s%,l%)."
    )


def linearize_channel(channel: int) -> float:
    srgb = channel / 255.0
    if srgb <= 0.04045:
        return srgb / 12.92
    return ((srgb + 0.055) / 1.055) ** 2.4


def relative_luminance(rgb: Tuple[int, int, int]) -> float:
    r, g, b = rgb
    return (
        0.2126 * linearize_channel(r)
        + 0.7152 * linearize_channel(g)
        + 0.0722 * linearize_channel(b)
    )


def contrast_ratio(fg_rgb: Tuple[int, int, int], bg_rgb: Tuple[int, int, int]) -> float:
    l1 = relative_luminance(fg_rgb)
    l2 = relative_luminance(bg_rgb)
    lighter = max(l1, l2)
    darker = min(l1, l2)
    return (lighter + 0.05) / (darker + 0.05)


def evaluate_pair(fg: str, bg: str, size: str = "both") -> dict:
    fg_rgb = parse_color(fg)
    bg_rgb = parse_color(bg)
    ratio = contrast_ratio(fg_rgb, bg_rgb)
    ratio_rounded = round(ratio, 2)
    pass_normal = ratio >= NORMAL_THRESHOLD
    pass_large = ratio >= LARGE_THRESHOLD

    if size == "normal":
        passed = pass_normal
    elif size == "large":
        passed = pass_large
    else:
        passed = pass_normal

    return {
        "fg": fg.strip(),
        "bg": bg.strip(),
        "fg_rgb": list(fg_rgb),
        "bg_rgb": list(bg_rgb),
        "ratio": ratio_rounded,
        "ratio_text": f"{ratio_rounded:.2f}:1",
        "size": size,
        "normal_threshold": NORMAL_THRESHOLD,
        "large_threshold": LARGE_THRESHOLD,
        "pass_normal": pass_normal,
        "pass_large": pass_large,
        "passed": passed,
    }


def format_result_text(result: dict) -> str:
    normal_status = "PASS" if result["pass_normal"] else "FAIL"
    large_status = "PASS" if result["pass_large"] else "FAIL"
    return (
        f"fg={result['fg']} bg={result['bg']} -> {result['ratio_text']} | "
        f"texto normal (>= 4.5:1): {normal_status} | "
        f"texto grande (>= 3.0:1): {large_status}"
    )


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Calcula a razão de contraste WCAG entre texto (fg) e fundo (bg)."
    )
    parser.add_argument("--fg", help="Cor do texto (#RGB, #RRGGBB, rgb(...) ou hsl(...)).")
    parser.add_argument("--bg", help="Cor do fundo (#RGB, #RRGGBB, rgb(...) ou hsl(...)).")
    parser.add_argument(
        "--size",
        choices=("normal", "large", "both"),
        default="both",
        help="Critério de saída (padrão: both; exit code usa normal quando both).",
    )
    parser.add_argument(
        "--batch",
        help="Caminho de arquivo JSON com lista de pares [{fg, bg, size?}] ou '-' para stdin.",
    )
    parser.add_argument(
        "--json",
        action="store_true",
        help="Emite saída estruturada em JSON.",
    )
    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)

    if args.batch:
        if args.fg or args.bg:
            print("Erro: não combine --batch com --fg/--bg.", file=sys.stderr)
            return 2
        try:
            raw_text = (
                sys.stdin.read()
                if args.batch == "-"
                else open(args.batch, "r", encoding="utf-8").read()
            )
            items = json.loads(raw_text)
            if not isinstance(items, list) or not items:
                raise ValueError("--batch deve conter uma lista JSON não vazia de objetos {fg, bg}.")
            results = []
            for idx, item in enumerate(items, start=1):
                if not isinstance(item, dict) or "fg" not in item or "bg" not in item:
                    raise ValueError(f"Item {idx} inválido: esperado objeto com 'fg' e 'bg'.")
                item_size = item.get("size", args.size)
                if item_size not in ("normal", "large", "both"):
                    raise ValueError(f"Item {idx} inválido: 'size' deve ser normal, large ou both.")
                results.append(evaluate_pair(str(item["fg"]), str(item["bg"]), item_size))
        except (OSError, json.JSONDecodeError, ValueError) as exc:
            print(f"Erro: {exc}", file=sys.stderr)
            return 2

        all_passed = all(r["passed"] for r in results)
        if args.json:
            print(json.dumps({"results": results, "all_passed": all_passed}, ensure_ascii=False, indent=2))
        else:
            for res in results:
                print(format_result_text(res))
        return 0 if all_passed else 1

    if not args.fg or not args.bg:
        print("Erro: informe --fg e --bg (ou use --batch).", file=sys.stderr)
        return 2

    try:
        result = evaluate_pair(args.fg, args.bg, args.size)
    except ValueError as exc:
        print(f"Erro: {exc}", file=sys.stderr)
        return 2

    if args.json:
        print(json.dumps(result, ensure_ascii=False, indent=2))
    else:
        print(format_result_text(result))

    return 0 if result["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
