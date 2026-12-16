#!/usr/bin/env python3
"""Renderiza a mídia didática do fix 091 (fileira de slots em janela estreita).

Uso: python3 docs/media/fix-091-fileira/render.py
Saída: 01-fileira-640.png ao lado deste script.

Determinístico (só PIL, sem rede): compõe a logo MDMV canônica, as capturas
headless de 640×480 (antes/depois, versionadas em docs/evidencias/
ciclo-091-fileira-estreita/) e as medições por pixel.
"""
from __future__ import annotations

import pathlib

from PIL import Image, ImageDraw, ImageFont

AQUI = pathlib.Path(__file__).resolve().parent
RAIZ = AQUI.parents[2]
FONTE = RAIZ / "assets/fonts/NotoSans-Regular.ttf"
EVIDENCIA = RAIZ / "docs/evidencias/ciclo-091-fileira-estreita"

LARGURA, ALTURA = 1400, 760
FUNDO = (14, 17, 22)
TEXTO = (232, 236, 242)
SUAVE = (150, 158, 170)
AZUL = (0, 119, 182)
LARANJA = (247, 127, 0)
VERDE = (76, 175, 110)


def fonte(tamanho: int) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    try:
        return ImageFont.truetype(str(FONTE), tamanho)
    except OSError:
        return ImageFont.load_default(size=tamanho)


def main() -> None:
    img = Image.new("RGB", (LARGURA, ALTURA), FUNDO)
    logo = Image.open(AQUI / "logo-mdmv.png").convert("RGBA")
    logo = logo.resize((248, 81), Image.LANCZOS)
    img.paste(logo, (56, 40), logo)
    d = ImageDraw.Draw(img)
    d.text((56, 140), "Fileira de 12 slots em janela estreita (640px)", font=fonte(40), fill=TEXTO)
    d.text(
        (56, 196),
        "antes: cortada na borda | depois: encolhe (slot 60, gap 4) e cabe",
        font=fonte(24),
        fill=SUAVE,
    )
    d.line([(56, 240), (LARGURA - 56, 240)], fill=AZUL, width=3)

    antes = Image.open(EVIDENCIA / "antes-640.png").convert("RGB")
    depois = Image.open(EVIDENCIA / "depois-640.png").convert("RGB")
    for imagem, x, rotulo, cor, medida in [
        (antes, 56, "ANTES (dev 5a07a9a): rótulos 39-639 → corta", LARANJA, "792px físicos > 640"),
        (depois, 728, "DEPOIS: rótulos 23-613 → cabe", VERDE, "608px físicos ≤ 640"),
    ]:
        img.paste(imagem, (x, 280))
        d.rectangle([x - 2, 278, x + 640 + 2, 280 + 480 + 2], outline=cor, width=3)
        d.text((x, 790 - 60), rotulo, font=fonte(22), fill=cor)
        d.text((x, 790 - 30), medida, font=fonte(20), fill=SUAVE)
    d.text(
        (56, ALTURA - 42),
        "Insurgência · captura headless 640×480 (sem janela, tick fixo) · medição por pixel dos rótulos · [EV] 2026-12-16",
        font=fonte(18),
        fill=SUAVE,
    )
    img.save(AQUI / "01-fileira-640.png")
    print("render ok:", AQUI / "01-fileira-640.png")


if __name__ == "__main__":
    main()
