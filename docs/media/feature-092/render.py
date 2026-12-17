#!/usr/bin/env python3
"""Renderiza a mídia didática do ciclo 092 (Discurso Inspirador).

Uso: python3 docs/media/feature-092/render.py
Saída: 01-discurso.png ao lado deste script.

Determinístico (só PIL, sem rede): logo MDMV canônica, o fluxo da habilidade
e o par de capturas headless de 1280×720 (12→13 slots).
"""
from __future__ import annotations

import pathlib

from PIL import Image, ImageDraw, ImageFont

AQUI = pathlib.Path(__file__).resolve().parent
RAIZ = AQUI.parents[2]
FONTE = RAIZ / "assets/fonts/NotoSans-Regular.ttf"
EVIDENCIA = RAIZ / "docs/evidencias/ciclo-092-discurso"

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
    d.text((56, 140), "Discurso Inspirador (Intelectual Q) — ciclo 092", font=fonte(40), fill=TEXTO)
    d.text(
        (56, 196),
        "moral de 4 s: aliados a ≤8 m movem ×1,2; Súditos na aura panfletam (propaganda +1/tick)",
        font=fonte(24),
        fill=SUAVE,
    )
    d.line([(56, 240), (LARGURA - 56, 240)], fill=AZUL, width=3)

    # Fluxo didático da habilidade.
    caixas = [
        ((56, 280, 330, 420), "1 · cast", ["tecla 3 (Digit3)", "custo 25 Fôlego", "recarga 8 s · nível 1"], AZUL),
        ((378, 280, 672, 420), "2 · aura no tick", ["mesma equipe ≤8 m", "moral = 120 ticks", "atribui, não soma"], AZUL),
        ((720, 280, 1010, 420), "3 · moral ativa", ["mover ×1,2", "compõe com lentidão", "decai 1/tick"], VERDE),
        ((1058, 280, 1344, 420), "4 · Súditos", ["na aura: moral", "propaganda +1/tick", "converte no limiar"], LARANJA),
    ]
    for (x0, y0, x1, y1), titulo, linhas, cor in caixas:
        d.rounded_rectangle((x0, y0, x1, y1), radius=14, fill=PAINEL, outline=cor, width=3)
        d.text((x0 + 16, y0 + 12), titulo, font=fonte(24), fill=cor)
        for i, linha in enumerate(linhas):
            d.text((x0 + 16, y0 + 50 + i * 28), linha, font=fonte(19), fill=TEXTO)
    for x in (330, 672, 1010):
        d.line([(x + 8, 350), (x + 40, 350)], fill=LARANJA, width=4)

    # Par de capturas (recorte da fileira de slots).
    recorte_y = 640
    antes = Image.open(EVIDENCIA / "antes-1280.png").convert("RGB").crop((40, recorte_y, 1240, recorte_y + 90))
    depois = Image.open(EVIDENCIA / "depois-1280.png").convert("RGB").crop((40, recorte_y, 1240, recorte_y + 90))
    for imagem, y, rotulo, cor in [
        (antes, 470, "ANTES (dev 3487783): 12 slots · 1ª barra em x=140", SUAVE),
        (depois, 600, "DEPOIS: 13 slots · 1ª barra em x=98 (−42 = metade de 84px) · 13º slot de barra parcial", VERDE),
    ]:
        img.paste(imagem, (100, y + 30))
        d.text((100, y), rotulo, font=fonte(22), fill=cor)
    d.text(
        (56, ALTURA - 40),
        "Insurgência · captura headless 1280×720 (sem janela) · par com tick fixo · [EV] 2026-12-17",
        font=fonte(18),
        fill=SUAVE,
    )
    img.save(AQUI / "01-discurso.png")
    print("render ok:", AQUI / "01-discurso.png")


if __name__ == "__main__":
    main()
