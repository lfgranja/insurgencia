#!/usr/bin/env python3
"""Contraste WCAG 2.2 dos tokens do brief 001 (somente stdlib).

Uso: python3 tools/originals/arte-001/contraste.py
Sai 0 se todos os pares declarados passam; 1 se algum falha.
Texto >= 4,5:1 (WCAG SC 1.4.3); grafico essencial >= 3:1 (SC 1.4.11).
[EV] https://www.w3.org/TR/WCAG22/
"""

TOKENS = {
    "verde-agua-floresta": "#1F6B5A",
    "terracota-comuna": "#B34A28",
    "cinza-pedra": "#5A625E",
    "cinza-concreto-cidade": "#62666A",
    "ocre-cidade": "#8A5A12",
    "vermelho-sinalizacao": "#B4231A",
    "ferrugem-industrial": "#8C3B1B",
    "grafite-corporacao": "#23272B",
    "amarelo-seguranca": "#E3A008",
    "verde-pantano-delta": "#4A6B2F",
    "barro-delta": "#7A5230",
    "azul-agua-rasa": "#2B6B8A",
    "gesso-central": "#F2EDE3",
    "texto-sobre-claro": "#1A1E22",
    "preto-mono": "#111111",
    "branco-mono": "#FFFFFF",
    "verde-agua-reverso": "#5FB8A5",
    "ocre-reverso": "#C99A3C",
    "terracota-reverso": "#E07A52",
    "azul-agua-reverso": "#6AA9C4",
}

GESSO = TOKENS["gesso-central"]
BRANCO = TOKENS["branco-mono"]
GRAFITE = TOKENS["grafite-corporacao"]
TEXTO = TOKENS["texto-sobre-claro"]
PRETO = TOKENS["preto-mono"]


def _linear(canal: float) -> float:
    return canal / 12.92 if canal <= 0.03928 else ((canal + 0.055) / 1.055) ** 2.4


def luminancia(hexcor: str) -> float:
    h = hexcor.lstrip("#")
    r, g, b = (int(h[i : i + 2], 16) / 255.0 for i in (0, 2, 4))
    return 0.2126 * _linear(r) + 0.7152 * _linear(g) + 0.0722 * _linear(b)


def razao(a: str, b: str) -> float:
    l1, l2 = luminancia(a), luminancia(b)
    topo, base = max(l1, l2), min(l1, l2)
    return (topo + 0.05) / (base + 0.05)


