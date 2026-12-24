#!/usr/bin/env python3
"""Renderiza as mídias didáticas da spec 140 (determinístico, só PIL).

Uso: python3 docs/media/ataque-forte-canalizacao/render.py
Saída: 01-visao-geral.png, 02-arquitetura.png e 03-fluxo.png (1400x900) ao lado
deste script.

Identidade MDMV: azul #0077B6 e laranja #F77F00 sobre fundo escuro; logo canônica
horizontal em docs/media/ataque-forte-canalizacao/logo-mdmv.png.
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
        "Ataque Forte — canalização de 1,2 s e recarga de 6 s",
        "Spec 140 · GDD §16.3/§16.4 · alinha o sim ao critério do MVP (números [HIPÓTESE])",
    )
    caixa(
        d,
        (56, 300, 440, 560),
        "Antes",
        [
            "atacar_forte instantâneo",
            "dano no mesmo tick",
            "0 ticks de preparo",
            "0 ticks de recarga",
            "sem recusa por recarga",
        ],
        SUAVE,
    )
    seta(d, (452, 430), (496, 430))
    caixa(
        d,
        (508, 300, 892, 560),
        "Depois",
        [
            "36 ticks de canalização (1,2 s)",
            "dano de 10 no último tick",
            "180 ticks de recarga (6 s)",
            "recusa AtaqueForteEmRecarga",
            "mover cancela a canalização",
        ],
        VERDE,
    )
    caixa(
        d,
        (960, 300, 1344, 560),
        "Consumidores",
        [
            "sim: validar + avancar_tick",
            "cliente Bevy (tecla de ataque)",
            "servidor CLI (hashes)",
            "testes de simulacao (286)",
            "hash canônico SHA-256",
        ],
        AZUL,
    )
    caixa(
        d,
        (56, 600, 1344, 760),
        "Por que importa",
        [
            "GDD §16.4: 'Ataque Forte aplica 2× o dano base após 1,2 s e fica indisponível por 6 s;",
            "o servidor recusa o uso durante a recarga.' A regra vale no núcleo determinístico e no CLI.",
        ],
        LARANJA,
    )
    rodape(d, "Insurgência · spec 140 · PR feature/140-ataque-forte-canalizacao · 2026-12-24")
    img.save(AQUI / "01-visao-geral.png")


def arquitetura() -> None:
    img, d = nova_tela(
        "Arquitetura tocada — crates/sim",
        "O núcleo segue dono das regras; rede, cliente e contratos não mudam",
    )
    caixa(
        d,
        (56, 300, 470, 470),
        "contratos (leaf)",
        ["PROTOCOL_VERSION = 1", "sem mudança"],
        SUAVE,
    )
    caixa(
        d,
        (56, 520, 470, 690),
        "sim (núcleo)",
        ["validar_ataque_forte", "aplicar_ataque", "avancar_ataques_fortes"],
        AZUL,
    )
    seta(d, (470, 605), (520, 605))
    caixa(
        d,
        (530, 300, 900, 470),
        "Jogador (estado)",
        [
            "ataque_forte_ticks: i64",
            "ataque_forte_alvo: Option<u64>",
            "ataque_forte_recarga_ticks: i64",
        ],
        LARANJA,
    )
    caixa(
        d,
        (530, 520, 900, 690),
        "CodigoRecusa",
        ["AtaqueForteEmRecarga", "'ataque forte em recarga'"],
        VERDE,
    )
    seta(d, (900, 385), (950, 385))
    caixa(
        d,
        (960, 300, 1344, 470),
        "hash_estado()",
        ["serializar_jogadores", "campos novos entram no", "SHA-256 canônico"],
        AZUL,
    )
    caixa(
        d,
        (960, 520, 1344, 690),
        "Fora do escopo",
        ["cliente/rede/contratos/GDD", "stack/CI", "sem promoção de número a cânone"],
        SUAVE,
    )
    rodape(d, "Insurgência · spec 140 · fluxo de dados do sim (sem mudança de dependências)")
    img.save(AQUI / "02-arquitetura.png")


def fluxo() -> None:
    img, d = nova_tela(
        "Fluxo do tick — atacar_forte",
        "avancar_ataques_fortes roda antes de fase_skills; o dano só sai ao completar 36 ticks",
    )
    caixa(
        d,
        (56, 300, 400, 430),
        "1. Comando aceito",
        ["validar: alvo, alcance,", "Fôlego, recarga zerada"],
        AZUL,
    )
    seta(d, (400, 365), (450, 365))
    caixa(
        d,
        (460, 300, 820, 430),
        "2. Início da canalização",
        ["debita 30 de Fôlego", "entra em combate", "alvo/ticks gravados"],
        LARANJA,
    )
    seta(d, (820, 365), (870, 365))
    caixa(
        d,
        (880, 300, 1344, 430),
        "3. 36 ticks de canalização",
        ["mover ou alvo inválido cancela", "sem dano durante o preparo"],
        VERDE,
    )
    seta(d, (1112, 430), (1112, 490))
    caixa(
        d,
        (880, 500, 1344, 630),
        "4. Conclusão",
        ["aplica DANO_ATAQUE (10)", "recarga = 180 ticks", "combate marcado"],
        AZUL,
    )
    seta(d, (880, 565), (820, 565))
    caixa(
        d,
        (460, 500, 820, 630),
        "5. Recarga",
        ["validar -> AtaqueForteEmRecarga", "por 180 ticks (6 s)"],
        SUAVE,
    )
    seta(d, (460, 565), (400, 565))
    caixa(
        d,
        (56, 500, 400, 630),
        "6. Nova tentativa",
        ["recarga zerada", "aceita de novo"],
        VERDE,
    )
    caixa(
        d,
        (56, 680, 1344, 800),
        "Números [HIPÓTESE] (30 Hz)",
        [
            "TICKS_CANALIZACAO_ATAQUE_FORTE = 36 (1,2 s) · RECARGA_ATAQUE_FORTE_TICKS = 180 (6 s)",
            "DANO_ATAQUE = 10 = 2× o dano base de 5 do protótipo · CUSTO_ATAQUE_FOLEGO = 30",
        ],
        LARANJA,
    )
    rodape(d, "Insurgência · spec 140 · fluxo de estados de atacar_forte (GDD §16.3/§16.4)")
    img.save(AQUI / "03-fluxo.png")


if __name__ == "__main__":
    visao_geral()
    arquitetura()
    fluxo()
    print("ok")
