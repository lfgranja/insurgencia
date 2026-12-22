#!/usr/bin/env python3
"""Renderiza a mídia do ciclo da barricada a partir do spec declarativo.

Uso: python3 docs/media/barreira-bloqueia-passagem/render.py
Fonte: specs/*.json (nunca editar out/ à mão).
Saída: out/<slug>.png (PIL, sem rede, determinístico).
"""
from __future__ import annotations

import json
import math
import pathlib

from PIL import Image, ImageDraw, ImageFont

AQUI = pathlib.Path(__file__).resolve().parent
RAIZ = AQUI.parents[2]
FONTE = RAIZ / "assets/fonts/NotoSans-Regular.ttf"
LOGO = RAIZ / "docs/media/feature-095/logo-mdmv.png"

LARGURA, ALTURA = 1400, 900
MARGEM = 56
FUNDO = (14, 17, 22)
TEXTO = (232, 236, 242)
SUAVE = (150, 158, 170)
AZUL = (0, 119, 182)
LARANJA = (247, 127, 0)
VERDE = (46, 160, 67)
VERMELHO = (200, 60, 60)


def fonte(tamanho: int) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    try:
        return ImageFont.truetype(str(FONTE), tamanho)
    except OSError:
        return ImageFont.load_default(size=tamanho)


def seta(d: ImageDraw.ImageDraw, ini: tuple[int, int], fim: tuple[int, int], cor, largura=5):
    d.line([ini, fim], fill=cor, width=largura)
    ang = math.atan2(fim[1] - ini[1], fim[0] - ini[0])
    ponta = 16
    a = (fim[0] - ponta * math.cos(ang - 0.45), fim[1] - ponta * math.sin(ang - 0.45))
    b = (fim[0] - ponta * math.cos(ang + 0.45), fim[1] - ponta * math.sin(ang + 0.45))
    d.polygon([fim, a, b], fill=cor)


def render(spec: dict, saida: pathlib.Path) -> None:
    img = Image.new("RGB", (LARGURA, ALTURA), FUNDO)
    d = ImageDraw.Draw(img)

    try:
        logo = Image.open(LOGO).convert("RGBA")
        logo.thumbnail((320, 90))
        img.paste(logo, (MARGEM, MARGEM), logo)
    except OSError:
        d.text((MARGEM, MARGEM), "MDMV", font=fonte(40), fill=LARANJA)

    f_titulo, f_sub, f_corpo, f_legenda = fonte(52), fonte(28), fonte(26), fonte(22)
    d.text((MARGEM, 170), spec["titulo"], font=f_titulo, fill=TEXTO)
    d.text((MARGEM, 240), spec["subtitulo"], font=f_sub, fill=SUAVE)

    y = 320
    for tipo, texto in spec["blocos"]:
        cor = {"regra": AZUL, "permitido": VERDE, "recusado": VERMELHO}[tipo]
        d.ellipse([MARGEM, y + 9, MARGEM + 14, y + 23], fill=cor)
        d.text((MARGEM + 28, y), texto, font=f_corpo, fill=TEXTO)
        y += 52

    diag = spec["diagrama"]
    bx, by = diag["barreira"]
    raio = diag["raio_px"]
    # raio de bloqueio
    d.ellipse([bx - raio, by - raio, bx + raio, by + raio], outline=LARANJA, width=4)
    d.text((bx - 60, by - 12), "barreira", font=f_legenda, fill=LARANJA)
    d.text((bx - 40, by + 16), "1,5 m", font=f_legenda, fill=SUAVE)

    ox, oy = diag["origem"]
    d.ellipse([ox - 9, oy - 9, ox + 9, oy + 9], fill=TEXTO)
    d.text((ox + 16, oy - 12), "origem", font=f_legenda, fill=SUAVE)

    dx, dy = diag["destino_bloqueado"]
    seta(d, (ox, oy), (dx, dy), VERMELHO)
    d.text((dx - 20, dy - 44), "recusado", font=f_legenda, fill=VERMELHO)

    lx, ly = diag["destino_livre"]
    seta(d, (ox, oy), (lx, ly), VERDE)
    d.text((lx - 120, ly + 14), "permitido (ao redor)", font=f_legenda, fill=VERDE)

    d.text((MARGEM, ALTURA - 48), spec["rodape"], font=f_legenda, fill=SUAVE)
    saida.parent.mkdir(parents=True, exist_ok=True)
    img.save(saida)
    print(f"ok {saida.relative_to(RAIZ)}")


def main() -> None:
    for caminho in sorted((AQUI / "specs").glob("*.json")):
        spec = json.loads(caminho.read_text(encoding="utf-8"))
        render(spec, AQUI / "out" / f"{spec['slug']}.png")


if __name__ == "__main__":
    main()