# (rotulo, frente, fundo, tipo) -- apenas pares PERMITIDOS entram aqui.
# Pares proibidos (registrados no brief): cores principais sobre grafite,
# branco sobre amarelo-seguranca, gesso sobre branco.
PARES = [
    ("verde-agua-floresta sobre gesso (texto)", TOKENS["verde-agua-floresta"], GESSO, "texto"),
    ("branco sobre verde-agua-floresta (texto)", BRANCO, TOKENS["verde-agua-floresta"], "texto"),
    ("terracota-comuna sobre gesso (texto)", TOKENS["terracota-comuna"], GESSO, "texto"),
    ("branco sobre terracota-comuna (texto)", BRANCO, TOKENS["terracota-comuna"], "texto"),
    ("cinza-pedra sobre gesso (texto)", TOKENS["cinza-pedra"], GESSO, "texto"),
    ("branco sobre cinza-pedra (texto)", BRANCO, TOKENS["cinza-pedra"], "texto"),
    ("cinza-concreto-cidade sobre gesso (texto)", TOKENS["cinza-concreto-cidade"], GESSO, "texto"),
    ("branco sobre cinza-concreto-cidade (texto)", BRANCO, TOKENS["cinza-concreto-cidade"], "texto"),
    ("ocre-cidade sobre gesso (texto)", TOKENS["ocre-cidade"], GESSO, "texto"),
    ("branco sobre ocre-cidade (texto)", BRANCO, TOKENS["ocre-cidade"], "texto"),
    ("vermelho-sinalizacao sobre gesso (texto)", TOKENS["vermelho-sinalizacao"], GESSO, "texto"),
    ("branco sobre vermelho-sinalizacao (texto)", BRANCO, TOKENS["vermelho-sinalizacao"], "texto"),
    ("ferrugem-industrial sobre gesso (texto)", TOKENS["ferrugem-industrial"], GESSO, "texto"),
    ("branco sobre ferrugem-industrial (texto)", BRANCO, TOKENS["ferrugem-industrial"], "texto"),
    ("grafite-corporacao sobre gesso (texto)", GRAFITE, GESSO, "texto"),
    ("branco sobre grafite-corporacao (texto)", BRANCO, GRAFITE, "texto"),
    ("texto-sobre-claro sobre amarelo-seguranca (texto)", TEXTO, TOKENS["amarelo-seguranca"], "texto"),
    ("preto-mono sobre amarelo-seguranca (texto)", PRETO, TOKENS["amarelo-seguranca"], "texto"),
    ("verde-pantano-delta sobre gesso (texto)", TOKENS["verde-pantano-delta"], GESSO, "texto"),
    ("branco sobre verde-pantano-delta (texto)", BRANCO, TOKENS["verde-pantano-delta"], "texto"),
    ("barro-delta sobre gesso (texto)", TOKENS["barro-delta"], GESSO, "texto"),
    ("branco sobre barro-delta (texto)", BRANCO, TOKENS["barro-delta"], "texto"),
    ("azul-agua-rasa sobre gesso (texto)", TOKENS["azul-agua-rasa"], GESSO, "texto"),
    ("branco sobre azul-agua-rasa (texto)", BRANCO, TOKENS["azul-agua-rasa"], "texto"),
    ("texto-sobre-claro sobre gesso (texto)", TEXTO, GESSO, "texto"),
    ("texto-sobre-claro sobre branco (texto)", TEXTO, BRANCO, "texto"),
    ("preto-mono sobre branco (texto)", PRETO, BRANCO, "texto"),
    ("branco sobre preto-mono (texto)", BRANCO, PRETO, "texto"),
    ("gesso-central sobre grafite-corporacao (grafico)", GESSO, GRAFITE, "grafico"),
    ("verde-agua-reverso sobre grafite (grafico)", TOKENS["verde-agua-reverso"], GRAFITE, "grafico"),
    ("ocre-reverso sobre grafite (grafico)", TOKENS["ocre-reverso"], GRAFITE, "grafico"),
    ("terracota-reverso sobre grafite (grafico)", TOKENS["terracota-reverso"], GRAFITE, "grafico"),
    ("azul-agua-reverso sobre grafite (grafico)", TOKENS["azul-agua-reverso"], GRAFITE, "grafico"),
    ("verde-agua-floresta sobre gesso (grafico)", TOKENS["verde-agua-floresta"], GESSO, "grafico"),
    ("terracota-comuna sobre gesso (grafico)", TOKENS["terracota-comuna"], GESSO, "grafico"),
    ("azul-agua-rasa sobre gesso (grafico)", TOKENS["azul-agua-rasa"], GESSO, "grafico"),
    ("ocre-cidade sobre gesso (grafico)", TOKENS["ocre-cidade"], GESSO, "grafico"),
    ("amarelo-seguranca sobre grafite (grafico)", TOKENS["amarelo-seguranca"], GRAFITE, "grafico"),
]

MINIMOS = {"texto": 4.5, "grafico": 3.0}


def main() -> int:
    falhas = 0
    for rotulo, frente, fundo, tipo in PARES:
        valor = razao(frente, fundo)
        minimo = MINIMOS[tipo]
        estado = "OK" if valor >= minimo else "FALHA"
        if estado == "FALHA":
            falhas += 1
        print(f"{rotulo}: {frente} x {fundo} = {valor:.2f}:1 (min {minimo}:1) [{estado}]")
    print(f"pares={len(PARES)} falhas={falhas}")
    return 1 if falhas else 0


if __name__ == "__main__":
    raise SystemExit(main())
