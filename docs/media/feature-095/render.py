#!/usr/bin/env python3
"""Renderiza a mídia didática do ciclo 095 (Módulos externos em runtime).

Uso: python3 docs/media/feature-095/render.py
Saída: 01-modulo-runtime.png ao lado deste script.

Determinístico (só PIL, sem rede): logo MDMV canônica, o fluxo de carga do
Módulo e as adaptações declaradas. Sem captura de tela: este ciclo não muda a
interface (declaração obrigatória no PR).
"""
from __future__ import annotations

import pathlib

from PIL import Image, ImageDraw, ImageFont

AQUI = pathlib.Path(__file__).resolve().parent
RAIZ = AQUI.parents[2]
FONTE = RAIZ / "assets/fonts/NotoSans-Regular.ttf"

LARGURA, ALTURA = 1400, 620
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
    d.text((56, 140), "Módulos externos em runtime — ciclo 095", font=fonte(40), fill=TEXTO)
    d.text(
        (56, 196),
        "o servidor carrega module.json + regras, valida contrato/versão/hash e reporta; o sim permanece puro",
        font=fonte(22),
        fill=SUAVE,
    )
    d.line([(56, 240), (LARGURA - 56, 240)], fill=AZUL, width=3)
    caixas = [
        ((56, 280, 340, 430), "1 · CLI", ["--ticks N", "--modulo DIR", "(nesta ordem)"], AZUL),
        ((390, 280, 674, 430), "2 · contratos", ["validar_modulo", "campos e tipos", "conferir_modulo"], AZUL),
        ((724, 280, 1008, 430), "3 · sim (puro)", ["closure de leitura", "SHA-256 das regras", "ErroModulo tipado"], VERDE),
        ((1058, 280, 1344, 430), "4 · saída", ["relatório em stderr", "exit 2 em erro", "1 tick por linha"], LARANJA),
    ]
    for (x0, y0, x1, y1), titulo, linhas, cor in caixas:
        d.rounded_rectangle((x0, y0, x1, y1), radius=14, fill=PAINEL, outline=cor, width=3)
        d.text((x0 + 16, y0 + 12), titulo, font=fonte(24), fill=cor)
        for i, linha in enumerate(linhas):
            d.text((x0 + 16, y0 + 50 + i * 28), linha, font=fonte(19), fill=TEXTO)
    for x in (340, 674, 1008):
        d.line([(x + 8, 355), (x + 40, 355)], fill=LARANJA, width=4)
    d.text(
        (56, 480),
        "Adaptações declaradas: o sim não faz I/O (closure do chamador) e as regras do Módulo são validadas por hash,",
        font=fonte(20),
        fill=TEXTO,
    )
    d.text(
        (56, 510),
        "mas ainda não executadas pelo motor. Sem mudança visível no cliente (declaração obrigatória no PR).",
        font=fonte(20),
        fill=TEXTO,
    )
    d.text(
        (56, ALTURA - 40),
        "Insurgência · mídia determinística (PIL, sem rede) · [EV] 2026-12-18",
        font=fonte(18),
        fill=SUAVE,
    )
    img.save(AQUI / "01-modulo-runtime.png")
    print("render ok:", AQUI / "01-modulo-runtime.png")


if __name__ == "__main__":
    main()
