#!/usr/bin/env python3
"""Gera assets/core/ui/tokens.json (briefings 013/024) com contraste medido.

Deterministico, stdlib apenas. Derivacao: PENDENTE-001 (assets/art-direction-brief.md
ausente em 2026-12-12); papeis de cor do GDD SS13.3 [HIPOTESE] + cores literais do
cliente (crates/cliente/src/main.rs). Paleta Okabe-Ito citada com fonte primaria
[EV pagina] https://jfly.uni-koeln.de/color/ ; hex exatos [NV] (Fig.17 e imagem).
"""
import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = ROOT / "assets/core/ui/tokens.json"

# valor por token nos temas A (padrao), B (alto contraste), C1/C2/C3 (daltonismo).
# Grupo: S=superficie T=texto G=grafico/foco R=recurso E=estado/efeito A=afiliacao F=feedback
T = {
 # token:            grupo, A padrao,  B alto-contraste, C1 protan,     C2 deutan,      C3 tritan
 "painel":              ("S", "#211D18", "#000000", "#211D18", "#211D18", "#211D18"),
 "painel-elevado":      ("S", "#2C2620", "#000000", "#2C2620", "#2C2620", "#2C2620"),
 "fundo-modal":         ("S", "#141210", "#000000", "#141210", "#141210", "#141210"),
 "trilho":              ("S", "#453C31", "#FFFFFF", "#453C31", "#453C31", "#453C31"),
 "slot":                ("S", "#2C2620", "#000000", "#2C2620", "#2C2620", "#2C2620"),
 "slot-ult":            ("S", "#3A2B1A", "#000000", "#3A2B1A", "#3A2B1A", "#3A2B1A"),
 "texto":               ("T", "#F2EAD8", "#FFFFFF", "#F2EAD8", "#F2EAD8", "#F2EAD8"),
 "texto-secundario":    ("T", "#D8CDB4", "#FFFFFF", "#D8CDB4", "#D8CDB4", "#D8CDB4"),
 "texto-desabilitado":  ("T", "#A79B84", "#C8C8C8", "#A79B84", "#A79B84", "#A79B84"),
 "numero":              ("T", "#F7F3E8", "#FFFFFF", "#F7F3E8", "#F7F3E8", "#F7F3E8"),
 "numero-alerta":       ("T", "#FFB03A", "#FFD23F", "#E69F00", "#E69F00", "#E69F00"),
 "borda":               ("G", "#9C8F78", "#FFFFFF", "#9C8F78", "#9C8F78", "#9C8F78"),
 "foco":                ("G", "#FFC94D", "#FFFF00", "#F0E442", "#F0E442", "#F0E442"),
 "foco-duplo":          ("G", "#FFFFFF", "#FFFFFF", "#FFFFFF", "#FFFFFF", "#FFFFFF"),
 "halo-marcador":       ("G", "#F2EAD8", "#FFFFFF", "#F2EAD8", "#F2EAD8", "#F2EAD8"),
 "hover":               ("G", "#7D6A52", "#FFFFFF", "#7D6A52", "#7D6A52", "#7D6A52"),
 "desabilitado-grafico":("G", "#8A7E68", "#C8C8C8", "#8A7E68", "#8A7E68", "#C8C8C8"),
 "selecao":             ("G", "#E07B39", "#FF9E45", "#E69F00", "#E69F00", "#D55E00"),
 "ouro":                ("R", "#E8B33A", "#FFD23F", "#E69F00", "#E69F00", "#E69F00"),
 "materiais":           ("R", "#D29A63", "#FFB066", "#56B4E9", "#56B4E9", "#CC79A7"),
 "suprimentos":         ("R", "#9CC184", "#8CF07A", "#009E73", "#009E73", "#E69F00"),
 "latente":             ("E", "#A8A094", "#E8E8E8", "#C8C8C8", "#C8C8C8", "#C8C8C8"),
 "preparado":           ("E", "#E3C565", "#FFE14D", "#F0E442", "#F0E442", "#E69F00"),
 "ativo":               ("E", "#E07B39", "#FF9E45", "#D55E00", "#D55E00", "#D55E00"),
 "contestado":          ("E", "#E8644F", "#FF7A66", "#CC79A7", "#CC79A7", "#CC79A7"),
 "convertido":          ("E", "#4FB3A9", "#4DE3D6", "#56B4E9", "#56B4E9", "#56B4E9"),
 "reconvertido":        ("E", "#8FC97F", "#8CF07A", "#009E73", "#009E73", "#E69F00"),
 "bloqueada":           ("E", "#B0A696", "#E8E8E8", "#C8C8C8", "#C8C8C8", "#C8C8C8"),
 "ilha-central":        ("E", "#E8E0D0", "#FFFFFF", "#F2EAD8", "#F2EAD8", "#F2EAD8"),
 "pronta":              ("E", "#4FB3A9", "#4DE3D6", "#56B4E9", "#56B4E9", "#CC79A7"),
 "falha":               ("E", "#E8644F", "#FF7A66", "#D55E00", "#D55E00", "#D55E00"),
 "gas":                 ("E", "#D3CE5F", "#E8FF6B", "#F0E442", "#F0E442", "#E69F00"),
 "silencio":            ("E", "#B4A8D8", "#CDB4FF", "#CC79A7", "#CC79A7", "#56B4E9"),
 "comuna":              ("A", "#E07B39", "#FF9E45", "#D55E00", "#D55E00", "#D55E00"),
 "corporacao":          ("A", "#93AAC4", "#8FC3FF", "#56B4E9", "#56B4E9", "#CC79A7"),
 "neutro":              ("A", "#A8A094", "#E8E8E8", "#C8C8C8", "#C8C8C8", "#C8C8C8"),
 "ganho":               ("F", "#6FBF7B", "#8CF07A", "#009E73", "#009E73", "#E69F00"),
 "gasto":               ("F", "#FFB03A", "#FFD23F", "#E69F00", "#E69F00", "#E69F00"),
 "erro-cancelamento":   ("F", "#E8644F", "#FF7A66", "#D55E00", "#D55E00", "#D55E00"),
 "confirmacao":         ("F", "#4FB3A9", "#4DE3D6", "#56B4E9", "#56B4E9", "#CC79A7"),
}
TEMAS = ["padrao", "alto-contraste", "protanopia", "deuteranopia", "tritanopia"]
GRUPOS = {"S": "superficies", "T": "texto", "G": "graficos-e-foco", "R": "recursos",
          "E": "estados-de-ilha-e-efeitos", "A": "afiliacao", "F": "feedback"}
