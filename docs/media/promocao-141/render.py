#!/usr/bin/env python3
"""Renderiza as mídias didáticas da promoção #141 (determinístico, só PIL).

Uso: python3 docs/media/promocao-141/render.py
Saída: 01-visao-geral.png e 02-arquitetura.png (1400x900) ao lado deste script.

Identidade MDMV (DESIGN/DESIGN.md): azul #0077B6 e laranja #F77F00 sobre
fundo escuro; logo canônica horizontal em docs/media/promocao-141/logo-mdmv.png.
"""
from __future__ import annotations

import pathlib

from PIL import Image, ImageDraw, ImageFont

AQUI = pathlib.Path(__file__).resolve().parent
LARGURA, ALTURA = 1400, 900
FUNDO = (14, 17, 22)
PAINEL = (24, 28, 35)
TEXTO = (232, 236, 242)
SUAVE = (150, 158, 170)
AZUL = (0, 119, 182)
LARANJA = (247, 127, 0)
VERDE = (76, 175, 110)

FONTE_DIR = pathlib.Path(
    "/home/luis/development/MDMV/projetos/insurgencia/.specify/queue/worktrees/media-141/assets/fonts/NotoSans-Regular.ttf"
)


def fonte(tamanho: int) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    try:
        return ImageFont.truetype(str(FONTE_DIR), tamanho)
    except OSError:
        return ImageFont.load_default(size=tamanho)


def nova_tela(titulo: str, subtitulo: str) -> tuple[Image.Image, ImageDraw.ImageDraw]:
    img = Image.new("RGB", (LARGURA, ALTURA), FUNDO)
    d = ImageDraw.Draw(img)
    logo = Image.open(AQUI / "logo-mdmv.png").convert("RGBA")
    logo = logo.resize((248, 81), Image.LANCZOS)
    img.paste(logo, (56, 44), logo)
    d = ImageDraw.Draw(img)
    d.text((56, 150), titulo, font=fonte(46), fill=TEXTO)
    d.text((56, 212), subtitulo, font=fonte(24), fill=SUAVE)
    d.line([(56, 262), (LARGURA - 56, 262)], fill=AZUL, width=3)
    return img, d


def caixa(
    d: ImageDraw.ImageDraw,
    xy: tuple[int, int, int, int],
    titulo: str,
    linhas: list[str],
    cor: tuple[int, int, int] = AZUL,
) -> None:
    x0, y0, x1, y1 = xy
    d.rounded_rectangle(xy, radius=14, fill=PAINEL, outline=cor, width=3)
    d.text((x0 + 18, y0 + 14), titulo, font=fonte(26), fill=cor)
    for i, linha in enumerate(linhas):
        d.text((x0 + 18, y0 + 56 + i * 30), linha, font=fonte(20), fill=TEXTO)


def seta(d: ImageDraw.ImageDraw, inicio: tuple[int, int], fim: tuple[int, int]) -> None:
    d.line([inicio, fim], fill=LARANJA, width=4)
    x, y = fim
    dx, dy = x - inicio[0], y - inicio[1]
    longo = max(abs(dx), abs(dy)) or 1
    ux, uy = dx / longo, dy / longo
    base = (x - ux * 18, y - uy * 18)
    d.polygon(
        [(x, y), (base[0] - uy * 9, base[1] + ux * 9), (base[0] + uy * 9, base[1] - ux * 9)],
        fill=LARANJA,
    )


def rodape(d: ImageDraw.ImageDraw) -> None:
    d.text(
        (56, ALTURA - 46),
        "Insurgência · origem/dev=687b3a9 · PR #141 (dev → main) · dados [EV] de 2026-12-16",
        font=fonte(18),
        fill=SUAVE,
    )


def visao_geral() -> None:
    img, d = nova_tela(
        "Promoção #141 — o que entrega",
        "dev (687b3a9) → main: o ciclo 090, revisado e verde, aguardando o merge do SWE",
    )
    caixa(
        d,
        (56, 300, 440, 520),
        "Ciclo 090 — Linha de Defesa",
        [
            "25ª ação: linha_defesa",
            "linha de 8 s interdita travessia",
            "20% de resistência a aliados",
            "lado protegido, raio 8 m",
        ],
        AZUL,
    )
    caixa(
        d,
        (508, 300, 892, 520),
        "Prova antes do merge",
        [
            "CI gates+rust no head exato",
            "290 testes (verify.sh OK)",
            "5/5 gates Python",
            "ACR sem bloqueadores",
        ],
        VERDE,
    )
    caixa(
        d,
        (960, 300, 1344, 520),
        "Decisão do SWE",
        [
            "merge dev → main",
            "topologia: main não é",
            "  ancestral de dev",
            "deploy é exclusivo do SWE",
        ],
        LARANJA,
    )
    for inicio, fim in [((440, 410), (508, 410)), ((892, 410), (960, 410))]:
        seta(d, inicio, fim)
    d.text(
        (56, 600),
        "Regra local: agente nunca mescla main, nunca promove dev → main, nunca faz deploy.",
        font=fonte(22),
        fill=TEXTO,
    )
    d.text(
        (56, 644),
        "O PR verde escalado é o único artefato de promoção pendente legítimo ao fechar o ciclo.",
        font=fonte(22),
        fill=TEXTO,
    )
    rodape(d)
    img.save(AQUI / "01-visao-geral.png")


def arquitetura() -> None:
    img, d = nova_tela(
        "Arquitetura envolvida — Núcleo Insurgência",
        "crates/* independentes por Cargo.toml; sim determinístico, sem ouvinte de rede",
    )
    caixa(d, (56, 320, 360, 470), "contratos", ["protocolo v1", "normalizar_pacote"], AZUL)
    caixa(d, (430, 320, 734, 470), "sim", ["regras 30 Hz", "hash SHA-256", "25 ações"], AZUL)
    caixa(d, (804, 320, 1108, 470), "metricas", ["telemetria sintética"], AZUL)
    caixa(d, (1178, 320, 1344, 470), "exportacao", ["JSON ordenado"], AZUL)
    seta(d, (360, 395), (430, 395))
    seta(d, (734, 395), (804, 395))
    caixa(
        d,
        (56, 560, 660, 720),
        "cliente (Bevy)",
        ["espelho local do sim", "HUD 12 slots", "--minimizado p/ agentes"],
        LARANJA,
    )
    caixa(
        d,
        (740, 560, 1344, 720),
        "servidor (CLI headless)",
        ["stdin → valida → tick\\thash", "sem relógio, rede ou aleatoriedade"],
        LARANJA,
    )
    seta(d, (520, 560), (560, 470))
    seta(d, (1000, 560), (600, 470))
    d.text(
        (56, 760),
        "Venue de teste: ./verify.sh (check → clippy -D warnings → nextest → fmt) + 5 gates Python no CI.",
        font=fonte(20),
        fill=SUAVE,
    )
    rodape(d)
    img.save(AQUI / "02-arquitetura.png")


if __name__ == "__main__":
    visao_geral()
    arquitetura()
    print("render ok:", AQUI)
