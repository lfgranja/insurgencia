#!/usr/bin/env python3
"""Rasteriza a marca 002: teste 16px, exports 2048, lockups PNG, folha de marca.

SVG -> PNG via ImageMagick `convert` (símbolo/lockups-base); composição de
folha/teste e texto de lockup PNG via PIL (fonte do sistema Noto Sans Bold,
provisória [NV até 011]). Uso: python3 tools/originals/marca/produzir_pngs_marca.py
"""
import subprocess
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parents[3]
ORIG = RAIZ / "tools/originals/marca"
EXP = RAIZ / "assets/core/ui/marca"
DOCS = RAIZ / "docs/brand"
FONTE_BOLD = "/usr/share/fonts/google-noto/NotoSans-Bold.ttf"
FONTE_REG = "/usr/share/fonts/google-noto/NotoSans-Regular.ttf"
GESSO = (242, 237, 227, 255)
GRAFITE = (35, 39, 43, 255)
TEXTO = (26, 30, 34, 255)


def converter(svg, png, largura):
    subprocess.run(["convert", "-background", "none", str(svg),
                    "-resize", f"{largura}x{largura}", str(png)], check=True)
    print(f"convert {svg.name} -> {png.name} ({largura}px)")


def recolore(img, cor):
    alfa = img.split()[3]
    saida = Image.new("RGBA", img.size, cor + (0,))
    saida.putalpha(alfa)
    return saida


def fonte(tamanho, bold=True):
    return ImageFont.truetype(FONTE_BOLD if bold else FONTE_REG, tamanho)


def texto_cabendo(draw, texto, max_largura, inicial, bold=True):
    tam = inicial
    while tam > 10:
        f = fonte(tam, bold)
        if draw.textlength(texto, font=f) <= max_largura:
            return f
        tam -= 4
    return fonte(10, bold)


