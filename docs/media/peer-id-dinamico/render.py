#!/usr/bin/env python3
"""Renderiza as mídias didáticas da spec 141 (determinístico, só PIL).

Uso: python3 docs/media/peer-id-dinamico/render.py
Saída: 01-visao-geral.png, 02-arquitetura.png e 03-fluxo.png (1400x900) ao lado
deste script.

Identidade MDMV: azul #0077B6 e laranja #F77F00 sobre fundo escuro; logo canônica
horizontal em docs/media/peer-id-dinamico/logo-mdmv.png.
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
        "PEER_ID dinâmico — o cliente conectado usa o id do link",
        "Spec 141 · ressalva (ii) do ROADMAP · o servidor atribui a identidade pelo link",
    )
    caixa(
        d,
        (56, 300, 440, 560),
        "Antes",
        [
            "const PEER_ID = 1 no cliente",
            "2ª janela conectada recebe id 2",
            "mas lê/move o jogador 1",
            "câmera e HUD do peer errado",
            "Espaço valida contra o peer 1",
        ],
        SUAVE,
    )
    seta(d, (452, 430), (496, 430))
    caixa(
        d,
        (508, 300, 892, 560),
        "Depois",
        [
            "ClienteRede::id() expõe o link",
            "EspectadorCompartilhado::id()",
            "recurso Bevy PeerLocal(u64)",
            "solo = 1; conectado = BemVindo",
            "comandos/mover/HUD usam peer.0",
        ],
        VERDE,
    )
    caixa(
        d,
        (960, 300, 1344, 560),
        "O que não muda",
        [
            "sim e contratos intactos",
            "PROTOCOL_VERSION = 1",
            "VERSAO_REDE = 2",
            "GDD/ADR/CI intactos",
            "payload nunca escolhe id",
        ],
        AZUL,
    )
    caixa(
        d,
        (56, 600, 1344, 760),
        "Por que importa",
        [
            "O servidor atribui o peer_id pelo link (BemVindo). Com o id fixo em 1, uma segunda janela gráfica",
            "conectada controlava o jogador errado e a sincronia (Espaço) não fechava com 2 peers.",
        ],
        LARANJA,
    )
    rodape(d, "Insurgência · spec 141 · PR feature/141-peer-id-dinamico · 2026-12-24")
    img.save(AQUI / "01-visao-geral.png")


def arquitetura() -> None:
    img, d = nova_tela(
        "Arquitetura tocada — rede + cliente",
        "A identidade do link flui do servidor ao recurso Bevy; sim e contratos não mudam",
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
        ["AtomicU64 id", "id() -> u64", "atualizado na thread"],
        VERDE,
    )
    seta(d, (1152, 470), (1152, 520))
    caixa(
        d,
        (960, 530, 1344, 720),
        "PeerLocal(u64) em cliente",
        ["default = PEER_ID_PADRAO (1)", "sincronizar_rede grava id>0", "sistemas: peer.0", "helpers: peer_id"],
        AZUL,
    )
    seta(d, (960, 625), (900, 625))
    caixa(
        d,
        (490, 530, 900, 720),
        "Consumidores no cliente",
        ["comandos (seq/request_id)", "mover / câmera / HUD", "canalização e molduras", "fila de rede"],
        LARANJA,
    )
    caixa(
        d,
        (56, 530, 430, 720),
        "Fora do escopo",
        ["crates/sim", "crates/contratos", "PROTOCOL_VERSION", "GDD e ADRs"],
        SUAVE,
    )
    rodape(d, "Insurgência · spec 141 · fluxo da identidade do link (sem mudança no protocolo)")
    img.save(AQUI / "02-arquitetura.png")


def fluxo() -> None:
    img, d = nova_tela(
        "Fluxo em 2 clientes conectados",
        "Cada link recebe seu id no BemVindo; cada janela opera o próprio jogador",
    )
    caixa(
        d,
        (56, 300, 400, 430),
        "1. Conexão",
        ["Ola { versao }", "servidor atribui 1 e 2"],
        AZUL,
    )
    seta(d, (400, 365), (450, 365))
    caixa(
        d,
        (460, 300, 820, 430),
        "2. BemVindo",
        ["id=1 ou id=2 pelo link", "nunca vem do payload"],
        LARANJA,
    )
    seta(d, (820, 365), (870, 365))
    caixa(
        d,
        (880, 300, 1344, 430),
        "3. Espectador",
        ["thread guarda AtomicU64", "id() = 0 ate o BemVindo"],
        VERDE,
    )
    seta(d, (1112, 430), (1112, 490))
    caixa(
        d,
        (880, 500, 1344, 630),
        "4. sincronizar_rede",
        ["atribuido > 0 -> peer.0 = id", "espelho do Mundo aplicado"],
        AZUL,
    )
    seta(d, (880, 565), (820, 565))
    caixa(
        d,
        (460, 500, 820, 630),
        "5. Sistemas Bevy",
        ["mover/ataque usam peer.0", "HUD le [peer.0]"],
        LARANJA,
    )
    seta(d, (460, 565), (400, 565))
    caixa(
        d,
        (56, 500, 400, 630),
        "6. Solo",
        ["PeerLocal = PEER_ID_PADRAO", "comportamento identico"],
        SUAVE,
    )
    caixa(
        d,
        (56, 670, 1344, 790),
        "Números e limites",
        [
            "Protocolo: VERSAO_REDE = 2 · PROTOCOL_VERSION = 1 (sem mudanca) · dois clientes = ids 1 e 2",
            "Sem mudança em sim/contratos/GDD; LAN física em 2 maquinas e 2 janelas humanas seguem [NV].",
        ],
        LARANJA,
    )
    rodape(d, "Insurgência · spec 141 · fluxo da identidade atribuída pelo link")
    img.save(AQUI / "03-fluxo.png")


if __name__ == "__main__":
    visao_geral()
    arquitetura()
    fluxo()
    print("ok")
