#!/usr/bin/env python3
"""Renderiza as mídias didáticas da spec 142 (determinístico, só PIL).

Uso: python3 docs/media/modulo-handshake/render.py
Saída: 01-visao-geral.png, 02-arquitetura.png e 03-fluxo.png (1400x900) ao lado
deste script.

Identidade MDMV: azul #0077B6 e laranja #F77F00 sobre fundo escuro; logo canônica
horizontal em docs/media/modulo-handshake/logo-mdmv.png.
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
        "Hash de Módulo no handshake UDP",
        "Spec 142 · ressalva (iii) do ROADMAP · a Ola apresenta o content_hash do Módulo",
    )
    caixa(
        d,
        (56, 300, 440, 560),
        "Antes",
        [
            "Ola { versao: 2 }",
            "sem hash de Módulo",
            "servidor aceita qualquer",
            "cliente sem Módulo",
            "dois Módulos na mesma partida",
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
            "serde default: cliente antigo",
            "exigir_hash_modulo no servidor",
            "hash igual: BemVindo e ticks",
            "divergente/ausente: recusa",
        ],
        VERDE,
    )
    caixa(
        d,
        (960, 300, 1344, 560),
        "Recusa estável",
        [
            "codigo = modulo divergente",
            "link em recusados",
            "sem BemVindo, sem ticks",
            "cliente registra e termina",
            "VERSAO_REDE continua 2",
        ],
        AZUL,
    )
    caixa(
        d,
        (56, 600, 1344, 760),
        "Por que importa",
        [
            "O Módulo é o contrato de regras do servidor (--modulo no CLI). No caminho UDP, sem o hash na Ola,",
            "um cliente com outro Módulo (ou nenhum) entrava na mesma partida sem ser recusado.",
        ],
        LARANJA,
    )
    rodape(d, "Insurgência · spec 142 · PR feature/142-modulo-handshake · 2026-12-24")
    img.save(AQUI / "01-visao-geral.png")


def arquitetura() -> None:
    img, d = nova_tela(
        "Arquitetura tocada — crates/rede",
        "Protocolo e handshake do cliente/servidor; sim e contratos ficam intactos",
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
        ["exigir_hash_modulo(Option)", "compara na Ola", "recusados + Recusa"],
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
        (56, 520, 470, 700),
        "Fora do escopo",
        ["sim / contratos", "cliente Bevy sem flag de Módulo", "GDD / ADR / CI", "VERSAO_REDE = 2"],
        SUAVE,
    )
    caixa(
        d,
        (530, 520, 900, 700),
        "Recusa",
        ["RECUSA_MODULO_DIVERGENTE", "'modulo divergente'", "sem BemVindo / sem ticks"],
        LARANJA,
    )
    caixa(
        d,
        (960, 520, 1344, 700),
        "Compatibilidade",
        ["serde(default) na Ola", "exigir_hash_modulo = None", "aceita ausência (atual)"],
        AZUL,
    )
    rodape(d, "Insurgência · spec 142 · fluxo do hash de Módulo na camada de rede")
    img.save(AQUI / "02-arquitetura.png")


def fluxo() -> None:
    img, d = nova_tela(
        "Fluxo do handshake com Módulo",
        "A Ola é validada em versão, hash de Módulo, token (se houver) e só então recebe identidade",
    )
    caixa(
        d,
        (56, 300, 400, 440),
        "1. Cliente envia Ola",
        ["versao = 2", "hash_modulo = Some(h)", "ou None sem Módulo"],
        AZUL,
    )
    seta(d, (400, 370), (450, 370))
    caixa(
        d,
        (460, 300, 820, 440),
        "2. Servidor valida versao",
        ["versao diferente?", "Recusa: versao de rede", "incompativel"],
        LARANJA,
    )
    seta(d, (820, 370), (870, 370))
    caixa(
        d,
        (880, 300, 1344, 440),
        "3. Hash esperado?",
        ["None: segue para token/identidade", "Some(esperado): compara com a Ola"],
        VERDE,
    )
    seta(d, (1112, 440), (1112, 500))
    caixa(
        d,
        (880, 500, 1344, 660),
        "4a. Divergente ou ausente",
        ["Recusa imediata (sem espera)", "recusados.insert(entidade)", "Recusa 'modulo divergente'"],
        LARANJA,
    )
    seta(d, (880, 580), (820, 580))
    caixa(
        d,
        (460, 500, 820, 660),
        "4b. Igual",
        ["segue para Desafio (token)", "ou atribuir_peer", "BemVindo { id }"],
        VERDE,
    )
    seta(d, (460, 580), (400, 580))
    caixa(
        d,
        (56, 500, 400, 660),
        "5. Cliente",
        ["recebe Recusa", "recusas.push", "terminou = true"],
        SUAVE,
    )
    caixa(
        d,
        (56, 700, 1344, 800),
        "Compatibilidade e limites",
        [
            "Campo opcional com #[serde(default)]: clientes antigos mandam None e so sao aceitos se o servidor nao exigir hash.",
            "Cliente Bevy (EspectadorCompartilhado) ainda nao tem flag de Modulo; LAN fisica em 2 maquinas segue [NV].",
        ],
        AZUL,
    )
    rodape(d, "Insurgência · spec 142 · validacao da Ola no servidor (sem mudanca no sim)")
    img.save(AQUI / "03-fluxo.png")


if __name__ == "__main__":
    visao_geral()
    arquitetura()
    fluxo()
    print("ok")
