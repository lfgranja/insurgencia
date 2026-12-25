#!/usr/bin/env python3
"""Renderiza as mídias didáticas da spec 144 (determinístico, só PIL).

Uso: python3 docs/media/sincronia-mvp/render.py
Saída: 01-visao-geral.png, 02-arquitetura.png e 03-fluxo.png (1400x900) ao lado
deste script.

Identidade MDMV: azul #0077B6 e laranja #F77F00 sobre fundo escuro; logo canônica
horizontal em docs/media/sincronia-mvp/logo-mdmv.png.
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
        "Sincronia do MVP — 2 peers em 5 s",
        "GDD §16.3/§16.4 · o protótipo usa 2 jogadores nas 2 placas; produção=3 no Módulo base (não executado)",
    )
    caixa(
        d,
        (56, 300, 440, 570),
        "Antes (base fa9d10e)",
        [
            "exigia 3 peers distintos",
            "HUD 3 pips · '0/3'",
            "sucesso 'SINCRONIA 3/3'",
            "scaffold P3 no espelho solo",
            "rodízio 1 -> 2 -> 3",
            "2 peers não iniciavam",
        ],
        SUAVE,
    )
    seta(d, (440, 435), (460, 435))
    caixa(
        d,
        (460, 300, 900, 570),
        "Depois (spec 144)",
        [
            "SINALIZADORES_SINCRONIA = 2",
            "2 peers distintos iniciam",
            "HUD 2 pips · '0/2'",
            "sucesso 'SINCRONIA 2/2'",
            "rodízio solo 1 <-> 2",
            "scaffold P3 removido",
        ],
        VERDE,
    )
    caixa(
        d,
        (920, 300, 1344, 570),
        "Permanece",
        [
            "janela 5 s = 150 ticks",
            "gás 8/s · expulsão 3 s",
            "produção=3 em regras.cfg",
            "(motor não lê Módulo)",
            "1 peer repetindo não inicia",
            "3º peer não cria 2º desafio",
        ],
        AZUL,
    )
    caixa(
        d,
        (56, 610, 1344, 800),
        "Por que importa",
        [
            "O GDD §16.3/§16.4 fixa a redução de escala do MVP: 2 jogadores distintos nas duas placas dentro da janela de 5 s;",
            "a regra de produção (3 jogadores em 5 s) permanece no Módulo base e não é substituída.",
            "O núcleo Rust e o HUD ainda exigiam 3 — o desafio não iniciava com 2 clientes reais e o contador mostrava 3 pips.",
            "Agora a constante do sim é fonte única para lógica, testes, HUD e rodízio solo; hashes de cenários com 2 sinais mudam (esperado).",
        ],
        LARANJA,
    )
    rodape(d, "Insurgência · spec 144 · PR feature/144-sincronia-mvp · 2026-12-25")
    img.save(AQUI / "01-visao-geral.png")


def arquitetura() -> None:
    img, d = nova_tela(
        "Arquitetura tocada — sim + cliente",
        "Uma constante no sim dirige a regra, os testes e a HUD; nada muda no protocolo ou nos contratos",
    )
    caixa(
        d,
        (56, 290, 430, 500),
        "crates/sim/src/lib.rs",
        [
            "SINALIZADORES_SINCRONIA = 2",
            "registrar_sinalizacao_sincronia",
            "  len() >= constante",
            "TICKS_JANELA 150 intacto",
            "docs citam §16.3/§16.4",
        ],
        LARANJA,
    )
    seta(d, (430, 395), (490, 395))
    caixa(
        d,
        (490, 290, 900, 500),
        "crates/cliente/src/lib.rs",
        [
            "linha_sincronia_hud",
            "  x/2 e concluida (2/2)",
            "importa a constante do sim",
            "testes dos 4 estados",
            "clamp em SINALIZADORES",
        ],
        AZUL,
    )
    seta(d, (900, 395), (960, 395))
    caixa(
        d,
        (960, 290, 1344, 500),
        "crates/cliente/src/main.rs",
        [
            "medidor x/2 + 2 pips",
            "rodízio solo 1 <-> 2",
            "remove PEER_SINAL_3",
            "scaffold P2 alvo mantido",
            "modo conectado inalterado",
        ],
        VERDE,
    )
    caixa(
        d,
        (56, 520, 430, 720),
        "Testes sim/rede",
        [
            "2 sinais iniciam",
            "repetido não inicia",
            "3º peer não cria 2º desafio",
            "pingada: gás com 2 clientes",
        ],
        AZUL,
    )
    caixa(
        d,
        (490, 520, 900, 720),
        "Fronteira preservada",
        [
            "produção=3 em regras.cfg",
            "motor não lê Módulo",
            "specs 060/108/109 histórico",
            "sem mudança de contrato/rede",
        ],
        SUAVE,
    )
    caixa(
        d,
        (960, 520, 1344, 720),
        "Evidência",
        [
            "capturas antes/depois HUD",
            "docs/evidencias/ciclo-144",
            "verify ALL STAGES OK",
            "CI verde no head exato",
        ],
        VERDE,
    )
    caixa(
        d,
        (56, 740, 1344, 840),
        "Limites honestos",
        [
            "Capturas em cópia descartável fora do repo; LAN física em 2 máquinas e 2 janelas humanas seguem [NV].",
        ],
        LARANJA,
    )
    rodape(d, "Insurgência · spec 144 · SINALIZADORES_SINCRONIA no sim e na HUD · 2026-12-25")
    img.save(AQUI / "02-arquitetura.png")


def fluxo() -> None:
    img, d = nova_tela(
        "Fluxo da sincronia — janela de 5 s",
        "Dois peers distintos iniciam; entrada escalonada continua punida com gás; HUD espelha o estado",
    )
    caixa(
        d,
        (56, 290, 400, 480),
        "1. Sinal peer 1",
        [
            "janela abre: 150 ticks",
            "sinalizadores = {1}",
            "HUD aberta: x/2",
            "barra conta a janela",
        ],
        AZUL,
    )
    seta(d, (400, 385), (460, 385))
    caixa(
        d,
        (460, 290, 820, 480),
        "2. Peer 2 (<5 s)",
        [
            "len == SINALIZADORES (2)",
            "inicia desafio e emite sinal",
            "limpa sinais; janela = 0",
            "latch sucesso: SINCRONIA 2/2",
        ],
        VERDE,
    )
    seta(d, (820, 385), (880, 385))
    caixa(
        d,
        (880, 290, 1344, 480),
        "3. Terceiro peer",
        [
            "abre nova janela sozinho",
            "não inicia segundo desafio",
            "len = 1 na nova janela",
            "contador segue em 1 iniciada",
        ],
        LARANJA,
    )
    caixa(
        d,
        (56, 510, 430, 700),
        "Falha escalonada",
        [
            "janela expira com 1 sinal",
            "memória = 150 ticks",
            "próximo sinal -> gás 8/s",
            "expulsão em 3 s; 0 desafios",
        ],
        LARANJA,
    )
    caixa(
        d,
        (490, 510, 900, 700),
        "Estados do medidor",
        [
            "aberta: SINCRONIA {n}/2",
            "sucesso: SINCRONIA 2/2",
            "falha: SINCRONIA FALHOU",
            "2 pips (antes eram 3)",
        ],
        AZUL,
    )
    caixa(
        d,
        (960, 510, 1344, 700),
        "Espelho solo",
        [
            "Espaço alterna 1 <-> 2",
            "P2 alvo é o 2º sinalizador",
            "P3 de sinal removido",
            "conectado: peer do link",
        ],
        VERDE,
    )
    caixa(
        d,
        (56, 730, 1344, 845),
        "Limites honestos",
        [
            "Capturas headless sem janela: harness descartável dispara 2 sinais reais (antes 3); HUD só com desafio/latch.",
            "LAN física em 2 máquinas e 2 janelas humanas seguem [NV].",
        ],
        LARANJA,
    )
    rodape(d, "Insurgência · spec 144 · fluxo de início, excedente, penalidade e HUD")
    img.save(AQUI / "03-fluxo.png")


if __name__ == "__main__":
    visao_geral()
    arquitetura()
    fluxo()
    print("ok")