def folha_teste(tmp):
    tamanhos = [16, 24, 32, 48]
    candidatas = ["a", "b", "c"]
    base = {}
    for c in candidatas:
        p = tmp / f"cand-{c}-512.png"
        converter(ORIG / f"candidata-{c}.svg", p, 512)
        base[c] = Image.open(p).convert("RGBA")
    celula, rotulo_h, titulo_h = 150, 34, 96
    larg = titulo_h + 0  # placeholder (recalculado abaixo)
    linhas = 1 + len(candidatas) * 3  # titulo + cor/mono-preto/mono-branco
    colunas = len(tamanhos)
    W = max(170 + colunas * (celula + 16) + 16, 880)
    H = titulo_h + linhas * (rotulo_h + celula + 16) + 470  # + faixa de zoom
    folha = Image.new("RGBA", (W, H), (255, 255, 255, 255))
    d = ImageDraw.Draw(folha)
    d.text((24, 14), "002 - Teste eliminatorio (tamanho real)",
           font=fonte(30), fill=TEXTO)
    d.text((24, 52), "fundos: cor=s/gesso, preto=s/branco, branco=s/grafite",
           font=fonte(20, False), fill=TEXTO)
    y = titulo_h
    for c in candidatas:
        variantes = [("cor", base[c], GESSO),
                     ("preto", recolore(base[c], (17, 17, 17)), (255, 255, 255, 255)),
                     ("branco", recolore(base[c], (255, 255, 255)), GRAFITE)]
        for nome, img, fundo in variantes:
            d.text((24, y + 8), f"{c.upper()} · {nome}", font=fonte(24), fill=TEXTO)
            for i, tam in enumerate(tamanhos):
                x = 170 + i * (celula + 16)
                tile = Image.new("RGBA", (celula, celula), fundo)
                mini = img.resize((tam, tam), Image.LANCZOS)
                tile.alpha_composite(mini, ((celula - tam) // 2, (celula - tam) // 2))
                folha.alpha_composite(tile, (x, y + rotulo_h))
                d.rectangle([x, y + rotulo_h, x + celula, y + rotulo_h + celula],
                            outline=(120, 120, 120, 255))
                d.text((x + 4, y + rotulo_h + celula + 2), f"{tam}px", font=fonte(18, False), fill=TEXTO)
            y += rotulo_h + celula + 16
    d.text((24, y + 6), "Ampliacao x8 (NEAREST) so para inspecao - nao e o criterio:", font=fonte(22), fill=TEXTO)
    y += 44
    for c in candidatas:
        d.text((24, y + 30), f"{c.upper()} 16px x8", font=fonte(20), fill=TEXTO)
        mini = base[c].resize((16, 16), Image.LANCZOS).resize((128, 128), Image.NEAREST)
        bg = Image.new("RGBA", (128, 128), GESSO)
        bg.alpha_composite(mini)
        folha.alpha_composite(bg, (170, y))
        mono = recolore(base[c], (17, 17, 17)).resize((16, 16), Image.LANCZOS).resize((128, 128), Image.NEAREST)
        bg2 = Image.new("RGBA", (128, 128), (255, 255, 255, 255))
        bg2.alpha_composite(mono)
        folha.alpha_composite(bg2, (314, y))
        d.text((454, y + 30), "cor | mono-preto", font=fonte(20, False), fill=TEXTO)
        y += 144
    destino = ORIG / "teste-16px.png"
    folha.convert("RGB").save(destino)
    print(f"folha {destino} {folha.size}")


def exports_simbolo():
    for nome in ["marca-simbolo-cor", "marca-simbolo-mono-preto", "marca-simbolo-mono-branco"]:
        converter(EXP / f"{nome}.svg", EXP / f"{nome}.png", 2048)
    converter(ORIG / "marca-simbolo-cor-escuro.svg", ORIG / "marca-simbolo-cor-escuro.png", 2048)
    converter(ORIG / "marca-simbolo-pequeno.svg", ORIG / "marca-simbolo-pequeno.png", 512)
    converter(ORIG / "marca-simbolo-pequeno-escuro.svg", ORIG / "marca-simbolo-pequeno-escuro.png", 512)


def lockup_pngs():
    textos = {"cor": (26, 30, 34, 255), "mono-preto": (17, 17, 17, 255),
              "mono-branco": (255, 255, 255, 255)}
    for tinta, cor_texto in textos.items():
        simbolo = Image.open(EXP / f"marca-simbolo-{tinta}.png").convert("RGBA")
        # horizontal 2048x512, fundo transparente
        canvas = Image.new("RGBA", (2048, 512), (0, 0, 0, 0))
        canvas.alpha_composite(simbolo.resize((512, 512), Image.LANCZOS), (0, 0))
        d = ImageDraw.Draw(canvas)
        f = texto_cabendo(d, "INSURGÊNCIA", 1380, 300)
        bbox = d.textbbox((0, 0), "INSURGÊNCIA", font=f)
        d.text((580, (512 - (bbox[3] - bbox[1])) // 2 - bbox[1]), "INSURGÊNCIA", font=f, fill=cor_texto)
        canvas.save(EXP / f"lockup-horizontal-{tinta}.png")
        print(f"lockup-horizontal-{tinta}.png fonte={f.size}")
        # empilhado 2048x2048, fundo transparente
        canvas = Image.new("RGBA", (2048, 2048), (0, 0, 0, 0))
        canvas.alpha_composite(simbolo.resize((1024, 1024), Image.LANCZOS), (512, 150))
        d = ImageDraw.Draw(canvas)
        f = texto_cabendo(d, "INSURGÊNCIA", 1750, 340)
        bbox = d.textbbox((0, 0), "INSURGÊNCIA", font=f)
        largura_texto = bbox[2] - bbox[0]
        d.text(((2048 - largura_texto) // 2 - bbox[0], 1330), "INSURGÊNCIA", font=f, fill=cor_texto)
        canvas.save(EXP / f"lockup-empilhado-{tinta}.png")
        print(f"lockup-empilhado-{tinta}.png fonte={f.size}")


def folha_de_marca():
    DOCS.mkdir(parents=True, exist_ok=True)
    W, H = 2400, 1950
    folha = Image.new("RGB", (W, H), (242, 237, 227))
    d = ImageDraw.Draw(folha)
    d.text((70, 46), "INSURGÊNCIA — Folha de marca (002)", font=fonte(64), fill=TEXTO)
    d.text((70, 132), "Símbolo: candidata A (3 ilhas + pontes para o losango central). "
                      "Texto dos lockups: PROVISÓRIO [NV até 011].", font=fonte(30, False), fill=TEXTO)
    cor = Image.open(EXP / "marca-simbolo-cor.png").convert("RGBA")
    escala = cor.resize((620, 620), Image.LANCZOS)
    folha.paste(escala, (70, 230), escala)
    d.rectangle([60, 220, 700, 860], outline=(178, 74, 40, 255), width=5)
    d.text((76, 876), "Área livre = x (altura do losango) por lado.", font=fonte(27, False), fill=TEXTO)
    for i, nome in enumerate(["marca-simbolo-mono-preto", "marca-simbolo-mono-branco"]):
        img = Image.open(EXP / f"{nome}.png").convert("RGBA").resize((280, 280), Image.LANCZOS)
        fundo = Image.new("RGBA", (300, 300), (255, 255, 255, 255) if i == 0 else GRAFITE)
        fundo.alpha_composite(img, (10, 10))
        folha.paste(fundo.convert("RGB"), (760 + i * 330, 230))
    d.text((760, 876), "Mono preto (claro) · Mono branco (escuro).", font=fonte(27, False), fill=TEXTO)
    d.text((70, 950), "Lockup horizontal (cor):", font=fonte(32), fill=TEXTO)
    lh = Image.open(EXP / "lockup-horizontal-cor.png").convert("RGBA")
    lh = lh.resize((1500, int(1500 * lh.height / lh.width)), Image.LANCZOS)
    folha.paste(lh, (70, 1005), lh)
    emp = Image.open(EXP / "lockup-empilhado-cor.png").convert("RGBA").resize((300, 300), Image.LANCZOS)
    folha.paste(emp, (70, 1450), emp)
    d.text((70, 1760), "Lockup empilhado (cor).", font=fonte(27, False), fill=TEXTO)
    proib = [
        "PROIBIÇÕES:",
        "• Não esticar, girar nem redesenhar o símbolo;",
        "• Não recolorir fora dos tokens do brief 001;",
        "• Não usar sobre foto sem área de respiro;",
        "• Não usar a cor principal sobre grafite/escuro",
        "  (usar mono-branco ou o reverso dos originais);",
        "• Não colocar texto dentro do símbolo isolado;",
        "• Mínimo: símbolo 16 px (variante pequena);",
        "  lockup horizontal: nome >= 24 px de altura.",
    ]
    y = 1450
    for linha in proib:
        d.text((420, y), linha, font=fonte(31, linha.endswith(":")), fill=TEXTO)
        y += 46
    swatches = [("#1F6B5A", "verde-água"), ("#B34A28", "terracota"),
                ("#8A5A12", "ocre"), ("#2B6B8A", "azul-água-rasa"),
                ("#23272B", "grafite"), ("#F2EDE3", "gesso")]
    x = 1560
    d.text((x, 1450), "Tokens (001):", font=fonte(32), fill=TEXTO)
    for i, (hexcor, nome) in enumerate(swatches):
        cor_rgb = tuple(int(hexcor[j:j + 2], 16) for j in (1, 3, 5))
        d.rectangle([x, 1510 + i * 60, x + 54, 1510 + i * 60 + 44], fill=cor_rgb,
                    outline=(120, 120, 120))
        d.text((x + 70, 1518 + i * 60), f"{nome} {hexcor}", font=fonte(27, False), fill=TEXTO)
    destino = DOCS / "folha-de-marca.png"
    folha.save(destino)
    folha.save(DOCS / "folha-de-marca.pdf")
    print(f"folha-de-marca {folha.size} -> PNG+PDF")


def main():
    with tempfile.TemporaryDirectory(dir="/tmp/opencode") as td:
        folha_teste(Path(td))
    exports_simbolo()
    lockup_pngs()
    folha_de_marca()
    print("OK")


if __name__ == "__main__":
    main()
