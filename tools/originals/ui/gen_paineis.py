#!/usr/bin/env python3
"""Paineis/botoes 9-slice via PIL (briefings 013/014/016/017/022). Stdlib+Pillow.

Tokens: assets/core/ui/tokens.json tema padrao (A). Sem texto embutido nas
imagens (WCAG 1.4.5): rotulo e sempre Text vivo do cliente. Foco = contorno
duplo (foco + foco-duplo), nunca so cor; desabilitado = dessaturado + cadeado.
Margens 9-slice registradas em paineis/README.md.
"""
import pathlib

from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = ROOT / "assets/core/ui/paineis"

PAINEL = (33, 29, 24, 255)        # #211D18
ELEVADO = (44, 38, 32, 255)       # #2C2620
BORDA = (156, 143, 120, 255)      # #9C8F78
OSSO = (242, 234, 216, 255)       # #F2EAD8
TERRA = (143, 78, 32, 255)        # primario normal (derivado de selecao escurecido p/ >=4.5:1 com texto osso)
TERRA_HOVER = (168, 96, 40, 255)
TERRA_PRESS = (116, 64, 27, 255)
DESTR = (142, 47, 36, 255)        # destrutivo normal
DESTR_HOVER = (166, 58, 45, 255)
DESTR_PRESS = (116, 38, 30, 255)
DESAB_FILL = (74, 66, 56, 255)
DESAB_GRAF = (138, 126, 104, 255) # #8A7E68
FOCO = (255, 201, 77, 255)        # #FFC94D
HOVER_FILL = (125, 106, 82, 255)  # #7D6A52 (token hover)
TRILHO = (69, 60, 49, 255)        # #453C31
ERRO = (232, 100, 79, 255)        # #E8644F
ACENTO = (224, 123, 57, 255)      # #E07B39


def canvas(w, h, fill=(0, 0, 0, 0)):
    return Image.new("RGBA", (w, h), fill)


def rr(d, box, r, fill=None, outline=None, width=1):
    d.rounded_rectangle(box, radius=r, fill=fill, outline=outline, width=width)


