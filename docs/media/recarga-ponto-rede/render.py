#!/usr/bin/env python3
"""Renderiza a mídia do PR de esgotamento e recarga do ponto de coleta na rede (110) a partir dos specs declarativos.

Uso: python3 docs/media/captura-topo-rede/render.py
Fonte: specs/*.json (nunca editar out/ à mão).
Saída: out/<slug>.html e out/<slug>.png (PIL, sem rede, determinístico).
"""
from __future__ import annotations

import html
import json
import pathlib
import re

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


def fonte(tamanho: int) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    try:
        return ImageFont.truetype(str(FONTE), tamanho)
    except OSError:
        return ImageFont.load_default(size=tamanho)


def quebrar(
    texto: str,
    desenho: ImageDraw.ImageDraw,
    font: ImageFont.FreeTypeFont | ImageFont.ImageFont,
    largura: int,
) -> list[str]:
    """Quebra `texto` em linhas que cabem em `largura` px."""
    linhas: list[str] = []
    atual = ""
    for palavra in texto.split():
        tentativa = f"{atual} {palavra}".strip()
        if desenho.textlength(tentativa, font=font) <= largura or not atual:
            atual = tentativa
        else:
            linhas.append(atual)
            atual = palavra
    if atual:
        linhas.append(atual)
    return linhas


def render_html(spec: dict) -> str:
    secoes = []
    for secao in spec["sections"]:
        itens = "\n".join(
            f'<li><strong>{html.escape(item["title"])}</strong> {html.escape(item["text"])}</li>'
            for item in secao["items"]
        )
        secoes.append(
            f'<section><h2>{html.escape(secao["heading"])}</h2><ul>{itens}</ul></section>'
        )
    return f"""<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<title>{html.escape(spec["title"])}</title>
<style>
:root {{ color-scheme: dark; }}
body {{ margin: 0; background: #0e1116; color: #e8ecf2;
       font: 18px/1.5 "Noto Sans", system-ui, sans-serif; }}
main {{ max-width: 1040px; margin: 0 auto; padding: 48px 24px 64px; }}
h1 {{ font-size: 34px; margin: 0 0 6px; }}
.sub {{ color: #969eaa; margin: 0 0 28px; }}
h2 {{ color: #0077b6; font-size: 22px; border-bottom: 2px solid #0077b6;
     padding-bottom: 6px; }}
li {{ margin: 10px 0; }}
strong {{ color: #f77f00; }}
footer {{ color: #969eaa; border-top: 1px solid #2a2f38; margin-top: 32px;
         padding-top: 12px; }}
</style></head>
<body><main>
<h1>{html.escape(spec["title"])}</h1>
<p class="sub">{html.escape(spec.get("subtitle", ""))}</p>
{"".join(secoes)}
<footer>{html.escape(spec.get("footer", ""))}</footer>
</main></body></html>
"""


def render_png(spec: dict, destino: pathlib.Path) -> None:
    img = Image.new("RGB", (LARGURA, ALTURA), FUNDO)
    if LOGO.exists():
        logo = Image.open(LOGO).convert("RGBA").resize((248, 81), Image.LANCZOS)
        img.paste(logo, (MARGEM, 40), logo)
    d = ImageDraw.Draw(img)
    d.text((MARGEM, 140), spec["title"], font=fonte(40), fill=TEXTO)
    y = 196
    for linha in quebrar(spec.get("subtitle", ""), d, fonte(20), LARGURA - 2 * MARGEM):
        d.text((MARGEM, y), linha, font=fonte(20), fill=SUAVE)
        y += 26
    y += 12
    d.line([(MARGEM, y), (LARGURA - MARGEM, y)], fill=AZUL, width=3)
    y += 24
    f_secao, f_item = fonte(24), fonte(17)
    for secao in spec["sections"]:
        d.text((MARGEM, y), secao["heading"], font=f_secao, fill=AZUL)
        y += 36
        for item in secao["items"]:
            texto = f'{item["title"]} · {item["text"]}'
            for i, linha in enumerate(
                quebrar(texto, d, f_item, LARGURA - 2 * MARGEM - 20)
            ):
                d.text((MARGEM + 20, y), linha, font=f_item, fill=LARANJA if i == 0 else TEXTO)
                y += 23
            y += 6
        y += 10
    if y > ALTURA - 60:
        raise SystemExit("spec não cabe na mídia: reduza os textos")
    d.text((MARGEM, ALTURA - 40), spec.get("footer", ""), font=fonte(16), fill=SUAVE)
    img.save(destino, format="PNG")


def main() -> None:
    saida = AQUI / "out"
    saida.mkdir(exist_ok=True)
    for caminho in sorted((AQUI / "specs").glob("*.json")):
        spec = json.loads(caminho.read_text(encoding="utf-8"))
        if not re.fullmatch(r"[a-z0-9-]+", spec["slug"]):
            raise SystemExit(f"slug inválido (use [a-z0-9-]): {spec['slug']!r}")
        html_destino = saida / f'{spec["slug"]}.html'
        png_destino = saida / f'{spec["slug"]}.png'
        # O PNG é a etapa que pode falhar: só grava o HTML depois dela.
        png_temporario = saida / f'.{spec["slug"]}.png.tmp'
        render_png(spec, png_temporario)
        html_destino.write_text(render_html(spec), encoding="utf-8")
        png_temporario.replace(png_destino)
        print(
            f"render ok: {html_destino.relative_to(RAIZ)} "
            f"{png_destino.relative_to(RAIZ)}"
        )


if __name__ == "__main__":
    main()
