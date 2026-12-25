#!/usr/bin/env python3
"""Renderiza as mídias didáticas da promoção da spec 144 (determinístico, PIL).

Uso: python3 docs/media/promocao-sincronia-mvp-144/render.py
Saída: 01-visao-geral.png e 02-arquitetura.png (1400x900) ao lado deste script.

Identidade MDMV: azul #0077B6 e laranja #F77F00 sobre fundo escuro; logo canônica
horizontal em docs/media/promocao-sincronia-mvp-144/logo-mdmv.png.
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

FONTE_DIR = AQUI.parents[2] / "assets/fonts/NotoSans-Regular.ttf"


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
        d.text((x0 + 18, y0 + 58 + i * 29), linha, font=fonte(20), fill=TEXTO)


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


def rodape(d: ImageDraw.ImageDraw, texto: str) -> None:
    d.text((56, ALTURA - 46), texto, font=fonte(18), fill=SUAVE)


def visao_geral() -> None:
    img, d = nova_tela(
        "Promoção 144 — sincronia do MVP com 2 peers",
        "dev -> main · SINALIZADORES_SINCRONIA = 2 no sim/HUD; produção=3 permanece no Módulo base (não executado)",
    )
    caixa(
        d,
        (56, 300, 450, 590),
        "Entrou na promoção",
        [
            "SINALIZADORES_SINCRONIA = 2",
            "registrar_sinalizacao usa 2",
            "HUD x/2 + 2 pips",
            "rodízio solo 1 <-> 2",
            "P3 removido do espelho",
            "capturas antes/depois + mídia",
        ],
        AZUL,
    )
    caixa(
        d,
        (475, 300, 905, 590),
        "Prova",
        [
            "PR #328 CI 4/4 verde",
            "  changes/gates/rust/rust-gate",
            "  head exato dd19424",
            "verify ALL STAGES OK",
            "  452 passed, 1 skipped",
            "ACR APPROVE (advisory)",
            "6/6 gates Python PASS",
        ],
        VERDE,
    )
    caixa(
        d,
        (930, 300, 1344, 590),
        "Fica ao SWE",
        [
            "merge em main (Tier 4)",
            "  deploy pelo merge",
            "produção=3 no Módulo base",
            "LAN física 2 máquinas [NV]",
            "2 janelas humanas [NV]",
            "resize/HiDPI [NV]",
            "rollback: git revert",
        ],
        LARANJA,
    )
    caixa(
        d,
        (56, 610, 1344, 815),
        "Por que importa",
        [
            "O GDD §16.3/§16.4 fixa 2 jogadores distintos nas 2 placas em 5 s no MVP;",
            "produção=3 segue em modulos/base/regras.cfg, não executado pelo motor.",
            "O núcleo e o HUD exigiam 3; agora 2 peers iniciam, 1 repetindo ou 3º excedente não criam novo desafio;",
            "janela de 5 s e gás ficam intactos; hashes com 2 sinais mudam, sem sha256 dourado em testes.",
            "Mídia em docs/media/sincronia-mvp e capturas em docs/evidencias/ciclo-144-sincronia-mvp (1400×900).",
        ],
        LARANJA,
    )
    rodape(d, "Insurgência · promoção 144 · PR #328 merge c3b3336 · dev -> main · 2026-12-25")
    img.save(AQUI / "01-visao-geral.png")


def arquitetura() -> None:
    img, d = nova_tela(
        "Arquitetura da promoção — sim + cliente",
        "Uma constante no sim dirige regra, testes e HUD; reconciliação main 7de0cb3 -> dev 643bd06",
    )
    caixa(
        d,
        (56, 290, 430, 500),
        "sim/lib.rs",
        [
            "SINALIZADORES_SINCRONIA = 2",
            "len() >= constante",
            "TICKS_JANELA 150 intacto",
            "docs GDD §16.3/§16.4",
            "produção=3 no Módulo",
        ],
        LARANJA,
    )
    seta(d, (430, 395), (490, 395))
    caixa(
        d,
        (490, 290, 900, 500),
        "cliente/lib.rs",
        [
            "linha_sincronia_hud x/2",
            "concluida (2/2)",
            "clamp pela constante",
            "testes dos 4 estados",
            "importa do sim",
        ],
        AZUL,
    )
    seta(d, (900, 395), (960, 395))
    caixa(
        d,
        (960, 290, 1344, 500),
        "cliente/main.rs",
        [
            "medidor x/2 + 2 pips",
            "rodízio solo 1 <-> 2",
            "remove PEER_SINAL_3",
            "P2 alvo mantido",
            "conectado inalterado",
        ],
        VERDE,
    )
    caixa(
        d,
        (56, 520, 430, 720),
        "Testes sim/rede",
        [
            "2 sinais iniciam",
            "repetido/espaçado/3º peer",
            "pingada: gás com 2 clientes",
            "452 passed no gate",
        ],
        AZUL,
    )
    caixa(
        d,
        (490, 520, 900, 720),
        "Reconciliação",
        [
            "origin/main 7de0cb3",
            "merge em dev = 643bd06",
            "main ancestral de dev",
            "mídia da promoção junto",
        ],
        SUAVE,
    )
    caixa(
        d,
        (960, 520, 1344, 720),
        "Evidência",
        [
            "hud-antes.png 3/3 + 3 pips",
            "hud-depois.png 2/2 + 2 pips",
            "venue headless sem janela",
            "verify + CI verdes",
        ],
        VERDE,
    )
    caixa(
        d,
        (56, 740, 1344, 840),
        "Limites honestos",
        [
            "Limites: produção=3 não é executada pelo motor; LAN física/2 janelas [NV]; capturas UI-only descartáveis.",
        ],
        LARANJA,
    )
    rodape(d, "Insurgência · promoção 144 · sincronia do MVP (2 peers) · 2026-12-25")
    img.save(AQUI / "02-arquitetura.png")


if __name__ == "__main__":
    visao_geral()
    arquitetura()
    print("ok")
