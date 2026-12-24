#!/usr/bin/env python3
"""Renderiza as mídias didáticas da promoção da spec 143 (determinístico, PIL).

Uso: python3 docs/media/promocao-hash-modulo-cliente-143/render.py
Saída: 01-visao-geral.png e 02-arquitetura.png (1400x900) ao lado deste script.

Identidade MDMV: azul #0077B6 e laranja #F77F00 sobre fundo escuro; logo canônica
horizontal em docs/media/promocao-hash-modulo-cliente-143/logo-mdmv.png.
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
    tam_titulo: int = 26,
    tam_texto: int = 20,
) -> None:
    x0, y0, x1, y1 = xy
    d.rounded_rectangle(xy, radius=14, fill=PAINEL, outline=cor, width=3)
    d.text((x0 + 18, y0 + 14), titulo, font=fonte(tam_titulo), fill=cor)
    for i, linha in enumerate(linhas):
        d.text((x0 + 18, y0 + 58 + i * 29), linha, font=fonte(tam_texto), fill=TEXTO)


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
        "Promoção 143 — --hash-modulo no cliente conectado",
        "dev -> main · o cliente Bevy apresenta o hash de Módulo na Ola (fecha a fronteira da spec 142)",
    )
    caixa(
        d,
        (56, 300, 450, 580),
        "Entrou na promoção",
        [
            "spec 143: --hash-modulo",
            "EspectadorCompartilhado:",
            "  novo_com_fila_hash",
            "ClienteRede:",
            "  definir_hash_modulo antes do loop",
            "2 testes novos + 8 asserções",
            "reconciliação main + mídia",
        ],
        AZUL,
    )
    caixa(
        d,
        (475, 300, 905, 580),
        "Prova",
        [
            "PR #325 CI 4/4 verde",
            "  changes/gates/rust/rust-gate",
            "  head exato 84c6255",
            "verify.sh ALL STAGES OK",
            "  448 passed, 1 skipped",
            "ACR APPROVE (advisory)",
            "6/6 gates Python PASS",
        ],
        VERDE,
    )
    caixa(
        d,
        (930, 300, 1344, 580),
        "Fica ao SWE",
        [
            "merge em main (Tier 4)",
            "  deploy disparado pelo merge",
            "LAN física 2 máquinas [NV]",
            "2 janelas humanas [NV]",
            "resize/HiDPI [NV]",
            "profiling de frame [NV]",
            "rollback: git revert",
        ],
        LARANJA,
    )
    caixa(
        d,
        (56, 610, 1344, 800),
        "Por que importa",
        [
            "O servidor de rede pode exigir o hash do Módulo (spec 142) e recusar com 'modulo divergente' quem não o apresenta.",
            "Sem a flag no cliente gráfico, o cliente conectado via --servidor era recusado; agora --hash-modulo leva o valor na Ola",
            "antes do primeiro tick. Sem a flag (ou valor inválido: aviso em stderr), o comportamento atual (None) é preservado.",
            "O cliente não valida contrato nem carrega Módulo: quem julga continua sendo o servidor (exigir_hash_modulo).",
        ],
        AZUL,
    )
    rodape(
        d,
        "Insurgência · promoção 143 · PR #325 merge 6b9060f · dev -> main · 2026-12-24",
    )
    img.save(AQUI / "01-visao-geral.png")


def arquitetura() -> None:
    img, d = nova_tela(
        "Arquitetura da promoção — cliente + rede",
        "Diff levado a main: flag de CLI -> espectador -> Ola.hash_modulo; sim/contratos/protocolo intactos",
    )
    caixa(
        d,
        (56, 290, 430, 500),
        "cliente/main.rs",
        [
            "argumento_hash_modulo_de",
            "--hash-modulo <h> / =<h>",
            "vazio/ausente/--: aviso + None",
            "conectar_servidor -> espectador",
            "teste com 8 asserções",
        ],
        AZUL,
    )
    seta(d, (430, 395), (480, 395))
    caixa(
        d,
        (490, 290, 900, 500),
        "rede/espectador.rs",
        [
            "novo_com_fila_hash",
            "com_fila(..., hash_modulo)",
            "definir_hash_modulo na thread",
            "antes de pronto/loop",
            "novo/novo_com_fila = None",
        ],
        LARANJA,
    )
    seta(d, (900, 395), (950, 395))
    caixa(
        d,
        (960, 290, 1344, 500),
        "Ola na rede (142)",
        [
            "versao = 2",
            "hash_modulo = Some(h)",
            "servidor compara exigido",
            "igual: BemVindo + ticks",
            "recusa: modulo divergente",
        ],
        VERDE,
    )
    caixa(
        d,
        (56, 520, 430, 700),
        "Reconciliação",
        [
            "origin/main 17506a0",
            "merge em dev = 81a312d",
            "main ancestral de dev",
            "mídia da promoção junto",
        ],
        SUAVE,
    )
    caixa(
        d,
        (490, 520, 900, 700),
        "Provas nos testes",
        [
            "hash_modulo_aceita_as_duas_formas",
            "espectador_com_hash_de_modulo",
            "  _dirige_servidor_que_exige",
            "448 passed / 1 skipped",
        ],
        VERDE,
    )
    caixa(
        d,
        (960, 520, 1344, 700),
        "Fora do escopo",
        [
            "sincronia MVP 2 peers",
            "9 ações sem tecla/HUD",
            "LAN física/2 janelas [NV]",
            "deploy é Tier 4 (SWE)",
        ],
        SUAVE,
    )
    caixa(
        d,
        (56, 720, 1344, 840),
        "Limites honestos",
        [
            "A flag apenas apresenta o hash; não carrega Módulo nem valida contrato — a decisão continua no servidor.",
            "Rollback: git revert do squash 6b9060f e do merge 81a312d; sem estado persistido.",
        ],
        LARANJA,
    )
    rodape(
        d,
        "Insurgência · promoção 143 · handshake do cliente conectado (--hash-modulo -> Ola) · 2026-12-24",
    )
    img.save(AQUI / "02-arquitetura.png")


if __name__ == "__main__":
    visao_geral()
    arquitetura()
    print("ok")
