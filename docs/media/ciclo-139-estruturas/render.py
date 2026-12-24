#!/usr/bin/env python3
"""Renderiza a mídia do ciclo 139 (estruturas por estado) a partir do spec.

Uso: python3 docs/media/ciclo-139-estruturas/render.py
Fonte: specs/*.json (nunca editar out/ à mão).
Saída: out/<slug>.png (PIL, sem rede, determinístico).
"""
from __future__ import annotations

import json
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
CORES = {"fato": (0, 119, 182), "delta": (46, 160, 67), "limite": (247, 127, 0)}


def fonte(tamanho: int) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    try:
        return ImageFont.truetype(str(FONTE), tamanho)
    except OSError:
        return ImageFont.load_default(size=tamanho)


def render(spec: dict, saida: pathlib.Path) -> None:
    img = Image.new("RGB", (LARGURA, ALTURA), FUNDO)
    d = ImageDraw.Draw(img)

    try:
        logo = Image.open(LOGO).convert("RGBA")
        logo.thumbnail((320, 90))
        img.paste(logo, (MARGEM, MARGEM), logo)
    except OSError:
        d.text((MARGEM, MARGEM), "MDMV", font=fonte(40), fill=(247, 127, 0))

    d.text((MARGEM, 170), spec["titulo"], font=fonte(52), fill=TEXTO)
    d.text((MARGEM, 240), spec["subtitulo"], font=fonte(28), fill=SUAVE)

    y = 360
    for tipo, texto in spec["blocos"]:
        cor = CORES.get(tipo, SUAVE)
        d.ellipse([MARGEM, y + 9, MARGEM + 14, y + 23], fill=cor)
        d.text((MARGEM + 28, y), texto, font=fonte(26), fill=TEXTO)
        y += 64

    d.text((MARGEM, ALTURA - 48), spec["rodape"], font=fonte(22), fill=SUAVE)
    saida.parent.mkdir(parents=True, exist_ok=True)
    img.save(saida)
    print(f"ok {saida.relative_to(RAIZ)}")


def main() -> None:
    for caminho in sorted((AQUI / "specs").glob("*.json")):
        spec = json.loads(caminho.read_text(encoding="utf-8"))
        render(spec, AQUI / "out" / f"{spec['slug']}.png")


if __name__ == "__main__":
    main()
