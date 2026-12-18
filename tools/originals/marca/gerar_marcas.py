#!/usr/bin/env python3
"""Gera os SVG de marca 001-002 a partir de geometria autoral em coordenadas.

Sem gerador de imagem por IA e sem Inkscape (ausente no ambiente, verificado
em 12/12/2026: `which inkscape` vazio) — primitivas retas/circulares nomeaveis.
Uso: python3 tools/originals/marca/gerar_marcas.py
"""
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[3]
ORIG = RAIZ / "tools/originals/marca"
EXP = RAIZ / "assets/core/ui/marca"

VERDE, TERRA, CINZA_PEDRA = "#1F6B5A", "#B34A28", "#5A625E"
OCRE, GRAFITE, BARRO = "#8A5A12", "#23272B", "#7A5230"
AZUL, GESSO, PRETO, BRANCO = "#2B6B8A", "#F2EDE3", "#111111", "#FFFFFF"
VERDE_R, OCRE_R, TERRA_R, AZUL_R = "#5FB8A5", "#C99A3C", "#E07A52", "#6AA9C4"

# Candidata A / mestre - 512x512, centro (256,256), losango central.
ILHA_TOPO = "256,44 318,72 348,122 320,172 250,184 192,158 168,106 198,58"
ILHA_ESQ = "110,288 164,306 182,350 156,402 104,418 58,388 52,332 78,296"
ILHA_DIR = "402,288 434,296 460,332 454,388 408,418 352,402 330,350 348,306"
CENTRO_A = "256,214 300,256 256,298 212,256"
PONTES_A = [((256, 160), (256, 256)), ((140, 336), (256, 256)), ((372, 336), (256, 256))]

# Variante pequena - pontes de 68/512 (>= 1/8 do lado a 16 px = 2,125 px), centro maior.
ILHA_TOPO_P = "256,52 314,84 328,142 294,188 222,194 184,154 190,92 216,60"
ILHA_ESQ_P = "116,286 172,306 188,352 160,402 104,410 60,376 62,322 86,292"
ILHA_DIR_P = "396,286 452,306 466,352 440,402 384,410 340,376 342,322 366,292"
CENTRO_P = "256,192 320,256 256,320 192,256"


def pol(pontos, cor):
    return f'<polygon points="{pontos}" fill="{cor}"/>'


def linha(p1, p2, cor, largura):
    return (f'<line x1="{p1[0]}" y1="{p1[1]}" x2="{p2[0]}" y2="{p2[1]}" '
            f'stroke="{cor}" stroke-width="{largura}" stroke-linecap="butt"/>')


def svg_abre(largura, altura, titulo):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {largura} {altura}" '
            f'width="{largura}" height="{altura}" role="img" aria-label="{titulo}">')


def forma_a(c_top, c_esq, c_dir, c_ponte, c_centro, largura_ponte=34,
            topo=ILHA_TOPO, esq=ILHA_ESQ, dir_=ILHA_DIR, centro=CENTRO_A, pontes=PONTES_A):
    partes = [linha(a, b, c_ponte, largura_ponte) for a, b in pontes]
    partes += [pol(topo, c_top), pol(esq, c_esq), pol(dir_, c_dir), pol(centro, c_centro)]
    return "\n".join(partes)


def gravar(caminho, conteudo):
    caminho.parent.mkdir(parents=True, exist_ok=True)
    caminho.write_text(conteudo, encoding="utf-8")
    print(f"svg {caminho.relative_to(RAIZ)}")


def candidata_a():
    corpo = forma_a(VERDE, OCRE, AZUL, GRAFITE, TERRA)
    return (svg_abre(512, 512, "Candidata A - Arquipelago convergente") + "\n"
            "<!-- Candidata A (briefing 002 §2.1): 3 ilhas poligonais em triangulo, "
            "3 pontes grossas ao losango central. Traço manual, sem IA. -->\n"
            + corpo + "\n</svg>\n")