TEXT_TOKENS = {"texto", "texto-secundario", "numero", "numero-alerta"}


def lum(hexv):
    h = hexv.lstrip("#")
    r, g, b = (int(h[i:i+2], 16) / 255 for i in (0, 2, 4))
    f = lambda c: c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)


def ratio(a, b):
    la, lb = lum(a), lum(b)
    hi, lo = max(la, lb), min(la, lb)
    return (hi + 0.05) / (lo + 0.05)


def main():
    cores = {}
    relatorio = {}
    falhas = []
    for ti, tema in enumerate(TEMAS):
        idx = 1 + ti
        painel = T["painel"][idx]
        cores[tema] = {}
        relatorio[tema] = {}
        for nome, vals in T.items():
            v = vals[idx]
            cores[tema][nome] = v
            r_painel = ratio(v, painel)
            relatorio[tema][nome] = round(r_painel, 2)
            piso = None
            if tema == "alto-contraste":
                piso = 7.0 if nome in TEXT_TOKENS else 4.5
                if vals[0] == "S" and nome not in ("trilho",):
                    piso = None  # superficie sobre superficie: sem piso proprio
            elif nome in TEXT_TOKENS:
                piso = 4.5
            elif vals[0] in ("G", "R", "E", "A", "F"):
                piso = 3.0
            if piso is not None and r_painel < piso:
                falhas.append(f"{tema}/{nome} {v} vs painel {painel}: {r_painel:.2f} < {piso}")
    doc = {
        "$schema": "tokens-ui-insurgencia/1",
        "versao": "0.1.0-provisoria",
        "data": "2026-12-12",
        "derivacao": {
            "pendente": "PENDENTE-001: assets/art-direction-brief.md ausente no disco em 2026-12-12; substituir quando a direcao de arte (001) for aprovada.",
            "papeis": "docs/GDD - Insurgencia.md SS13.3 (paleta por ilha [HIPOTESE]: Floresta verde-agua/terracota/cinza-pedra; Cidade cinza-concreto/ocre/faixa vermelha; Industrial ferrugem/grafite/amarelo; Delta verde-pantano/barro/azul-raso; Ilha Central gesso neutro) + cores literais do cliente (crates/cliente/src/main.rs, ex. texto HUD #EBF0FF/#FFF5DB, pedra #707576, terra #5C3B21).",
            "okabe_ito": "Paleta Color Universal Design de Okabe & Ito citada como base dos temas C1-C3. Fonte primaria [EV pagina]: https://jfly.uni-koeln.de/color/ (Color Universal Design / Colorblind Barrier Free, Okabe & Ito). Hex exatos [NV]: a pagina publica a paleta como imagem (Fig.17), nao como hex; valores usados sao reproducoes amplamente publicadas da paleta (#E69F00 #56B4E9 #009E73 #F0E442 #0072B2 #D55E00 #CC79A7), NAO extraidos da fonte - confirmar em fonte primaria antes de canonizar.",
            "licenca_valores": "valores numericos originais do projeto (sem licenca de terceiro); temas C derivados da paleta citada acima [NV hex].",
        },
        "referencia_logica": {"largura": 1920, "altura": 1080, "politica": "expand (cantos ancorados para fora; sintese SS7.3)"},
        "cores": {
            "grupos": GRUPOS,
            "tokens_por_tema": cores,
            "nota_fundo_modal": "fundo-modal usado com alfa 0.70 sobre o mundo (modal escurece 70%); trilho no tema B = #FFFFFF para manter trilha visivel >=4.5:1 sobre painel preto.",
            "pares_proibidos": "vermelho x verde e ambar x verde nunca como canal unico (XAG 102); todo token semantico pareia com forma/numero (briefings 014-021).",
        },
        "contraste_medido_vs_painel": relatorio,
        "contraste_pisos": {
            "texto": ">=4.5:1 (WCAG 1.4.3); alto-contraste >=7:1 (WCAG 1.4.6)",
            "graficos_essenciais": ">=3:1 (WCAG 1.4.11); alto-contraste >=4.5:1 (briefing 024 SS2)",
            "texto_desabilitado": ">=3:1 (inativo; XAG 102)",
        },
        "tipografia": {
            "familias": {
                "titulo": {"familia": "Oswald", "pesos": [500, 600, 700], "uso": "titulo, ilha, numeros grandes, contador de sincronia (015)", "arquivo": "[NV] vendorizacao do briefing 011 pendente"},
                "corpo": {"familia": "Noto Sans", "pesos": [400, 600, 700, 800], "uso": "corpo, dialogo, legendas, rotulos", "arquivo": "[NV] completar pesos (briefing 010)"},
                "numeros": {"familia": "Noto Sans Mono", "pesos": [400, 700], "uso": "numeros tabulares, % canalizacao, segundos de recarga", "arquivo": "[NV] briefing 012"},
                "display_opcional": {"familia": "Anton", "pesos": [400], "uso": "logo/tela-titulo apenas (P1)"},
                "alta_legibilidade": {"familia": "Atkinson Hyperlegible Next", "pesos": [400, 700], "uso": "toggle de alta legibilidade (012/022)"},
            },
            "escala_rem": {
                "base_px_pc": 18, "base_px_console_tv": 26,
                "faixa_percentual": [100, 125, 150, 175, 200],
                "mecanismo": "Bevy RemSize/Val::Rem (bevy_ui/bevy_text 0.20.1); pisos XAG 101 (PC 18px, console/TV 26px @1080p, ate 200%)",
                "papeis": {
                    "legenda": {"familia": "corpo", "peso": 400, "rem": 1.0},
                    "corpo": {"familia": "corpo", "peso": 400, "rem": 1.0},
                    "corpo-destaque": {"familia": "corpo", "peso": 600, "rem": 1.167},
                    "rotulo-recurso": {"familia": "corpo", "peso": 600, "rem": 1.0},
                    "numero-recurso": {"familia": "numeros", "peso": 700, "rem": 1.167},
                    "segundos-recarga": {"familia": "numeros", "peso": 700, "rem": 1.333},
                    "percentual-canalizacao": {"familia": "numeros", "peso": 700, "rem": 1.167},
                    "nome-acao-canalizacao": {"familia": "corpo", "peso": 600, "rem": 1.167},
                    "titulo-ilha": {"familia": "titulo", "peso": 600, "rem": 1.5},
                    "contador-sincronia": {"familia": "titulo", "peso": 700, "rem": 2.5},
                    "titulo-tela": {"familia": "titulo", "peso": 700, "rem": 2.0},
                    "nivel-desbloqueio": {"familia": "numeros", "peso": 700, "rem": 1.0},
                },
            },
        },
        "espacamentos_logicos": {"grade_base": 4, "valores": [0, 4, 8, 12, 16, 24, 32, 48],
            "entre_alvos_minimo": 8, "painel_recursos_largura_max_pct": 15},
        "raios_logicos": {"painel": 6, "painel_alerta": 6, "modal": 8, "botao": 4, "slot": 6, "slot_ultimo": 8, "chip_circular": 999, "tooltip": 6},
        "bordas_logicas": {"painel": 2, "botao": 2, "foco_externo": 2, "foco_interno": 2, "nota": "foco = contorno duplo (foco + foco-duplo), forma alem da cor; altura do alvo identica em todos os estados"},
        "alvos_minimos_logicos": {"piso_wcag_2_5_8": 24, "desenho_botoes_e_controles": 44, "slot_habilidade": 56,
            "slot_ultimo_fator": 1.35, "slot_ultimo": 76, "polegar_slider_diametro": 24, "area_slider": 44},
        "temas": {
            "padrao": "Tema A: paleta material SS13.3 sobre superficies grafite-quentes; texto osso.",
            "alto-contraste": "Tema B: superficies pretas, texto/graficos elevados a >=7:1 (texto) / >=4.5:1 (graficos essenciais) medidos abaixo.",
            "protanopia": "Tema C1 [NV hex Okabe-Ito]: semanticos trocados por laranja/azul-celeste/amarelo/roxo-avermelhado; superficies/texto do tema A; formas intactas.",
            "deuteranopia": "Tema C2 [NV hex Okabe-Ito]: idem C1 com permutacoes documentadas nos valores; formas intactas.",
            "tritanopia": "Tema C3 [NV hex Okabe-Ito]: evita azul/amarelo como canal unico (fraqueza azul-amarelo); laranja/vermelhao/roxo predominam; formas intactas.",
        },
        "adoção_nos_briefings": "013 paineis/botoes, 014 slots, 015 contador anel, 016 barra, 017 recursos, 019-021 icones (tinta sobre painel), 022 legendas, 023 atlas herdam estes tokens; troca de tema = troca de tabela, sem redesenho de icone (tint).",
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(doc, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"tokens: {len(T)} tokens x {len(TEMAS)} temas -> {OUT}")
    for tema in TEMAS:
        sup = [n for n, v in T.items() if v[0] == "S"]
        txt = [relatorio[tema][n] for n in TEXT_TOKENS]
        print(f"  {tema}: texto min {min(txt):.2f}:1 | pares GCESemanticos min {min(relatorio[tema][n] for n in T if T[n][0] in ('G','R','E','A','F')):.2f}:1")
    if falhas:
        print("FALHAS DE CONTRASTE:")
        for f in falhas:
            print("  " + f)
    else:
        print("CONTRASTE OK: todos os pares declarados nos pisos (texto A/C >=4.5, B >=7; graficos >=3, B >=4.5)")


if __name__ == "__main__":
    main()