def lock(d, cx, cy, s, fill):
    d.rounded_rectangle([cx - s, cy, cx + s, cy + s * 1.15], radius=6, fill=fill)
    d.arc([cx - s * 0.62, cy - s * 0.95, cx + s * 0.62, cy + s * 0.35], 180, 360,
          fill=fill, width=max(4, s // 4))
    d.ellipse([cx - 5, cy + s * 0.38, cx + 5, cy + s * 0.62], fill=PAINEL)


def painel(w=256, h=256, alerta=False):
    im = canvas(w, h)
    d = ImageDraw.Draw(im)
    if alerta:
        rr(d, [3, 3, w - 4, h - 4], 18, fill=PAINEL, outline=ERRO, width=6)
        rr(d, [17, 17, w - 18, h - 18], 12, outline=BORDA, width=5)
    else:
        rr(d, [3, 3, w - 4, h - 4], 18, fill=ELEVADO, outline=BORDA, width=6)
        rr(d, [12, 12, w - 13, h - 13], 12, outline=(0, 0, 0, 60), width=3)
    return im


def botao(fill, border, estado):
    w, h = 256, 128
    im = canvas(w, h)
    d = ImageDraw.Draw(im)
    if estado == "pressionado":
        rr(d, [10, 12, w - 11, h - 11], 14, fill=fill, outline=border, width=5)
        d.line([16, 20, w - 16, 20], fill=(0, 0, 0, 110), width=6)
    elif estado == "foco":
        rr(d, [3, 3, w - 4, h - 4], 16, outline=FOCO, width=7)
        rr(d, [13, 13, w - 14, h - 14], 12, fill=fill, outline=OSSO, width=5)
    elif estado == "desabilitado":
        rr(d, [6, 6, w - 7, h - 7], 14, fill=fill, outline=border, width=5)
        lock(d, w // 2, h // 2 - 16, 17, DESAB_GRAF)
    else:
        rr(d, [6, 6, w - 7, h - 7], 14, fill=fill, outline=border, width=5)
    return im


def slot(ult=False):
    w = h = 256
    im = canvas(w, h)
    d = ImageDraw.Draw(im)
    rr(d, [4, 4, w - 5, h - 5], 22, fill=ELEVADO, outline=OSSO, width=9)
    rr(d, [20, 20, w - 21, h - 21], 14, fill=PAINEL, outline=BORDA, width=4)
    rr(d, [20, 20, w - 21, h - 21], 14, outline=(255, 255, 255, 36), width=2)
    if ult:
        d.polygon([(w - 58, 4), (w - 4, 4), (w - 4, 58)], fill=ACENTO)
        rr(d, [4, 4, w - 5, h - 5], 22, outline=ACENTO, width=4)
    return im


def barra(preenchidos=3):
    w, h = 512, 128
    im = canvas(w, h)
    d = ImageDraw.Draw(im)
    rr(d, [4, 14, w - 5, h - 15], 20, fill=TRILHO, outline=BORDA, width=6)
    x0, x1, y0, y1 = 22, w - 22, 32, h - 32
    seg_w = (x1 - x0) / 10
    for i in range(10):
        sx0 = x0 + i * seg_w + 4
        sx1 = x0 + (i + 1) * seg_w - 4
        rr(d, [sx0, y0, sx1, y1], 8, fill=ACENTO if i < preenchidos else PAINEL,
           outline=(242, 234, 216, 90), width=2)
    return im


def rachadura():
    w, h = 512, 128
    im = canvas(w, h)
    d = ImageDraw.Draw(im)
    pts = [(70, 18), (150, 62), (205, 34), (300, 84), (350, 52), (445, 92)]
    d.line(pts, fill=ERRO, width=13, joint="curve")
    d.line([(205, 34), (230, 92)], fill=ERRO, width=10)
    d.line([(350, 52), (330, 104)], fill=ERRO, width=10)
    return im


def legenda(alpha_fill, borda):
    w, h = 512, 128
    im = canvas(w, h)
    d = ImageDraw.Draw(im)
    rr(d, [3, 3, w - 4, h - 4], 14, fill=alpha_fill, outline=borda, width=5)
    return im


def painel_recursos():
    w, h = 256, 384
    im = painel(w, h)
    d = ImageDraw.Draw(im)
    for i in range(3):
        y = 92 + i * 96
        rr(d, [22, y, w - 23, y + 44], 10, outline=BORDA, width=4)
    return im


def fundo_modal():
    return canvas(256, 256, fill=(20, 18, 16, 179))  # 70% sobre o mundo


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    arquivos = {}
    arquivos["painel.png"] = painel()
    arquivos["painel-alerta.png"] = painel(alerta=True)
    arquivos["fundo-modal.png"] = fundo_modal()
    arquivos["painel-recursos.png"] = painel_recursos()
    variantes = {
        "primario": (TERRA, TERRA_HOVER, TERRA, TERRA_PRESS, DESAB_FILL),
        "secundario": (ELEVADO, HOVER_FILL, ELEVADO, PAINEL, DESAB_FILL),
        "destrutivo": (DESTR, DESTR_HOVER, DESTR, DESTR_PRESS, DESAB_FILL),
    }
    estados = ["normal", "hover", "foco", "pressionado", "desabilitado"]
    for nome, fills in variantes.items():
        borda_padrao = OSSO if nome != "secundario" else BORDA
        for est, fill in zip(estados, fills):
            borda = borda_padrao if est != "desabilitado" else DESAB_GRAF
            if est == "pressionado":
                borda = OSSO
            arquivos[f"botao-{nome}-{est}.png"] = botao(fill, borda, est)
    arquivos["slot-qwer.png"] = slot(ult=False)
    arquivos["slot-ult.png"] = slot(ult=True)
    arquivos["barra-canalizacao.png"] = barra(3)
    arquivos["barra-canalizacao-vazia.png"] = barra(0)
    arquivos["barra-canalizacao-cheia.png"] = barra(10)
    arquivos["barra-rachadura.png"] = rachadura()
    arquivos["legenda-opaco.png"] = legenda((20, 18, 16, 255), BORDA)
    arquivos["legenda-60.png"] = legenda((20, 18, 16, 153), BORDA)
    arquivos["legenda-transparente.png"] = legenda((20, 18, 16, 36), OSSO)
    for nome, im in arquivos.items():
        im.save(OUT / nome)
    print(f"paineis: {len(arquivos)} arquivos -> {OUT}")
    for nome in sorted(arquivos):
        print(f"  {nome} {arquivos[nome].size}")


if __name__ == "__main__":
    main()
