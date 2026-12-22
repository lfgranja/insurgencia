#!/usr/bin/env python3
"""Anota a captura do guarda elite reposicionado (spec 137).

Uso: python3 docs/media/posicao-elite-137/anotar.py
Lê docs/evidencias/ciclo-137-elite-posicao/depois.png (captura real, quadro 240)
e grava a mesma imagem com círculo e seta sobre o cone da elite na Ilha Central.
Determinístico: coordenadas fixas, PIL, sem rede.
"""
from __future__ import annotations

import pathlib

from PIL import Image, ImageDraw, ImageFont

AQUI = pathlib.Path(__file__).resolve().parent
RAIZ = AQUI.parents[2]
FONTE = RAIZ / "assets/fonts/NotoSans-Regular.ttf"
ORIGINAL = RAIZ / "docs/evidencias/ciclo-137-elite-posicao/depois-original.png"
EVIDENCIA = RAIZ / "docs/evidencias/ciclo-137-elite-posicao/depois.png"

AMARELO = (255, 214, 64)
PRETO = (10, 12, 16, 235)
TEXTO = (240, 244, 248)
ELITE = (640, 345)


def fonte(tamanho: int) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    try:
        return ImageFont.truetype(str(FONTE), tamanho)
    except OSError:
        return ImageFont.load_default()


def seta(d: ImageDraw.ImageDraw, inicio: tuple[int, int], fim: tuple[int, int]) -> None:
    d.line((inicio, fim), fill=AMARELO, width=4)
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
        fill=AMARELO,
    )


def main() -> None:
    imagem = Image.open(ORIGINAL).convert("RGBA")
    if imagem.size != (1280, 720):
        raise SystemExit(f"captura inesperada: {imagem.size}")
    d = ImageDraw.Draw(imagem, "RGBA")
    x, y = ELITE
    # Círculo no cone da elite, na Ilha Central, longe do avatar (centro-baixo).
    d.ellipse((x - 26, y - 34, x + 26, y + 26), outline=AMARELO, width=4)
    seta(d, (735, 285), (668, 325))
    caixa = (742, 258, 340, 56)
    d.rounded_rectangle(
        (caixa[0], caixa[1], caixa[0] + caixa[2], caixa[1] + caixa[3]),
        radius=8,
        fill=PRETO,
    )
    d.text((caixa[0] + 12, caixa[1] + 8), "guarda elite (Ilha Central)", font=fonte(20), fill=TEXTO)
    imagem.convert("RGB").save(EVIDENCIA, optimize=True)
    print(f"anotado: {EVIDENCIA}")


if __name__ == "__main__":
    main()
