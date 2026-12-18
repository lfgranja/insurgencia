#!/usr/bin/env python3
"""Renderiza a mídia didática do ciclo 094 (Plano Mestre). Determinístico, só PIL.

Uso: python3 docs/media/feature-094/render.py
Saída: 01-plano.png ao lado deste script.
"""
from __future__ import annotations

import pathlib

from PIL import Image, ImageDraw, ImageFont

AQUI = pathlib.Path(__file__).resolve().parent
RAIZ = AQUI.parents[2]
FONTE = RAIZ / "assets/fonts/NotoSans-Regular.ttf"
EVIDENCIA = RAIZ / "docs/evidencias/ciclo-094-plano"

LARGURA, ALTURA = 1400, 900
FUNDO = (14, 17, 22)
PAINEL = (24, 28, 35)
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
    logo = Image.open(AQUI / "logo-mdmv.png").convert("RGBA").resize((248, 81), Image.LANCZOS)
    img.paste(logo, (56, 40), logo)
    d = ImageDraw.Draw(img)
    d.text((56, 140), "Plano Mestre (Intelectual R) — ciclo 094", font=fonte(40), fill=TEXTO)
    d.text(
        (56, 196),
        "canalização de 3 s num Nó a ≤25 m: metade do custo no início, metade no fim; interromper consome só a primeira",
        font=fonte(22),
        fill=SUAVE,
    )
    d.line([(56, 240), (LARGURA - 56, 240)], fill=AZUL, width=3)

    caixas = [
        ((56, 280, 330, 420), "1 · cast", ["tecla 5 (Digit5)", "40 Fôlego em 2 metades", "recarga 90 s · nível 6"], AZUL),
        ((378, 280, 672, 420), "2 · canaliza", ["90 ticks · 3 s", "cancela: mover/dano/", "  silêncio/alvo/alcance"], AZUL),
        ((720, 280, 1010, 420), "3 · completion", ["2ª metade debitada", "enfraquece o Nó (máx 3)", "sinal no feed"], VERDE),
        ((1058, 280, 1344, 420), "4 · efeito", ["dano de PNJ −10%/acúmulo", "(maior acúmulo entre Nós)", "adaptação declarada"], LARANJA),
    ]
    for (x0, y0, x1, y1), titulo, linhas, cor in caixas:
        d.rounded_rectangle((x0, y0, x1, y1), radius=14, fill=PAINEL, outline=cor, width=3)
        d.text((x0 + 16, y0 + 12), titulo, font=fonte(24), fill=cor)
        for i, linha in enumerate(linhas):
            d.text((x0 + 16, y0 + 50 + i * 28), linha, font=fonte(19), fill=TEXTO)
    for x in (330, 672, 1010):
        d.line([(x + 8, 350), (x + 40, 350)], fill=LARANJA, width=4)

    recorte_y = 620
    antes = Image.open(EVIDENCIA / "antes-1280.png").convert("RGB").crop((0, recorte_y, 1280, recorte_y + 100))
    depois = Image.open(EVIDENCIA / "depois-1280.png").convert("RGB").crop((0, recorte_y, 1280, recorte_y + 100))
    for imagem, y, rotulo, cor in [
        (antes, 460, "ANTES (dev 1b1b3b0): 14 slots", SUAVE),
        (depois, 610, "DEPOIS: 15 slots · 5 Plano dentro da janela", VERDE),
    ]:
        img.paste(imagem.resize((1400 - 112, 100)), (56, y + 30))
        d.text((56, y), rotulo, font=fonte(22), fill=cor)
    d.text(
        (56, ALTURA - 40),
        "Insurgência · captura headless 1280×720 (sem janela, tick fixo) · [EV] 2026-12-17",
        font=fonte(18),
        fill=SUAVE,
    )
    img.save(AQUI / "01-plano.png")
    print("render ok:", AQUI / "01-plano.png")


if __name__ == "__main__":
    main()
