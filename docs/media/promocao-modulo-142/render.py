#!/usr/bin/env python3
"""Renderiza as mídias didáticas da promoção da spec 142 (determinístico, PIL).

Uso: python3 docs/media/promocao-modulo-142/render.py
Saída: 01-visao-geral.png e 02-arquitetura.png (1400x900) ao lado deste script.

Identidade MDMV: azul #0077B6 e laranja #F77F00 sobre fundo escuro; logo canônica
horizontal em docs/media/promocao-modulo-142/logo-mdmv.png.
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


def rodape(d: ImageDraw.ImageDraw, texto: str) -> None:
    d.text((56, ALTURA - 46), texto, font=fonte(18), fill=SUAVE)


def visao_geral() -> None:
    img, d = nova_tela(
        "Promoção 142 — hash de Módulo no handshake UDP",
        "dev -> main: a Ola apresenta o content_hash do Módulo e o servidor recusa divergente/ausente",
    )
    caixa(
        d,
        (56, 300, 440, 560),
        "Antes",
        [
            "Ola { versao: 2 }",
            "sem hash de Módulo",
            "servidor aceita qualquer",
            "cliente sem Módulo entra",
            "hash só no CLI --modulo",
        ],
        SUAVE,
    )
    seta(d, (452, 430), (496, 430))
    caixa(
        d,
        (508, 300, 892, 560),
        "Depois",
        [
            "Ola { versao, hash_modulo }",
            "serde default compatível",
            "exigir_hash_modulo no servidor",
            "hash igual: BemVindo/ticks",
            "recusa estável modulo divergente",
        ],
        VERDE,
    )
    caixa(
        d,
        (960, 300, 1344, 560),
        "Prova antes do merge",
        [
            "CI verde no head exato (#322)",
            "verify.sh ALL STAGES OK",
            "446 testes (1 skipped)",
            "ACR APPROVE",
            "6/6 gates Python PASS",
        ],
        AZUL,
    )
    caixa(
        d,
        (56, 600, 1344, 760),
        "O que muda no jogo",
        [
            "Clientes com Módulos diferentes (ou sem Módulo) deixam de dividir a mesma partida: o servidor só",
            "atribui identidade e replica ticks quando o hash apresentado coincide com o esperado na Ola.",
        ],
        LARANJA,
    )
    rodape(d, "Insurgência · spec 142 · PR #322 + reconciliação 142 · 2026-12-24")
    img.save(AQUI / "01-visao-geral.png")


def arquitetura() -> None:
    img, d = nova_tela(
        "Arquitetura da promoção — crates/rede",
        "Protocolo + handshake; sim, contratos e VERSAO_REDE ficam intactos",
    )
    caixa(
        d,
        (56, 300, 430, 470),
        "protocolo.rs",
        ["MensagemCliente::Ola", "versao: u8", "hash_modulo: Option<String>"],
        AZUL,
    )
    seta(d, (430, 385), (480, 385))
    caixa(
        d,
        (490, 300, 900, 470),
        "ServidorRede",
        ["exigir_hash_modulo", "checa na Ola", "recusados + Recusa"],
        LARANJA,
    )
    seta(d, (900, 385), (950, 385))
    caixa(
        d,
        (960, 300, 1344, 470),
        "ClienteRede",
        ["definir_hash_modulo", "Ola envia o hash", "Recusa encerra"],
        VERDE,
    )
    caixa(
        d,
        (56, 520, 430, 700),
        "Fora do escopo",
        ["crates/sim e contratos", "cliente Bevy sem flag", "VERSAO_REDE = 2", "GDD/ADR/CI"],
        SUAVE,
    )
    caixa(
        d,
        (490, 520, 900, 700),
        "Recusa",
        ["RECUSA_MODULO_DIVERGENTE", "'modulo divergente'", "sem BemVindo/ticks", "link em recusados"],
        LARANJA,
    )
    caixa(
        d,
        (960, 520, 1344, 700),
        "Compatibilidade",
        ["serde(default) na Ola", "exigir = None: aberto", "clientes antigos = None"],
        AZUL,
    )
    rodape(d, "Insurgência · promoção 142 · fluxo do hash de Módulo (sem mudança no sim)")
    img.save(AQUI / "02-arquitetura.png")


if __name__ == "__main__":
    visao_geral()
    arquitetura()
    print("ok")