def candidata_b():
    barras = [linha((256, 48), (256, 132), GRAFITE, 52),
              linha((122, 390), (175, 337), GRAFITE, 52),
              linha((390, 390), (337, 337), GRAFITE, 52)]
    corpo = "\n".join(barras + [pol("256,150 362,256 256,362 150,256", TERRA)])
    return (svg_abre(512, 512, "Candidata B - Losango central e barras radiais") + "\n"
            "<!-- Candidata B (briefing 002 §2.1): losango central + 3 barras radiais a 120 graus. -->\n"
            + corpo + "\n</svg>\n")


def candidata_c():
    corpo = "\n".join([
        f'<rect x="72" y="176" width="368" height="50" fill="{BARRO}"/>',
        f'<rect x="236" y="126" width="40" height="50" fill="{TERRA}"/>',
        f'<rect x="116" y="226" width="36" height="122" fill="{BARRO}"/>',
        f'<rect x="238" y="226" width="36" height="122" fill="{BARRO}"/>',
        f'<rect x="360" y="226" width="36" height="122" fill="{BARRO}"/>',
        pol("56,372 104,348 152,372 200,348 248,372 296,348 344,372 392,348 "
            "440,372 456,392 456,440 56,440", AZUL),
    ])
    return (svg_abre(512, 512, "Candidata C - Ponte sobre o vao") + "\n"
            "<!-- Candidata C (briefing 002 §2.1): tabuleiro sobre 3 pilares, espaco negativo ondulado. -->\n"
            + corpo + "\n</svg>\n")


def mestre_layered():
    pontes = "\n".join(linha(a, b, GRAFITE, 34) for a, b in PONTES_A)
    ilhas = "\n".join([pol(ILHA_TOPO, VERDE), pol(ILHA_ESQ, OCRE), pol(ILHA_DIR, AZUL)])
    pequeno = forma_a(VERDE, OCRE, AZUL, GRAFITE, TERRA, 68,
                      ILHA_TOPO_P, ILHA_ESQ_P, ILHA_DIR_P, CENTRO_P)
    return (svg_abre(512, 512, "Insurgencia - simbolo (mestre)") + "\n"
            "<!-- Mestre editavel do simbolo vencedor (candidata A, teste 16px em "
            "tools/originals/marca/teste-16px.png). Desenho vetorial manual em SVG "
            "por coordenadas (gerador: tools/originals/marca/gerar_marcas.py); "
            "Inkscape ausente no ambiente em 12/12/2026 (verificado por `which inkscape`); "
            "sem geracao por IA, inclusive como rascunho. Camada fundo vazia (transparente). -->\n"
            '<g id="fundo"><!-- vazia/transparente por desenho --></g>\n'
            '<g id="pontes-ou-radiais">\n' + pontes + "\n</g>\n"
            '<g id="ilhas-ou-barras">\n' + ilhas + "\n</g>\n"
            f'<g id="centro">{pol(CENTRO_A, TERRA)}</g>\n'
            '<g id="variante-16px" display="none">\n<!-- variante pequena em '
            "marca-simbolo-pequeno.svg; repetida aqui oculta p/ referencia (traco 68/512) -->\n"
            + pequeno + "\n</g>\n</svg>\n")


def simbolo(cores, nome):
    c_top, c_esq, c_dir, c_ponte, c_centro = cores
    corpo = forma_a(c_top, c_esq, c_dir, c_ponte, c_centro)
    return (svg_abre(512, 512, nome) + "\n"
            f"<!-- {nome}. Export do mestre marca-simbolo.svg (candidata A). -->\n"
            + corpo + "\n</svg>\n")


def simbolo_pequeno(cores):
    c_top, c_esq, c_dir, c_ponte, c_centro = cores
    corpo = forma_a(c_top, c_esq, c_dir, c_ponte, c_centro, 68,
                    ILHA_TOPO_P, ILHA_ESQ_P, ILHA_DIR_P, CENTRO_P)
    return (svg_abre(512, 512, "Insurgencia - simbolo variante pequena") + "\n"
            "<!-- Variante de tamanho pequeno (briefing 002 §2.3): pontes 68/512 "
            "(2,125 px a 16 px, >= 1/8 do lado), ilhas simplificadas, centro maior. -->\n"
            + corpo + "\n</svg>\n")


