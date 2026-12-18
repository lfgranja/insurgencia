#!/usr/bin/env python3
"""Auditoria de glifos pt-BR/DE (briefings 007/010/011/012) via cmap do fontTools.

Testa, em CADA ttf entregue nas subpastas de assets/fonts/, a bateria exigida:
pt-BR acentuado (maiúsc. e minúsc.), ªº, DE (ßẞÄÖÜäöü), sinais
(–—‘’“”•×↑↓←→·«»÷±²³§¶…), dígitos e as frases-teste.
Gera tabela presente/ausente por fonte × caractere. Ausência NÃO é mascarada:
toda falta vira linha de bloqueio [NV/bloqueio de subset-fallback] no relatório.

Uso:
  python3 tools/originals/fontes-007/audit_glyphs.py [--report PATH] [--root DIR]
  python3 tools/originals/fontes-007/audit_glyphs.py path/to/font.ttf [...]  # avulsos
"""
import argparse
import sys
from pathlib import Path

from fontTools.ttLib import TTFont

DELIVERED = [
    "assets/fonts/noto-sans/NotoSans-Regular.ttf",
    "assets/fonts/noto-sans/NotoSans-SemiBold.ttf",
    "assets/fonts/noto-sans/NotoSans-Bold.ttf",
    "assets/fonts/noto-sans/NotoSans-ExtraBold.ttf",
    "assets/fonts/oswald/Oswald-Medium.ttf",
    "assets/fonts/oswald/Oswald-SemiBold.ttf",
    "assets/fonts/oswald/Oswald-Bold.ttf",
    "assets/fonts/anton/Anton-Regular.ttf",
    "assets/fonts/noto-sans-mono/NotoSansMono-Regular.ttf",
    "assets/fonts/noto-sans-mono/NotoSansMono-Bold.ttf",
    "assets/fonts/atkinson-hyperlegible-next/AtkinsonHyperlegibleNext-Regular.ttf",
    "assets/fonts/atkinson-hyperlegible-next/AtkinsonHyperlegibleNext-Bold.ttf",
]

# Bateria mínima exigida (007 §3/§4, 010 §4.3, 011 §4.3, 012 §4.3), sem repetir.
REQUIRED = list(dict.fromkeys(
    "ÁÀÂÃÉÊÍÓÔÕÚÜÇ"      # pt-BR maiúsculas
    "áàâãéêíóôõúüç"      # pt-BR minúsculas
    "ªº"                  # ordinais
    "ßẞÄÖÜäöü"           # DE
    "–—‘’“”•×↑↓←→"       # sinais e setas
    "·«»÷±²³§¶…"         # sinais extras dos briefings 010/011
    "0123456789,%/"       # dígitos e pontuação de HUD (011/012)
    ":;"                  # tempos (012)
))

PHRASES = [
    "INSURGÊNCIA",
    "CANALIZAÇÃO",
    "MONOPÓLIO",
    "INSURGÊNCIA · CANALIZAÇÃO · MONOPÓLIO · SINCRONIA — 0123456789",
    "ILHA CENTRAL · SINCRONIA 2/3 · 5,0 → 0,0",
    "OURO 100 · TEMPO 0,5s",
    "I l 1 · O 0 · rn m",
]


def audit(path: Path):
    font = TTFont(path)
    cmap = font.getBestCmap()
    present = {ch: (ord(ch) in cmap) for ch in REQUIRED}
    phrases_ok = {p: all(ord(c) in cmap for c in p) for p in PHRASES}
    # Largura de avanço dos dígitos (critério extra do Mono, briefing 012 §4.3).
    digit_widths = []
    if "hmtx" in font:
        for d in "0123456789":
            glyph = cmap.get(ord(d))
            if glyph:
                digit_widths.append(font["hmtx"][glyph][0])
    info = {
        "path": path,
        "name1": font["name"].getDebugName(1),
        "name2": font["name"].getDebugName(2),
        "name4": font["name"].getDebugName(4),
        "name6": font["name"].getDebugName(6),
        "os2_weight": font["OS/2"].usWeightClass,
        "glyphs": len(cmap),
        "is_variable": "fvar" in font,
        "digit_widths": sorted(set(digit_widths)),
    }
    return info, present, phrases_ok


def cell(ok: bool) -> str:
    return "✓" if ok else "✗ AUSENTE"


