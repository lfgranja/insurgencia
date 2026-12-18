#!/usr/bin/env python3
"""Gera os mestres SVG de icones (briefings 019/020/021) e exporta PNG via ImageMagick.

Deterministico, stdlib apenas. Primitivas polygon/circle/rect/path/star simples,
viewBox 512, preenchidos em 1-2 cores, padding 8% (conteudo em 41..471).
Tamanhos PNG: 256 habilidades/itens, 128 recursos/estados/efeitos, 64 marcadores.
"""
import math
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
SVG_DIR = ROOT / "tools/originals/ui/icones"
PNG_DIR = ROOT / "assets/core/ui/icones"

P = "#F2EAD8"  # tinta osso (token texto/painel claro)
S = "#C96F2E"  # terracota (token comuna/selecao)


def pts(seq):
    return " ".join(f"{x},{y}" for x, y in seq)


def poly(points, fill):
    return f'<polygon points="{pts(points)}" fill="{fill}"/>'


def rect(x, y, w, h, fill, rx=0):
    r = f' rx="{rx}"' if rx else ""
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{fill}"{r}/>'


def circ(cx, cy, r, fill):
    return f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="{fill}"/>'


def circ_stroke(cx, cy, r, stroke, sw, dash=None, offset=0, rot=None):
    d = f' stroke-dasharray="{dash}"' if dash else ""
    o = f' stroke-dashoffset="{offset}"' if offset else ""
    t = f' transform="rotate({rot} {cx} {cy})"' if rot is not None else ""
    return (f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="none" stroke="{stroke}" '
            f'stroke-width="{sw}"{d}{o}{t}/>')


def path(d, fill="none", stroke=None, sw=0, dash=None, linejoin="round"):
    s = f' stroke="{stroke}" stroke-width="{sw}" stroke-linejoin="{linejoin}"' if stroke else ""
    da = f' stroke-dasharray="{dash}"' if dash else ""
    return f'<path d="{d}" fill="{fill}"{s}{da}/>'


def estar(cx, cy, r1, r2, n, fill, rot=-90):
    seq = []
    for i in range(2 * n):
        a = math.radians(rot + i * 180 / n)
        r = r1 if i % 2 == 0 else r2
        seq.append((round(cx + r * math.cos(a)), round(cy + r * math.sin(a))))
    return poly(seq, fill)


def gear(cx, cy, r, fill):
    return estar(cx, cy, r, r * 0.76, 8, fill) + circ(cx, cy, r * 0.34, S)


def octagon(cx, cy, r, fill=None, stroke=None, sw=0, dash=None):
    seq = []
    for i in range(8):
        a = math.radians(22.5 + i * 45)
        seq.append((round(cx + r * math.cos(a)), round(cy + r * math.sin(a))))
    if stroke:
        da = f' stroke-dasharray="{dash}"' if dash else ""
        return (f'<polygon points="{pts(seq)}" fill="none" stroke="{stroke}" '
                f'stroke-width="{sw}" stroke-linejoin="round"{da}/>')
    return poly(seq, fill)


def lock(cx, cy, body_fill, shackle_fill, w=110, h=92):
    x, y = cx - w // 2, cy - h // 2 + 18
    arc = path(f"M {cx-32},{y} A 32,32 0 0 1 {cx+32},{y}", stroke=shackle_fill, sw=20)
    return arc + rect(x, y, w, h, body_fill, rx=12) + circ(cx, cy + 16, 13, shackle_fill)


