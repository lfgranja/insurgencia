#!/usr/bin/env python3
"""Valida os artefatos 013-024 e grava tools/originals/manifest-fragments/013-024.json.

Validacoes: XML parse dos 63 SVG mestres; PIL abre todos os PNGs de icone com
dimensao por familia (256 hab/item, 128 rec/estado/efeito, 64 marc), alfa real
e conteudo nao vazio; paineis abrem; tokens.json 40x5; inventario Kenney 41
linhas; atlas jsons conferem com os PNGs. Hashes sha256 sobre os arquivos criados.
"""
import csv
import hashlib
import json
import pathlib
import xml.etree.ElementTree as ET

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parents[3]
UI = ROOT / "assets/core/ui"
TOOLS = ROOT / "tools/originals/ui"


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def tam_esperado(slug):
    if slug.startswith(("hab-", "item-")):
        return 256
    if slug.startswith("marc-"):
        return 64
    return 128


def briefing_ids(rel):
    parts = rel.split("/")
    nome = parts[-1]
    if "prompts/kenney" in rel:
        return ["018"]
    if "atlas" in rel:
        return ["023"]
    if nome == "tokens.json":
        return ["013", "024"]
    if "paineis" in rel:
        if nome.startswith("slot"):
            return ["013", "014"]
        if nome.startswith("barra"):
            return ["013", "016"]
        if nome.startswith("legenda"):
            return ["013", "022"]
        if nome.startswith("painel-recursos"):
            return ["013", "017"]
        return ["013"]
    if "icones/" in rel:
        slug = nome.rsplit(".", 1)[0]
        if slug.startswith("hab-"):
            return ["019"]
        if slug.startswith("marc-"):
            return ["021"]
        return ["020"]
    if nome == "gen_tokens.py":
        return ["013", "024"]
    if nome == "gen_icones.py":
        return ["019", "020", "021"]
    if nome == "gen_prompts.py":
        return ["018"]
    if nome == "gen_paineis.py":
        return ["013", "014", "016", "017", "022"]
    if nome == "gen_atlas.py":
        return ["023"]
    return []


