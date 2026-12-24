#!/usr/bin/env python3
"""Renderiza as mídias didáticas da spec 143 (determinístico, só PIL).

Uso: python3 docs/media/hash-modulo-cliente/render.py
Saída: 01-visao-geral.png, 02-arquitetura.png e 03-fluxo.png (1400x900) ao lado
deste script.

Identidade MDMV: azul #0077B6 e laranja #F77F00 sobre fundo escuro; logo canônica
horizontal em docs/media/hash-modulo-cliente/logo-mdmv.png.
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
        "Cliente conectado com --hash-modulo",
        "Spec 143 · o cliente Bevy apresenta o content_hash do Módulo na Ola do handshake",
    )
    caixa(
        d,
        (56, 300, 440, 560),
        "Antes",
        [
            "espectador sem hash",
            "Ola { versao, None }",
            "servidor exigindo hash",
            "Recusa modulo divergente",
            "cliente Bevy sem saida",
        ],
        SUAVE,
    )
    seta(d, (452, 430), (496, 430))
    caixa(
        d,
        (508, 300, 892, 560),
        "Depois",
        [
            "--hash-modulo <valor>",
            "ou --hash-modulo=<valor>",
            "EspectadorCompartilhado",
            "novo_com_fila_hash",
            "definir_hash_modulo na thread",
        ],
        VERDE,
    )
    caixa(
        d,
        (960, 300, 1344, 560),
        "Cuidados",
        [
            "sem flag: None (atual)",
            "valor vazio/ausente: aviso",
            "e cai no comportamento atual",
            "novo/novo_com_fila intactos",
            "sim/contratos sem mudanca",
        ],
        AZUL,
    )
    caixa(
        d,
        (56, 600, 1344, 760),
        "Por que importa",
        [
            "O servidor de rede pode exigir o hash do Modulo (spec 142). Sem a flag no cliente grafico,",
            "o cliente conectado via --servidor era recusado com modulo divergente.",
        ],
        LARANJA,
    )
    rodape(d, "Insurgência · spec 143 · PR feature/143-hash-modulo-cliente · 2026-12-24")
    img.save(AQUI / "01-visao-geral.png")


def arquitetura() -> None:
    img, d = nova_tela(
        "Arquitetura tocada — cliente +rede",
        "Flag de CLI -> espectador -> ClienteRede -> Ola.hash_modulo; protocolo intacto",
    )
    caixa(
        d,
        (56, 300, 430, 490),
        "argumentos do main",
        ["--servidor <addr>", "--hash-modulo <valor>", "ou --hash-modulo=<valor>", "err: aviso + None"],
        AZUL,
    )
    seta(d, (430, 395), (480, 395))
    caixa(
        d,
        (490, 300, 900, 490),
        "EspectadorCompartilhado",
        ["novo_com_fila_hash", "com_fila(..., hash)", "definir_hash antes do loop", "thread: ClienteRede"],
        LARANJA,
    )
    seta(d, (900, 395), (950, 395))
    caixa(
        d,
        (960, 300, 1344, 490),
        "ClienteRede -> Ola",
        ["definir_hash_modulo", "EstadoCliente.hash_modulo", "Ola { versao, hash_modulo }"],
        VERDE,
    )
    caixa(
        d,
        (56, 520, 430, 700),
        "Preservado",
        ["novo(servidor, ticks)", "novo_com_fila(...)", "passam None", "modo solo identico"],
        SUAVE,
    )
    caixa(
        d,
        (490, 520, 900, 700),
        "Testes",
        ["hash_modulo_aceita_as_duas_formas", "espectador_com_hash_de_modulo", "_dirige_servidor_que_exige"],
        VERDE,
    )
    caixa(
        d,
        (960, 520, 1344, 700),
        "Fora do escopo",
        ["crates/sim e contratos", "servidor handshake (142)", "GDD/ADR/CI", "LAN fisica segue [NV]"],
        SUAVE,
    )
    rodape(d, "Insurgência · spec 143 · fluxo da flag de hash de Modulo (sem mudanca no protocolo)")
    img.save(AQUI / "02-arquitetura.png")


def fluxo() -> None:
    img, d = nova_tela(
        "Fluxo do cliente conectado",
        "A identidade do link e o hash do Modulo viajam na Ola antes de qualquer tick",
    )
    caixa(
        d,
        (56, 300, 400, 450),
        "1. CLI",
        ["--servidor addr", "--hash-modulo h", "parse sem '--': Some(h)"],
        AZUL,
    )
    seta(d, (400, 375), (450, 375))
    caixa(
        d,
        (460, 300, 820, 450),
        "2. Espectador",
        ["novo_com_fila_hash(", "addr, MAX, fila, Some(h))", "thread: definir_hash_modulo(h)"],
        LARANJA,
    )
    seta(d, (820, 375), (870, 375))
    caixa(
        d,
        (880, 300, 1344, 450),
        "3. Ola na rede",
        ["versao = 2", "hash_modulo = Some(h)", "servidor compara com exigido"],
        VERDE,
    )
    seta(d, (1112, 450), (1112, 510))
    caixa(
        d,
        (880, 520, 1344, 680),
        "4a. Igual",
        ["BemVindo { id }", "ticks e espelho", "cliente Bevy segue"],
        VERDE,
    )
    seta(d, (880, 600), (820, 600))
    caixa(
        d,
        (460, 520, 820, 680),
        "4b. Divergente/ausente",
        ["Recusa modulo divergente", "recusas.push", "terminou = true"],
        LARANJA,
    )
    seta(d, (460, 600), (400, 600))
    caixa(
        d,
        (56, 520, 400, 680),
        "5. Sem a flag",
        ["hash_modulo = None", "comportamento atual", "servidor aberto aceita"],
        SUAVE,
    )
    caixa(
        d,
        (56, 720, 1344, 840),
        "Limites honestos",
        [
            "Cliente grafico nao carrega Modulo nem valida contrato: a flag apenas apresenta o hash; quem julga e o servidor.",
            "LAN fisica em 2 maquinas e 2 janelas humanas seguem [NV].",
        ],
        AZUL,
    )
    rodape(d, "Insurgência · spec 143 · handshake do cliente conectado (flag -> Ola)")
    img.save(AQUI / "03-fluxo.png")


if __name__ == "__main__":
    visao_geral()
    arquitetura()
    fluxo()
    print("ok")
