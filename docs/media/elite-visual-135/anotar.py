#!/usr/bin/env python3
"""Anota a captura da elite (docs/evidencias/ciclo-135-elite/elite-visual.png).

Uso: python3 docs/media/elite-visual-135/anotar.py
Determinístico (PIL, sem rede): círculo no ponto onde a elite está (sobre o
avatar, a 0,0 m - ela é o PNJ mais próximo e fica oculta atrás do avatar) e
retângulo na linha da HUD que a nomeia.
"""
from __future__ import annotations

import pathlib

from PIL import Image, ImageDraw, ImageFont

AQUI = pathlib.Path(__file__).resolve().parent
RAIZ = AQUI.parents[2]
FONTE = RAIZ / "assets/fonts/NotoSans-Regular.ttf"
ORIGINAL = RAIZ / "docs/evidencias/ciclo-135-elite/elite-visual-original.png"
EVIDENCIA = RAIZ / "docs/evidencias/ciclo-135-elite/elite-visual.png"

AMARELO = (255, 214, 64)
VERDE = (80, 220, 120)
PRETO = (10, 12, 16, 235)
TEXTO = (240, 244, 248)


def fonte(tamanho: int) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    try:
        return ImageFont.truetype(str(FONTE), tamanho)
    except OSError:
        return ImageFont.load_default()


def rotulo(d: ImageDraw.ImageDraw, caixa: tuple[int, int, int, int], texto: str) -> tuple[int, int]:
    x, y, largura, altura = caixa
    d.rounded_rectangle((x, y, x + largura, y + altura), radius=8, fill=PRETO)
    d.text((x + 12, y + 8), texto, font=fonte(20), fill=TEXTO)
    return (x, y, x + largura, y + altura)


def seta(d: ImageDraw.ImageDraw, inicio: tuple[int, int], fim: tuple[int, int], cor: tuple[int, int, int]) -> None:
    d.line((inicio, fim), fill=cor, width=4)
    dx, dy = fim[0] - inicio[0], fim[1] - inicio[1]
    comprimento = max((dx * dx + dy * dy) ** 0.5, 1.0)
    ux, uy = dx / comprimento, dy / comprimento
    ponta = 16
    base = (fim[0] - ux * ponta, fim[1] - uy * ponta)
    d.polygon(
        [
            fim,
            (base[0] - uy * ponta / 2, base[1] + ux * ponta / 2),
            (base[0] + uy * ponta / 2, base[1] - ux * ponta / 2),
        ],
        fill=cor,
    )


def main() -> None:
    imagem = Image.open(ORIGINAL).convert("RGBA")
    if imagem.size != (1280, 720):
        raise SystemExit(f"captura inesperada: {imagem.size}")
    d = ImageDraw.Draw(imagem, "RGBA")

    # 1) O PNJ elite é o objetivo mais próximo: 0,0 m do avatar, oculto atrás dele.
    d.ellipse((612, 522, 668, 590), outline=AMARELO, width=4)
    seta(d, (735, 470), (672, 540), AMARELO)
    rotulo(d, (742, 442, 320, 56), "PNJ elite: sobre o avatar (0,0 m)")

    # 2) A HUD é a prova textual: a linha de objetivo nomeia a elite.
    d.rectangle((14, 116, 238, 138), outline=VERDE, width=3)
    seta(d, (300, 100), (244, 126), VERDE)
    rotulo(d, (306, 74, 300, 56), "HUD: 'Objetivo: PNJ elite'")

    d.rectangle((0, 0, 1279, 719), outline=(0, 0, 0, 0))
    imagem.convert("RGB").save(EVIDENCIA, optimize=True)
    print(f"anotado: {EVIDENCIA}")


if __name__ == "__main__":
    main()