def main():
    erros = []
    # 1) SVG mestres: XML valido
    svgs = sorted((TOOLS / "icones").glob("*.svg"))
    for s in svgs:
        try:
            ET.parse(s)
        except Exception as e:  # noqa: BLE001 - registro de QA, nao fluxo de producao
            erros.append(f"SVG invalido {s.name}: {e}")
    # 2) PNGs de icone: dimensoes por familia + alfa real + nao vazio
    pngs = sorted((UI / "icones").glob("*.png"))
    for p in pngs:
        im = Image.open(p)
        exp = tam_esperado(p.stem)
        if im.size != (exp, exp):
            erros.append(f"icone {p.name}: {im.size} != esperado {exp}x{exp}")
        if im.mode != "RGBA":
            erros.append(f"icone {p.name}: modo {im.mode} != RGBA")
        else:
            lo, hi = im.getchannel("A").getextrema()
            if lo != 0 or hi != 255:
                erros.append(f"icone {p.name}: alfa extrema {lo},{hi}")
            if im.getchannel("A").getbbox() is None:
                erros.append(f"icone {p.name}: totalmente transparente")
    if len(pngs) < 60:
        erros.append(f"contagem de icones PNG {len(pngs)} < 60")
    # 3) paineis
    paineis = sorted((UI / "paineis").glob("*.png"))
    for p in paineis:
        Image.open(p).verify()
    # 4) tokens 40x5
    tok = json.loads((UI / "tokens.json").read_text(encoding="utf-8"))
    n_tok = len(tok["cores"]["tokens_por_tema"]["padrao"])
    if n_tok != 40 or len(tok["cores"]["tokens_por_tema"]) != 5:
        erros.append(f"tokens: {n_tok} tokens / {len(tok['cores']['tokens_por_tema'])} temas (esperado 40x5)")
    # 5) kenney 41
    with open(UI / "prompts/kenney/inventario.csv", encoding="utf-8") as f:
        linhas = list(csv.DictReader(f))
    if len(linhas) != 41:
        erros.append(f"kenney inventario.csv: {len(linhas)} linhas != 41")
    # 6) atlas
    atlas = json.loads((UI / "atlas/icones-atlas.json").read_text(encoding="utf-8"))
    if atlas["celulas_total"] != len(pngs):
        erros.append(f"atlas misto: {atlas['celulas_total']} celulas != {len(pngs)} icones")
    Image.open(UI / "atlas/icones-atlas.png").verify()

    # fragmento de manifesto (hashes sobre arquivos criados)
    candidatos = []
    candidatos += [UI / "tokens.json"]
    candidatos += sorted((UI / "icones").glob("*.png"))
    candidatos += sorted((TOOLS / "icones").glob("*.svg"))
    candidatos += sorted((UI / "paineis").iterdir())
    candidatos += sorted((UI / "prompts/kenney").rglob("*"))
    candidatos += sorted((UI / "atlas").iterdir())
    candidatos += sorted(TOOLS.glob("gen_*.py"))
    entradas = []
    for p in candidatos:
        if not p.is_file():
            continue
        rel = str(p.relative_to(ROOT))
        kenney = "prompts/kenney" in rel and p.suffix == ".png"
        entradas.append({
            "caminho": rel,
            "sha256": sha(p),
            "bytes": p.stat().st_size,
            "licenca_spdx": "CC0-1.0" if kenney else "MIT",
            "briefing_ids": briefing_ids(rel),
            "estado": "cc0-curadoria" if kenney else "original",
        })
    frag = {
        "fragmento": "013-024",
        "data": "2026-12-12",
        "licenca_originais": "MIT (projeto Insurgencia)",
        "licenca_kenney": "CC0-1.0 (pack Kenney Input Prompts 1.5A; LICENSE-kenney-input-prompts.txt arquivada)",
        "pendencias_NOK": [
            "PENDENTE-001: assets/art-direction-brief.md ausente; tokens derivados de GDD SS13.3 + cores do cliente.",
            "Okabe-Ito: pagina primaria [EV] https://jfly.uni-koeln.de/color/ ; hex exatos [NV] (paleta publicada como imagem Fig.17).",
            "Testes cegos de leitura 16/24px (019/020/021) e simulacao de daltonismo (024) nao executados: [NV].",
            "Modo 9-slice/shader conico (014/015) e inset de safe-area: [NV] spike do cliente (nao editado nesta tarefa).",
            "hab-cmp-w-alt (pegadas): variante de postura; leitura esperada em contexto (tooltip), teste cego [NV].",
        ],
        "validacao": {
            "svg_mestres_parseados": len(svgs),
            "icones_png": len(pngs),
            "icones_256": sum(1 for p in pngs if p.stat() and Image.open(p).width == 256),
            "icones_128": sum(1 for p in pngs if Image.open(p).width == 128),
            "icones_64": sum(1 for p in pngs if Image.open(p).width == 64),
            "paineis_png": len(paineis),
            "tokens": n_tok,
            "prompts_kenney": len(linhas),
            "erros": erros,
            "resultado": "OK" if not erros else "ERROS (ver lista)",
        },
        "arquivos": entradas,
    }
    dest = ROOT / "tools/originals/manifest-fragments/013-024.json"
    dest.write_text(json.dumps(frag, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"validacao: SVG {len(svgs)} | PNG icones {len(pngs)} "
          f"(256={frag['validacao']['icones_256']}, 128={frag['validacao']['icones_128']}, 64={frag['validacao']['icones_64']}) "
          f"| paineis {len(paineis)} | tokens {n_tok}x5 | kenney {len(linhas)}")
    print(f"manifesto: {len(entradas)} entradas -> {dest}")
    if erros:
        print("ERROS:")
        for e in erros:
            print("  " + e)
    else:
        print("VALIDACAO OK: XML parse + PIL dimensoes/alfa + contagens conferem")
    return 0 if not erros else 1


if __name__ == "__main__":
    raise SystemExit(main())