def person(cx, head_r, head_y, body_w, fill, body_top):
    return circ(cx, head_y, head_r, fill) + poly(
        [(cx - body_w // 2, body_top + 120), (cx + body_w // 2, body_top + 120),
         (cx + body_w // 2 - 18, body_top), (cx - body_w // 2 + 18, body_top)], fill)


def shield_pts(cx, cy, w, h):
    top = cy - h // 2
    bot = cy + h // 2
    return [(cx - w // 2, top), (cx + w // 2, top), (cx + w // 2, cy + h * 0.30),
            (cx, bot), (cx - w // 2, cy + h * 0.30)]


def fist(x, y, w, h, fill, accent):
    # punho: palma + 4 dedos no topo (retangulos com respiros) + polegar lateral
    out = rect(x, y + h * 0.28, w, h * 0.80, fill, rx=26)
    fw = w * 0.185
    for i in range(4):
        out += rect(round(x + 8 + i * (fw + 6)), y, round(fw), round(h * 0.42), accent, rx=18)
    out += poly([(x + w - 6, y + h * 0.52), (x + w + 42, y + h * 0.42),
                 (x + w + 48, y + h * 0.78), (x + w - 2, y + h * 0.92)], accent)
    return out


def crack(x1, y1, x2, y2, fill):
    mx, my = (x1 + x2) // 2, (y1 + y2) // 2
    return poly([(x1, y1 - 7), (mx - 14, my - 16), (x2, y2 - 7),
                 (x2, y2 + 7), (mx - 14, my + 16), (x1, y1 + 7)], fill)


# ---------------------------------------------------------------- 019 habilidades
def g_int_q():
    out = poly([(96, 196), (332, 112), (332, 400), (96, 316)], P)
    out += rect(332, 108, 38, 296, S, rx=10)
    out += poly([(140, 316), (222, 316), (252, 428), (168, 428)], S)
    out += path("M 392,196 Q 442,256 392,316", stroke=S, sw=24)
    out += fist(52, 330, 74, 96, P, S)
    return out


def g_int_w():
    out = poly([(148, 138), (240, 112), (302, 362), (210, 388)], S)
    out += poly([(364, 138), (272, 112), (210, 362), (302, 388)], P)
    out += rect(204, 104, 104, 258, P, rx=8)
    for i, y in enumerate((158, 214, 270)):
        out += rect(226, y, 60, 16, S)
    return out


def g_int_e():
    out = gear(208, 248, 132, P)
    out += crack(140, 180, 270, 300, S)
    out += circ_stroke(306, 292, 108, P, 28)
    out += poly([(368, 362), (446, 440), (414, 472), (336, 394)], S)
    return out


def g_int_r():
    out = rect(96, 88, 320, 336, P, rx=18)
    out += rect(126, 122, 260, 252, S, rx=10)
    out += poly([(160, 300), (205, 252), (250, 300), (228, 348), (178, 348)], P)
    out += poly([(282, 180), (326, 150), (352, 188), (330, 230), (292, 224)], P)
    out += path("M 142,330 Q 256,190 370,292", stroke=P, sw=15, dash="20 16")
    out += rect(222, 66, 68, 44, S, rx=10)
    return out


def g_art_q():
    out = ""
    for i, y in enumerate((158, 228, 298)):
        out += rect(88, y, 336, 52, P if i != 1 else S, rx=8)
    for x in (116, 242, 364):
        out += rect(x, 122, 36, 288, S, rx=8)
    out += poly([(100, 330), (412, 170), (412, 206), (100, 366)], P)
    return out


def g_art_w():
    out = poly([(88, 148), (424, 148), (384, 218), (128, 218)], S)
    for x in (150, 213, 276, 339):
        out += circ(x, 222, 17, P)
    out += rect(118, 256, 276, 28, P, rx=8)
    out += rect(140, 284, 28, 108, P)
    out += rect(344, 284, 28, 108, P)
    out += rect(288, 318, 118, 88, S, rx=8)
    out += path("M 296,326 L 398,398 M 398,326 L 296,398", stroke=P, sw=14)
    out += poly([(170, 256), (238, 256), (238, 222), (214, 206), (190, 222)], S)
    return out


def g_art_e():
    out = poly([(108, 378), (150, 238), (192, 178), (216, 192), (184, 256),
                (226, 252), (200, 316), (236, 326), (214, 378)], P)
    out += poly([(404, 378), (362, 238), (320, 178), (296, 192), (328, 256),
                 (286, 252), (312, 316), (276, 326), (298, 378)], S)
    out += rect(96, 382, 320, 36, P, rx=14)
    out += circ(256, 352, 28, S)
    for x, y in ((196, 238), (232, 268), (280, 268), (316, 238)):
        out += poly([(x - 13, y), (x + 13, y), (x, y + 30)], S if x < 256 else P)
    return out


def g_art_r():
    out = gear(196, 302, 124, P)
    out += crack(130, 240, 260, 360, S)
    out += poly([(252, 218), (312, 152), (428, 58), (466, 96), (350, 208), (288, 252)], S)
    out += circ(442, 84, 52, S)
    out += poly([(442, 36), (474, 96), (442, 132), (410, 96)], P)
    return out


def g_agi_q():
    out = fist(146, 150, 210, 250, P, S)
    out += rect(392, 128, 66, 20, S)
    out += rect(404, 188, 54, 18, S)
    out += poly([(368, 262), (422, 300), (414, 322), (360, 284)], S)
    return out


def g_agi_w():
    out = rect(352, 88, 112, 332, S)
    out += rect(352, 176, 112, 16, P)
    out += rect(352, 264, 112, 16, P)
    out += circ(178, 168, 36, P)
    out += poly([(152, 214), (214, 202), (238, 302), (176, 318)], P)
    out += poly([(184, 312), (232, 300), (286, 388), (238, 408), (188, 340)], S)
    out += poly([(176, 318), (128, 322), (104, 404), (150, 418), (196, 352)], S)
    for x, r in ((92, 15), (62, 11)):
        out += circ(x, 250 + (92 - x), r, P)
    return out


def g_agi_e():
    out = rect(78, 122, 208, 134, P, rx=32)
    out += poly([(128, 252), (168, 252), (120, 316)], P)
    for x in (128, 182, 236):
        out += circ(x, 190, 17, S)
    out += rect(226, 254, 208, 134, S, rx=32)
    out += poly([(384, 384), (344, 384), (392, 448)], S)
    for x in (276, 330, 384):
        out += circ(x, 322, 17, P)
    return out


def g_agi_r():
    out = ""
    for cx, f in ((132, P), (256, S), (380, P)):
        out += circ(cx, 196, 44, f)
        out += poly([(cx - 52, 360), (cx + 52, 360), (cx + 34, 252), (cx - 34, 252)], f)
    out += rect(104, 300, 304, 66, P, rx=8)
    out += rect(96, 292, 16, 150, S)
    out += rect(400, 292, 16, 150, S)
    return out


def g_cmp_q():
    out = path("M 152,236 A 108,108 0 0 1 360,236", stroke=P, sw=24)
    out += poly([(128, 244), (384, 244), (342, 420), (170, 420)], S)
    out += rect(112, 218, 288, 32, P, rx=10)
    for x in (186, 240, 294):
        out += rect(x, 260, 16, 140, P)
    out += poly([(256, 64), (308, 142), (272, 142), (272, 208), (240, 208),
                 (240, 142), (204, 142)], P)
    return out


def g_cmp_w():
    out = poly([(112, 384), (340, 116), (376, 150), (150, 420)], P)
    out += poly([(300, 64), (452, 92), (452, 128), (398, 238), (338, 214), (316, 132)], S)
    out += circ(136, 398, 26, S)
    return out


def footprint(cx, cy, fill, mirror=False):
    # antepe+cava: lado interno concavo (arco do pe) + calcanhar deslocado com respiro
    s = -1 if mirror else 1
    sole = (f"M {cx-50*s},{cy-104} C {cx-50*s},{cy-148} {cx+50*s},{cy-148} {cx+50*s},{cy-104} "
            f"C {cx+50*s},{cy-34} {cx+16*s},{cy+16} {cx+22*s},{cy+68} "
            f"L {cx-34*s},{cy+68} C {cx-48*s},{cy+16} {cx-50*s},{cy-34} {cx-50*s},{cy-104} Z")
    heel_x = cx - 44 if not mirror else cx - 34
    inner = path(sole, fill=fill) + rect(heel_x, cy + 90, 78, 62, fill, rx=30)
    return f'<g transform="rotate(-28 {cx} {cy})">{inner}</g>'


def g_cmp_w_alt():
    out = footprint(188, 168, P) + footprint(326, 302, S, mirror=True)
    out += poly([(92, 442), (420, 442), (386, 470), (126, 470)], S)
    return out


def g_cmp_e():
    out = poly([(104, 402), (408, 402), (366, 438), (146, 438)], S)
    out += rect(242, 252, 28, 154, P)
    out += poly([(248, 268), (138, 182), (146, 304), (248, 322)], S)
    out += poly([(264, 250), (374, 182), (366, 304), (264, 322)], P)
    out += path("M 392,96 C 424,150 436,182 436,212 A 44,44 0 1 1 348,212 "
                "C 348,182 360,150 392,96 Z", fill=P)
    return out


def g_cmp_r():
    out = rect(248, 84, 16, 180, S)
    out += poly([(264, 88), (404, 126), (264, 172)], P)
    for cx, f in ((140, P), (256, S), (372, P)):
        out += circ(cx, 316, 40, f)
        out += poly([(cx - 48, 438), (cx + 48, 438), (cx + 32, 348), (cx - 32, 348)], f)
    return out


def g_gue_q():
    out = fist(128, 170, 212, 240, P, S)
    out += estar(408, 168, 72, 34, 8, S)
    out += rect(372, 268, 78, 20, S)
    out += rect(386, 326, 62, 18, S)
    return out


def g_gue_w():
    out = poly(shield_pts(256, 256, 252, 330), P)
    out += octagon(256, 246, 96, fill=S)
    out += rect(198, 232, 116, 30, S, rx=12)
    return out


def g_gue_e():
    out = ""
    for i, x in enumerate((84, 198, 312)):
        f = S if i == 1 else P
        out += poly([(x, 146), (x + 96, 256), (x, 366), (x + 58, 366),
                     (x + 154, 256), (x + 58, 146)], f)
    return out


def g_gue_r():
    out = rect(70, 132, 372, 28, S, rx=10)
    for cx, f in ((128, P), (256, S), (384, P)):
        out += poly(shield_pts(cx, 258, 118, 216), f)
    out += rect(84, 382, 344, 30, S, rx=10)
    return out


def g_mer_q():
    out = rect(86, 206, 126, 126, P, rx=10)
    out += rect(86, 206, 126, 34, S)
    out += rect(300, 206, 126, 126, S, rx=10)
    out += rect(300, 206, 126, 34, P)
    out += path("M 140,150 A 130,130 0 0 1 372,150", stroke=P, sw=24)
    out += poly([(372, 118), (412, 156), (352, 164)], P)
    out += path("M 372,390 A 130,130 0 0 1 140,390", stroke=S, sw=24)
    out += poly([(140, 422), (100, 384), (160, 376)], S)
    return out


def g_mer_w():
    out = poly([(72, 268), (172, 238), (206, 322), (92, 362)], P)
    out += poly([(306, 268), (440, 238), (452, 332), (342, 366)], S)
    out += rect(196, 272, 122, 28, P, rx=8)
    out += rect(228, 244, 18, 56, S)
    out += rect(268, 244, 18, 56, S)
    for i, (x, y) in enumerate(((150, 190), (210, 152), (268, 136), (326, 142), (380, 176))):
        out += circ(x, y, 24, S if i % 2 else P)
    return out


def g_mer_e():
    out = poly([(108, 148), (404, 148), (404, 212), (108, 212)], S)
    for x in (138, 204, 270, 336, 390):
        out += circ(x, 214, 18, P)
    out += rect(132, 232, 248, 190, P, rx=10)
    out += rect(222, 304, 68, 118, S)
    out += lock(348, 352, S, P, w=96, h=80)
    return out


def g_mer_r():
    out = ""
    for i, x in enumerate((88, 160, 232, 304, 376, 428)):
        out += circ(x, 300, 21, S if i % 2 else P)
    out += poly([(148, 148), (196, 128), (364, 356), (316, 376)], P)
    out += poly([(364, 148), (316, 128), (148, 356), (196, 376)], S)
    return out


# ---------------------------------------------------------------- 020 recursos/itens/estados/efeitos
def g_rec_ouro():
    return circ(256, 256, 158, "#E8B33A") + circ_stroke(256, 256, 112, P, 20) + circ(256, 256, 36, P)


def g_rec_materiais():
    out = ""
    for i, y in enumerate((150, 236, 322)):
        out += rect(88, y, 336, 66, P if i != 1 else S, rx=33)
        out += circ(126, y + 33, 21, S if i != 1 else P)
    return out


def g_rec_suprimentos():
    out = poly([(168, 182), (344, 182), (392, 302), (366, 404), (146, 404), (120, 302)], P)
    out += rect(214, 116, 84, 72, S, rx=12)
    out += rect(198, 176, 116, 28, S, rx=10)
    out += rect(224, 262, 64, 64, S, rx=10)
    return out


def g_rec_folego():
    return path("M 66,256 L 182,256 L 216,146 L 268,364 L 308,256 L 446,256",
                stroke=P, sw=36)


def g_rec_xp():
    return estar(256, 256, 176, 78, 5, P) + circ(256, 256, 40, S)


def g_rec_vida():
    return path("M 256,408 C 150,330 92,262 92,186 C 92,118 140,84 192,84 "
                "C 226,84 248,102 256,124 C 264,102 286,84 320,84 C 372,84 420,118 "
                "420,186 C 420,262 362,330 256,408 Z", fill=P)


def g_rec_tempo():
    out = circ(256, 256, 162, P) + circ(256, 256, 128, S)
    out += rect(244, 152, 24, 112, P, rx=10)
    out += poly([(256, 256), (344, 292), (330, 326), (244, 276)], P)
    out += circ(256, 256, 22, P)
    return out


def g_rec_equipe():
    out = person(122, 38, 170, 150, S, 214) + person(390, 38, 170, 150, S, 214)
    out += circ(256, 150, 58, P)
    out += poly([(172, 392), (340, 392), (312, 222), (200, 222)], P)
    return out


def g_item_bandagem():
    out = rect(104, 188, 300, 134, P, rx=67)
    out += circ(158, 255, 54, S) + circ(158, 255, 26, P)
    out += poly([(322, 296), (434, 338), (414, 416), (302, 374)], P)
    out += poly([(356, 322), (404, 340), (394, 392), (346, 374)], S)
    return out


def g_item_alavanca():
    out = rect(104, 364, 304, 44, S, rx=10)
    out += poly([(214, 364), (298, 364), (282, 296), (230, 296)], P)
    out += poly([(238, 318), (262, 276), (392, 118), (416, 144), (286, 304), (262, 330)], P)
    out += circ(404, 116, 42, S)
    return out


def g_item_racao():
    out = poly([(112, 252), (400, 252), (358, 392), (154, 392)], P)
    out += rect(94, 222, 324, 34, S, rx=12)
    for x in (176, 256, 336):
        out += circ(x, 222, 24, P)
    out += rect(222, 316, 68, 30, S, rx=10)
    return out


def g_item_capacete():
    out = path("M 122,302 A 134,134 0 0 1 390,302 Z", fill=P)
    out += rect(94, 296, 324, 36, S, rx=12)
    out += rect(238, 118, 36, 72, S, rx=14)
    out += circ(256, 256, 20, S)
    return out


def g_item_bigorna():
    out = poly([(84, 172), (348, 172), (388, 208), (348, 244), (168, 244), (84, 218)], P)
    out += rect(214, 244, 84, 72, S)
    out += rect(142, 316, 228, 46, P, rx=10)
    out += rect(168, 362, 176, 30, S, rx=8)
    return out


def gi_latente():
    return octagon(256, 256, 168, stroke=P, sw=24, dash="34 26")


def gi_preparado():
    return gi_latente() + circ(256, 256, 38, P)


def gi_ativo():
    return octagon(256, 256, 168, fill=P) + poly([(256, 196), (312, 316), (200, 316)], S)


def gi_contestado():
    return octagon(256, 256, 168, fill=P) + poly(
        [(138, 352), (182, 390), (374, 182), (330, 144)], S)


def gi_convertido():
    return octagon(256, 256, 168, fill=P) + octagon(256, 256, 104, fill=S)


def gi_reconvertido():
    out = octagon(256, 256, 168, fill=P) + octagon(256, 256, 108, fill=S)
    out += poly([(206, 288), (282, 288), (282, 262), (330, 308), (282, 354),
                 (282, 328), (206, 328)], P)
    return out


def gi_bloqueada():
    return octagon(256, 256, 168, fill=P) + lock(256, 256, S, P)


def gi_central():
    out = octagon(256, 256, 172, fill=P)
    out += octagon(256, 256, 128, stroke=S, sw=22)
    out += estar(256, 256, 84, 40, 8, S)
    return out


def sinc_arcs(stroke, broken=False):
    out = ""
    C = 2 * math.pi * 150
    seg = C / 3 - 36
    for i in range(3):
        off = -i * (C / 3)
        tr = "rotate(-90 256 256)"
        if broken:
            tr += f" rotate({-10 + i * 7} 256 256)"
        out += (f'<circle cx="256" cy="256" r="150" fill="none" stroke="{stroke}" '
                f'stroke-width="46" stroke-dasharray="{seg:.0f} {C-seg:.0f}" '
                f'stroke-dashoffset="{off:.0f}" transform="{tr}"/>')
    return out


def g_sinc_pendente():
    return sinc_arcs(P) + circ(256, 256, 24, P)


def g_sinc_pronta():
    return circ_stroke(256, 256, 150, P, 46) + poly([(256, 182), (336, 324), (176, 324)], P)


def g_sinc_falha():
    out = sinc_arcs(S, broken=True)
    out += poly([(206, 206), (240, 206), (306, 306), (272, 306)], S)
    out += poly([(306, 206), (272, 206), (206, 306), (240, 306)], P)
    return out


def g_efeito_gas():
    out = ""
    for cx, cy, r in ((176, 268, 64), (254, 208, 82), (334, 268, 64), (254, 306, 74)):
        out += circ(cx, cy, r, P)
    for x in (196, 256, 316):
        out += rect(x, 386, 20, 44, S, rx=10)
    return out


def g_efeito_silencio():
    out = rect(100, 126, 312, 204, P, rx=36)
    out += poly([(150, 324), (216, 324), (158, 404)], P)
    out += poly([(206, 176), (240, 176), (306, 280), (272, 280)], S)
    out += poly([(306, 176), (272, 176), (206, 280), (240, 280)], S)
    return out


def g_efeito_escudo():
    out = poly(shield_pts(256, 256, 250, 330), S)
    out += rect(166, 214, 180, 34, P, rx=12)
    return out


def g_chip_dano():
    return estar(256, 256, 178, 92, 12, P) + circ(256, 256, 52, S)


def g_chip_soltura():
    out = rect(176, 302, 160, 110, P, rx=28)
    for i, (x, h) in enumerate(((188, 168), (228, 204), (268, 188), (304, 148))):
        out += rect(x, 330 - h, 30, h + 12, P, rx=15)
    out += poly([(152, 332), (210, 306), (218, 364), (162, 392)], P)
    out += poly([(338, 84), (410, 170), (266, 170)], S)
    return out


def g_chip_distancia():
    out = poly([(214, 190), (214, 322), (150, 322), (150, 288), (88, 256),
                (150, 224), (150, 190)], P)
    out += poly([(298, 190), (298, 322), (362, 322), (362, 288), (424, 256),
                 (362, 224), (362, 190)], S)
    return out


# ---------------------------------------------------------------- 021 marcadores
def gm_aliado():
    return poly([(256, 104), (424, 396), (88, 396)], P) + poly(
        [(256, 220), (348, 372), (164, 372)], S)


def gm_inimigo():
    out = poly([(256, 408), (424, 116), (88, 116)], S)
    out += poly([(168, 300), (344, 156), (372, 172), (196, 316)], P)
    return out


def gm_objetivo():
    return (poly([(256, 76), (436, 256), (256, 436), (76, 256)], "none")
            if False else
            '<polygon points="256,76 436,256 256,436 76,256" fill="none" stroke="'
            + P + '" stroke-width="38" stroke-linejoin="round"/>' + circ(256, 256, 46, S))


def diamond(fill=None, stroke=None, sw=0):
    s = f' stroke="{stroke}" stroke-width="{sw}"' if stroke else ""
    f = fill or "none"
    return (f'<polygon points="256,76 436,256 256,436 76,256" fill="{f}" '
            f'stroke-linejoin="round"{s}/>')


def gm_alavanca():
    out = diamond(fill=P)
    out += poly([(256, 176), (282, 268), (256, 268)], S)
    out += rect(196, 300, 120, 36, S, rx=10)
    out += circ(256, 168, 26, S)
    return out


def gm_placa():
    out = diamond(stroke=P, sw=34)
    out += rect(176, 200, 160, 104, S, rx=12)
    out += rect(240, 304, 32, 62, P)
    return out


def gm_ponte():
    out = circ_stroke(256, 256, 158, P, 32)
    out += path("M 138,302 A 126,126 0 0 1 374,302", stroke=S, sw=30)
    out += rect(138, 296, 236, 26, S, rx=10)
    out += rect(190, 322, 22, 44, S)
    out += rect(300, 322, 22, 44, S)
    return out


def gm_coleta():
    out = circ(256, 256, 158, P)
    out += rect(192, 206, 128, 118, S, rx=12)
    out += rect(192, 206, 128, 30, P)
    return out


def gm_oficina():
    out = diamond(fill=P)
    out += poly([(176, 206), (300, 206), (322, 228), (300, 250), (228, 250),
                 (176, 234)], S)
    out += rect(232, 250, 48, 36, S)
    out += rect(202, 286, 108, 28, S, rx=8)
    return out


GLYPHS = [
    # slug, nome pt-BR, tamanho png, briefing, funcao
    ("hab-int-q", "Discurso Inspirador", 256, "019", g_int_q),
    ("hab-int-w", "Propaganda", 256, "019", g_int_w),
    ("hab-int-e", "Analise Materialista", 256, "019", g_int_e),
    ("hab-int-r", "Plano Mestre", 256, "019", g_int_r),
    ("hab-art-q", "Construir Barricada", 256, "019", g_art_q),
    ("hab-art-w", "Oficina de Campo", 256, "019", g_art_w),
    ("hab-art-e", "Armadilha Improvisada", 256, "019", g_art_e),
    ("hab-art-r", "Sabotagem Estrutural", 256, "019", g_art_r),
    ("hab-agi-q", "Ato de Vandalismo", 256, "019", g_agi_q),
    ("hab-agi-w", "Fuga pelas Sombras", 256, "019", g_agi_w),
    ("hab-agi-e", "Espalhar Rumores", 256, "019", g_agi_e),
    ("hab-agi-r", "Greve Geral", 256, "019", g_agi_r),
    ("hab-cmp-q", "Coleta Eficiente", 256, "019", g_cmp_q),
    ("hab-cmp-w", "Ferramentas Agricolas (enxada)", 256, "019", g_cmp_w),
    ("hab-cmp-w-alt", "Ferramentas Agricolas (familiaridade)", 256, "019", g_cmp_w_alt),
    ("hab-cmp-e", "Resiliencia", 256, "019", g_cmp_e),
    ("hab-cmp-r", "A Revolta", 256, "019", g_cmp_r),
    ("hab-gue-q", "Ataque Forte", 256, "019", g_gue_q),
    ("hab-gue-w", "Escudo de Milicia", 256, "019", g_gue_w),
    ("hab-gue-e", "Carga de Piquete", 256, "019", g_gue_e),
    ("hab-gue-r", "Linha de Defesa", 256, "019", g_gue_r),
    ("hab-mer-q", "Escambo", 256, "019", g_mer_q),
    ("hab-mer-w", "Estabelecer Rotas Comerciais", 256, "019", g_mer_w),
    ("hab-mer-e", "Monopolio Local", 256, "019", g_mer_e),
    ("hab-mer-r", "Boicote Geral", 256, "019", g_mer_r),
    ("rec-ouro", "Ouro", 128, "020", g_rec_ouro),
    ("rec-materiais", "Materiais", 128, "020", g_rec_materiais),
    ("rec-suprimentos", "Suprimentos", 128, "020", g_rec_suprimentos),
    ("rec-folego", "Folego", 128, "020", g_rec_folego),
    ("rec-xp", "XP", 128, "020", g_rec_xp),
    ("rec-vida", "Vida (PV)", 128, "020", g_rec_vida),
    ("rec-tempo", "Tempo", 128, "020", g_rec_tempo),
    ("rec-equipe", "Equipe", 128, "020", g_rec_equipe),
    ("item-bandagem", "Bandagem de Lona", 256, "020", g_item_bandagem),
    ("item-alavanca", "Alavanca-item", 256, "020", g_item_alavanca),
    ("item-racao", "Racao", 256, "020", g_item_racao),
    ("item-capacete", "Capacete de Milicia", 256, "020", g_item_capacete),
    ("item-bigorna", "Bigorna Portatil", 256, "020", g_item_bigorna),
    ("ilha-latente", "Ilha Latente", 128, "020", gi_latente),
    ("ilha-preparado", "Ilha Preparado", 128, "020", gi_preparado),
    ("ilha-ativo", "Ilha Ativo", 128, "020", gi_ativo),
    ("ilha-contestado", "Ilha Contestado", 128, "020", gi_contestado),
    ("ilha-convertido", "Ilha Convertido", 128, "020", gi_convertido),
    ("ilha-reconvertido", "Ilha Reconvertido", 128, "020", gi_reconvertido),
    ("ilha-bloqueada", "Ilha Bloqueada", 128, "020", gi_bloqueada),
    ("ilha-central", "Ilha Central", 128, "020", gi_central),
    ("sinc-pendente", "Sincronia pendente", 128, "020", g_sinc_pendente),
    ("sinc-pronta", "Sincronia pronta", 128, "020", g_sinc_pronta),
    ("sinc-falha", "Sincronia falha", 128, "020", g_sinc_falha),
    ("efeito-gas", "Gas lacrimogeneo (efeito)", 128, "020", g_efeito_gas),
    ("efeito-silencio", "Silencio", 128, "020", g_efeito_silencio),
    ("efeito-escudo", "Escudo (efeito)", 128, "020", g_efeito_escudo),
    ("chip-dano", "Chip canalizacao: dano", 128, "020", g_chip_dano),
    ("chip-soltura", "Chip canalizacao: soltura", 128, "020", g_chip_soltura),
    ("chip-distancia", "Chip canalizacao: distancia", 128, "020", g_chip_distancia),
    ("marc-aliado", "Marcador aliado", 64, "021", gm_aliado),
    ("marc-inimigo", "Marcador inimigo", 64, "021", gm_inimigo),
    ("marc-objetivo", "Marcador objetivo", 64, "021", gm_objetivo),
    ("marc-alavanca", "Marcador alavanca", 64, "021", gm_alavanca),
    ("marc-placa", "Marcador placa", 64, "021", gm_placa),
    ("marc-ponte", "Marcador ponte", 64, "021", gm_ponte),
    ("marc-coleta", "Marcador coleta", 64, "021", gm_coleta),
    ("marc-oficina", "Marcador oficina", 64, "021", gm_oficina),
]


def svg_doc(nome, body):
    return ('<?xml version="1.0" encoding="UTF-8"?>\n'
            '<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" '
            'viewBox="0 0 512 512">'
            f"<title>{nome}</title>{body}</svg>\n")


def export_png(svg_path, png_path, size):
    cmd = ["convert", "-density", "288", "-background", "none", str(svg_path),
           "-resize", f"{size}x{size}", "-depth", "8",
           "-define", "png:format=png32", str(png_path)]
    r = subprocess.run(cmd, capture_output=True, text=True)
    return r.returncode == 0, (r.stderr or "").strip()


def main():
    SVG_DIR.mkdir(parents=True, exist_ok=True)
    PNG_DIR.mkdir(parents=True, exist_ok=True)
    falhas = []
    ok = 0
    # teste 1: exportacao antes do lote
    slug0, nome0, size0, _b0, fn0 = GLYPHS[0]
    p0 = SVG_DIR / f"{slug0}.svg"
    p0.write_text(svg_doc(nome0, fn0()), encoding="utf-8")
    bom, err = export_png(p0, PNG_DIR / f"{slug0}.png", size0)
    print(f"[teste-1] {slug0} -> {'OK' if bom else 'FALHOU: ' + err}")
    if not bom:
        print("convert falhou no teste 1; abortando lote.")
        sys.exit(1)
    for slug, nome, size, _brief, fn in GLYPHS:
        sp = SVG_DIR / f"{slug}.svg"
        pp = PNG_DIR / f"{slug}.png"
        sp.write_text(svg_doc(nome, fn()), encoding="utf-8")
        if slug != slug0:
            bom, err = export_png(sp, pp, size)
            if not bom:
                falhas.append((slug, err))
                continue
        ok += 1
    print(f"icones: {ok}/{len(GLYPHS)} exportados (SVG mestre + PNG)")
    if falhas:
        print("FALHAS convert:")
        for s, e in falhas:
            print(f"  {s}: {e}")
    else:
        print("FALHAS convert: nenhuma")


if __name__ == "__main__":
    main()