def render_markdown(results, root: Path) -> str:
    lines = [
        "# Auditoria de glifos — fontes 007/010/011/012",
        "",
        "> Gerado por `tools/originals/fontes-007/audit_glyphs.py` (fontTools `getBestCmap()`).",
        "> Presença no `cmap` ≠ desenho correto conferido visualmente; a inspeção visual",
        "> (amostras 18/26/36/72 px) segue pendente nos briefings 010–012 — **[NV]**.",
        "> Ausência em qualquer fonte = **[NV/bloqueio de subset-fallback]**: não subsetar",
        "> nem depender de fallback do Bevy 0.20.1 **[NV]** para esse caractere naquela família.",
        "",
        "## Fontes auditadas",
        "",
        "| Arquivo | name 1/2 (família/estilo) | name 4 (completo) | name 6 (PostScript) | OS/2 wght | glifos cmap | variável? |",
        "|---|---|---|---|---|---|---|",
    ]
    for info, _present, _phrases in results:
        lines.append(
            f"| `{info['path'].relative_to(root)}` | {info['name1']} / {info['name2']} "
            f"| {info['name4']} | {info['name6']} | {info['os2_weight']} "
            f"| {info['glyphs']} | {'sim' if info['is_variable'] else 'não'} |"
        )
    lines += ["", "## Tabela caractere × fonte", ""]
    header = "| Caractere (U+…) | " + " | ".join(
        Path(i["path"]).name for i, _, _ in results) + " |"
    lines.append(header)
    lines.append("|---|" + "---|" * len(results))
    for ch in REQUIRED:
        row = [f"`{ch}` (U+{ord(ch):04X})"]
        row += [cell(present[ch]) for _i, present, _p in results]
        lines.append("| " + " | ".join(row) + " |")
    lines += ["", "## Frases-teste (todos os caracteres presentes no cmap?)", "",
              "| Frase | " + " | ".join(Path(i["path"]).name for i, _, _ in results) + " |",
              "|---|" + "---|" * len(results)]
    for phrase in PHRASES:
        row = [f"`{phrase}`"]
        row += [cell(phrases[phrase]) for _i, _present, phrases in results]
        lines.append("| " + " | ".join(row) + " |")
    lines += ["", "## Faltas (sem mascarar)", ""]
    any_missing = False
    for info, present, _phrases in results:
        missing = [ch for ch in REQUIRED if not present[ch]]
        name = info["path"].name
        if missing:
            any_missing = True
            listed = ", ".join(f"`{c}` U+{ord(c):04X}" for c in missing)
            lines.append(f"- `{name}`: AUSENTE {listed} — "
                         "**[NV/bloqueio de subset-fallback]** para esses caracteres nesta família.")
        else:
            lines.append(f"- `{name}`: nenhum caractere da bateria ausente no cmap.")
    if not any_missing:
        lines.append("- (nenhuma falta)")
    lines += ["", "## Largura de avanço dos dígitos (critério extra Mono — 012 §4.3)", "",
              "| Arquivo | larguras distintas de `0-9` no `hmtx` | tabular? |",
              "|---|---|---|"]
    for info, _present, _phrases in results:
        widths = info["digit_widths"]
        tabular = "sim (constante)" if len(widths) == 1 else "não/varia"
        lines.append(f"| `{info['path'].name}` | {widths} | {tabular} |")
    lines.append("")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("fonts", nargs="*", help="TTFs avulsos (default: os 12 entregues)")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[3])
    parser.add_argument("--report", type=Path, help="escreve o relatório Markdown neste caminho")
    args = parser.parse_args()
    root = args.root.resolve()

    paths = [Path(p) if Path(p).is_absolute() else root / p for p in args.fonts] or \
            [root / p for p in DELIVERED]

    results = []
    exit_code = 0
    for path in paths:
        if not path.exists():
            print(f"ERRO arquivo ausente: {path}", file=sys.stderr)
            exit_code = 2
            continue
        info, present, phrases = audit(path)
        results.append((info, present, phrases))
        missing = [c for c in REQUIRED if not present[c]]
        rel = path.relative_to(root) if path.is_relative_to(root) else path
        print(f"{rel}: cmap={info['glyphs']} OS/2={info['os2_weight']} "
              f"variável={'sim' if info['is_variable'] else 'não'} "
              f"ausentes={missing if missing else 'nenhum'}")
        if missing:
            exit_code = 1

    if args.report:
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(render_markdown(results, root), encoding="utf-8")
        print(f"relatório: {args.report}")
    return exit_code


if __name__ == "__main__":
    raise SystemExit(main())
