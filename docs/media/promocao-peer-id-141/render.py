#!/usr/bin/env python3
"""Renderiza as mídias didáticas da promoção da spec 141 (determinístico, PIL).

Uso: python3 docs/media/promocao-peer-id-141/render.py
Saída: 01-visao-geral.png e 02-arquitetura.png (1400x900) ao lado deste script.

Identidade MDMV: azul #0077B6 e laranja #F77F00 sobre fundo escuro; logo canônica
horizontal em docs/media/promocao-peer-id-141/logo-mdmv.png.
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
        "Promoção 141 — PEER_ID dinâmico no cliente conectado",
        "dev -> main: identidade do peer vem do link (BemVindo) e guia comandos, HUD e Espaço",
    )
    caixa(
        d,
        (56, 300, 440, 560),
        "Antes",
        [
            "const PEER_ID = 1 no cliente",
            "2ª janela conectada (id 2)",
            "lê/move o jogador 1",
            "câmera e HUD erradas",
            "Espaço/sincronia travado",
        ],
        SUAVE,
    )
    seta(d, (452, 430), (496, 430))
    caixa(
        d,
        (508, 300, 892, 560),
        "Depois",
        [
            "ClienteRede::id() do link",
            "EspectadorCompartilhado::id()",
            "PeerLocal(u64) no Bevy",
            "solo = 1; conectado = BemVindo",
            "Espaço usa peer.0 conectado",
        ],
        VERDE,
    )
    caixa(
        d,
        (960, 300, 1344, 560),
        "Prova antes do merge",
        [
            "CI verde no head exato (#319)",
            "verify.sh ALL STAGES OK",
            "444 testes (1 skipped)",
            "ACR 2 rodadas -> APPROVE",
            "6/6 gates Python PASS",
        ],
        AZUL,
    )
    caixa(
        d,
        (56, 600, 1344, 760),
        "O que muda no jogo",
        [
            "Cada cliente conectado opera o próprio peer: comandos, movimento, HUD, rótulos das molduras,",
            "presença na ilha, marcadores do minimapa e sincronia (Espaço) seguem o id atribuído pelo link.",
        ],
        LARANJA,
    )
    rodape(d, "Insurgência · spec 141 · PR #319 + reconciliação 141 · 2026-12-24")
    img.save(AQUI / "01-visao-geral.png")


def arquitetura() -> None:
    img, d = nova_tela(
        "Arquitetura da promoção — rede + cliente",
        "Identidade do link flui do servidor ao recurso Bevy; sim e contratos não mudam",
    )
    caixa(
        d,
        (56, 300, 430, 470),
        "ServidorRede (rede)",
        ["atribuir_peer", "proximo_id += 1", "BemVindo { id }"],
        AZUL,
    )
    seta(d, (430, 385), (480, 385))
    caixa(
        d,
        (490, 300, 900, 470),
        "ClienteRede / EstadoCliente",
        ["id: Option<u64>", "ClienteRede::id()", "None antes do BemVindo"],
        LARANJA,
    )
    seta(d, (900, 385), (950, 385))
    caixa(
        d,
        (960, 300, 1344, 470),
        "EspectadorCompartilhado",
        ["AtomicU64 id (mundo antes)", "id() -> u64", "atualizado na thread"],
        VERDE,
    )
    seta(d, (1152, 470), (1152, 520))
    caixa(
        d,
        (960, 530, 1344, 720),
        "PeerLocal(u64) no cliente",
        ["default = 1 (solo)", "sincronizar_rede: id do snapshot", "sistemas: peer.0", "helpers: peer_id"],
        AZUL,
    )
    seta(d, (960, 625), (900, 625))
    caixa(
        d,
        (490, 530, 900, 720),
        "Consumidores",
        ["comandos e mover", "HUD, molduras e presença", "minimapa 1/2 e Espaço", "fila de rede"],
        LARANJA,
    )
    caixa(
        d,
        (56, 530, 430, 720),
        "Fora do escopo",
        ["crates/sim e contratos", "PROTOCOL_VERSION = 1", "VERSAO_REDE = 2", "GDD/ADR/CI"],
        SUAVE,
    )
    rodape(d, "Insurgência · promoção 141 · fluxo da identidade do link (sem mudança no protocolo)")
    img.save(AQUI / "02-arquitetura.png")


if __name__ == "__main__":
    visao_geral()
    arquitetura()
    print("ok")