def simbolo_pequeno_fundo_escuro():
    corpo = forma_a(VERDE_R, OCRE_R, AZUL_R, GESSO, TERRA_R, 68,
                    ILHA_TOPO_P, ILHA_ESQ_P, ILHA_DIR_P, CENTRO_P)
    return (svg_abre(512, 512, "Insurgencia - simbolo pequeno sobre grafite") + "\n"
            f'<rect x="0" y="0" width="512" height="512" fill="{GRAFITE}"/>\n'
            + corpo + "\n</svg>\n")


def grupo_simbolo(cores, transform):
    c_top, c_esq, c_dir, c_ponte, c_centro = cores
    return (f'<g transform="{transform}">'
            + forma_a(c_top, c_esq, c_dir, c_ponte, c_centro).replace("\n", "") + "</g>")


def lockup_horizontal(cores, cor_texto):
    return (svg_abre(1024, 256, "Insurgencia - lockup horizontal") + "\n"
            "<!-- LOCKUP PROVISORIO [NV ate 011]: <text> Oswald/'Noto Sans' fallback, "
            "glifos NAO convertidos em contornos. Trocar pela fonte display do bloco 010-024. -->\n"
            + grupo_simbolo(cores, "translate(0,0) scale(0.5)") + "\n"
            f'<text x="284" y="162" font-family="Oswald, \'Noto Sans\', sans-serif" '
            f'font-size="82" font-weight="700" letter-spacing="2" fill="{cor_texto}">INSURGÊNCIA</text>\n</svg>\n')


def lockup_empilhado(cores, cor_texto):
    return (svg_abre(1024, 1024, "Insurgencia - lockup empilhado") + "\n"
            "<!-- LOCKUP PROVISORIO [NV ate 011]: texto provisorio, sem contornos. -->\n"
            + grupo_simbolo(cores, "translate(256,64) scale(1)") + "\n"
            f'<text x="512" y="800" text-anchor="middle" font-family="Oswald, \'Noto Sans\', sans-serif" '
            f'font-size="128" font-weight="700" letter-spacing="4" fill="{cor_texto}">INSURGÊNCIA</text>\n</svg>\n')


COR = (VERDE, OCRE, AZUL, GRAFITE, TERRA)
PRETO = (PRETO, PRETO, PRETO, PRETO, PRETO)
BRANCO = (BRANCO, BRANCO, BRANCO, BRANCO, BRANCO)
ESCURO = (VERDE_R, OCRE_R, AZUL_R, GESSO, TERRA_R)


def main():
    gravar(ORIG / "candidata-a.svg", candidata_a())
    gravar(ORIG / "candidata-b.svg", candidata_b())
    gravar(ORIG / "candidata-c.svg", candidata_c())
    gravar(ORIG / "marca-simbolo.svg", mestre_layered())
    gravar(ORIG / "marca-simbolo-pequeno.svg", simbolo_pequeno(COR))
    gravar(ORIG / "marca-simbolo-cor-escuro.svg",
           simbolo(ESCURO, "Insurgencia - simbolo cor sobre escuro (reverso)"))
    gravar(ORIG / "marca-simbolo-pequeno-escuro.svg", simbolo_pequeno_fundo_escuro())
    gravar(EXP / "marca-simbolo-cor.svg", simbolo(COR, "Insurgencia - simbolo cor"))
    gravar(EXP / "marca-simbolo-mono-preto.svg", simbolo(PRETO, "Insurgencia - simbolo monocromatico preto"))
    gravar(EXP / "marca-simbolo-mono-branco.svg", simbolo(BRANCO, "Insurgencia - simbolo monocromatico branco"))
    gravar(EXP / "lockup-horizontal-cor.svg", lockup_horizontal(COR, "#1A1E22"))
    gravar(EXP / "lockup-horizontal-mono-preto.svg", lockup_horizontal(PRETO, PRETO))
    gravar(EXP / "lockup-horizontal-mono-branco.svg", lockup_horizontal(BRANCO, BRANCO))
    gravar(EXP / "lockup-empilhado-cor.svg", lockup_empilhado(COR, "#1A1E22"))
    gravar(EXP / "lockup-empilhado-mono-preto.svg", lockup_empilhado(PRETO, PRETO))
    gravar(EXP / "lockup-empilhado-mono-branco.svg", lockup_empilhado(BRANCO, BRANCO))
    print("OK")


if __name__ == "__main__":
    main()
