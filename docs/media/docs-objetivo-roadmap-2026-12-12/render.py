#!/usr/bin/env python3
"""Renderizador deterministico da midia visual MDMV (docs-objetivo-roadmap-2026-12-12)."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent
OUT = ROOT / "out"
OUT.mkdir(parents=True, exist_ok=True)

W, H = 1400, 900
BG = (15, 23, 42)
CARD = (30, 41, 59)
ACCENT = (56, 189, 248)
GREEN = (76, 154, 118)
TEXT = (241, 245, 249)
MUTED = (148, 163, 184)
BORDER = (71, 85, 105)

def load_font(size: int):
    for p in [
        "/usr/share/fonts/google-noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans-Bold.ttf",
    ]:
        if Path(p).is_file():
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def main() -> None:
    img = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(img)

    # Header MDMV
    d.rectangle([0, 0, W, 96], fill=(10, 15, 28))
    d.rectangle([0, 96, W, 100], fill=ACCENT)
    f_logo = load_font(34)
    f_title = load_font(36)
    f_sub = load_font(22)
    f_body = load_font(20)
    f_small = load_font(17)

    # Emblema MDMV colorido
    d.rounded_rectangle([40, 22, 160, 74], radius=10, fill=GREEN)
    d.text((54, 30), "MDMV", font=f_logo, fill=TEXT)
    d.text((190, 28), "Insurgencia — Reconciliacao OBJETIVO.md & ROADMAP.md", font=f_title, fill=TEXT)

    # Cards de resumo
    cards = [
        ("Ancora base", "origin/dev = 9fbf880", "Sem alteracao de codigo Rust ou CI", 60, 140),
        ("Arquivos tocados", "OBJETIVO.md & ROADMAP.md", "Notas append-only datadas 2026-12-22", 720, 140),
        ("Manifesto local", "check_asset_manifest: PASS", "267 entradas, 0 erros [EV]", 60, 340),
        ("Fluxo de promocao", "PR -> dev -> PR #290 -> main", "Merge em main exclusivo do SWE", 720, 340),
    ]
    for title, main_txt, sub_txt, x, y in cards:
        d.rounded_rectangle([x, y, x + 620, y + 160], radius=14, fill=CARD, outline=BORDER, width=2)
        d.text((x + 28, y + 24), title, font=f_sub, fill=ACCENT)
        d.text((x + 28, y + 66), main_txt, font=f_title, fill=TEXT)
        d.text((x + 28, y + 116), sub_txt, font=f_small, fill=MUTED)

    # Diagrama de fluxo ASCII-safe
    d.rounded_rectangle([60, 540, 1340, 760], radius=14, fill=CARD, outline=BORDER, width=2)
    d.text((88, 566), "Fluxo do PR (sem superficie de usuario)", font=f_sub, fill=ACCENT)
    steps = [
        ("Worktree", "docs/objetivo-roadmap"),
        ("6 Gates Python", "PASS local [EV]"),
        ("PR -> dev", "CI gates verde"),
        ("PR #290 -> main", "Escalada ao SWE"),
    ]
    sx = 90
    for i, (st, desc) in enumerate(steps):
        d.rounded_rectangle([sx, 620, sx + 260, 725], radius=10, fill=(15, 23, 42), outline=GREEN if i < 3 else ACCENT, width=3)
        d.text((sx + 20, 642), st, font=f_body, fill=TEXT)
        d.text((sx + 20, 678), desc, font=f_small, fill=MUTED)
        if i < len(steps) - 1:
            d.text((sx + 272, 658), "->", font=f_title, fill=ACCENT)
        sx += 312

    # Footer
    d.text((60, 820), "MDMV Laboratorio de Solucoes Digitais · N/A — sem superficie de usuario · 2026-12-22", font=f_small, fill=MUTED)
    img.save(OUT / "overview.png")
    print("Generated", OUT / "overview.png")

if __name__ == "__main__":
    main()
