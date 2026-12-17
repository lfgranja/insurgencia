#!/usr/bin/env python3
"""Renderiza a mídia didática do ciclo 093 (A Revolta).

Uso: python3 docs/media/feature-093/render.py
Saída: 01-revolta.png ao lado deste script.

Determinístico (só PIL, sem rede): logo MDMV canônica, o fluxo da habilidade
e o par de capturas headless de 1280×720 (13→14 slots).
"""
from __future__ import annotations

import pathlib

from PIL import Image, ImageDraw, ImageFont

AQUI = pathlib.Path(__file__).resolve().parent
RAIZ = AQUI.parents[2]
FONTE = RAIZ / "assets/fonts/NotoSans-Regular.ttf"
EVIDENCIA = RAIZ / "docs/evidencias/ciclo-093-revolta"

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
    d.text((56, 140), "A Revolta (Camponês R) — ciclo 093", font=fonte(40), fill=TEXTO)
    d.text(
        (56, 196),
        "invoca 3 paramilitares aliados por 12 s que atacam o inimigo mais próximo na cadência de PNJ",
        font=fonte(24),
        fill=SUAVE,
    )
    d.line([(56, 240), (LARGURA - 56, 240)], fill=AZUL, width=3)

    caixas = [
        ((56, 280, 330, 420), "1 · cast", ["tecla 4 (Digit4)", "45 Fôlego + 20 Supr.", "recarga 110 s · nível 6"], AZUL),
        ((378, 280, 672, 420), "2 · milícia", ["3 paramilitares", "200 PV · equipe do dono", "offsets fixos de 2 m"], AZUL),
        ((720, 280, 1010, 420), "3 · defesa", ["alvo = inimigo ≤2 m", "cadência de PNJ", "dano pela rota única"], VERDE),
        ((1058, 280, 1344, 420), "4 · fim", ["expira em 12 s", "sem seguir (protótipo)", "hash cobre os campos"], LARANJA),
    ]
    for (x0, y0, x1, y1), titulo, linhas, cor in caixas:
        d.rounded_rectangle((x0, y0, x1, y1), radius=14, fill=PAINEL, outline=cor, width=3)
        d.text((x0 + 16, y0 + 12), titulo, font=fonte(24), fill=cor)
        for i, linha in enumerate(linhas):
            d.text((x0 + 16, y0 + 50 + i * 28), linha, font=fonte(19), fill=TEXTO)
    for x in (330, 672, 1010):
        d.line([(x + 8, 350), (x + 40, 350)], fill=LARANJA, width=4)

    recorte_y = 640
    antes = Image.open(EVIDENCIA / "antes-1280.png").convert("RGB").crop((40, recorte_y, 1240, recorte_y + 80))
    depois = Image.open(EVIDENCIA / "depois-1280.png").convert("RGB").crop((40, recorte_y, 1240, recorte_y + 80))
    for imagem, y, rotulo, cor in [
        (antes, 470, "ANTES (dev 76da230): 13 slots", SUAVE),
        (depois, 600, "DEPOIS: 14 slots · 4 Revolta com recarga · evento no feed", VERDE),
    ]:
        img.paste(imagem, (100, y + 30))
        d.text((100, y), rotulo, font=fonte(22), fill=cor)
    d.text(
        (56, ALTURA - 40),
        "Insurgência · captura headless 1280×720 (sem janela, tick fixo) · [EV] 2026-12-17",
        font=fonte(18),
        fill=SUAVE,
    )
    img.save(AQUI / "01-revolta.png")
    print("render ok:", AQUI / "01-revolta.png")


if __name__ == "__main__":
    main()
