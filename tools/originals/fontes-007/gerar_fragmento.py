#!/usr/bin/env python3
"""Gera tools/originals/manifest-fragments/007-010-012.json com hashes reais.

Fragmento no mesmo schema de tools/originals/manifest-fragments/003.json
({"arquivos":[...]}, campos de scripts/ci/check_asset_manifest.py); NÃO mescla
em assets/manifest.json — merge é do integrador. Uso:
  python3 tools/originals/fontes-007/gerar_fragmento.py
"""
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
RAW = "https://raw.githubusercontent.com/google/fonts/main/ofl"
DATE = "2026-12-12"

VARIAVEL = {
    "notosans": f"{RAW}/notosans/NotoSans%5Bwdth%2Cwght%5D.ttf",
    "oswald": f"{RAW}/oswald/Oswald%5Bwght%5D.ttf",
    "anton": f"{RAW}/anton/Anton-Regular.ttf",
    "notosansmono": f"{RAW}/notosansmono/NotoSansMono%5Bwdth%2Cwght%5D.ttf",
    "atkinson": f"{RAW}/atkinsonhyperlegiblenext/AtkinsonHyperlegibleNext%5Bwght%5D.ttf",
}
AUTOR = {
    "notosans": "The Noto Project Authors",
    "oswald": "The Oswald Project Authors",
    "anton": "The Anton Project Authors",
    "notosansmono": "The Noto Project Authors",
    "atkinson": "The Atkinson Hyperlegible Next Project Authors",
}
# (id, caminho, família-fonte, detalhe de instanciação, setas ausentes?)
TTFS = [
    ("010-noto-sans-regular", "assets/fonts/noto-sans/NotoSans-Regular.ttf", "notosans", "instanciada de NotoSans[wdth,wght].ttf wght=400 wdth=100", True),
    ("010-noto-sans-semibold", "assets/fonts/noto-sans/NotoSans-SemiBold.ttf", "notosans", "instanciada de NotoSans[wdth,wght].ttf wght=600 wdth=100", True),
    ("010-noto-sans-bold", "assets/fonts/noto-sans/NotoSans-Bold.ttf", "notosans", "instanciada de NotoSans[wdth,wght].ttf wght=700 wdth=100", True),
    ("010-noto-sans-extrabold", "assets/fonts/noto-sans/NotoSans-ExtraBold.ttf", "notosans", "instanciada de NotoSans[wdth,wght].ttf wght=800 wdth=100", True),
    ("011-oswald-medium", "assets/fonts/oswald/Oswald-Medium.ttf", "oswald", "instanciada de Oswald[wght].ttf wght=500", True),
    ("011-oswald-semibold", "assets/fonts/oswald/Oswald-SemiBold.ttf", "oswald", "instanciada de Oswald[wght].ttf wght=600", True),
    ("011-oswald-bold", "assets/fonts/oswald/Oswald-Bold.ttf", "oswald", "instanciada de Oswald[wght].ttf wght=700", True),
    ("012-anton-regular", "assets/fonts/anton/Anton-Regular.ttf", "anton", "cópia direta do estático publicado Anton-Regular.ttf", False),
    ("012-noto-sans-mono-regular", "assets/fonts/noto-sans-mono/NotoSansMono-Regular.ttf", "notosansmono", "instanciada de NotoSansMono[wdth,wght].ttf wght=400 wdth=100", False),
    ("012-noto-sans-mono-bold", "assets/fonts/noto-sans-mono/NotoSansMono-Bold.ttf", "notosansmono", "instanciada de NotoSansMono[wdth,wght].ttf wght=700 wdth=100", False),
    ("012-atkinson-hyperlegible-next-regular", "assets/fonts/atkinson-hyperlegible-next/AtkinsonHyperlegibleNext-Regular.ttf", "atkinson", "instanciada de AtkinsonHyperlegibleNext[wght].ttf wght=400", True),
    ("012-atkinson-hyperlegible-next-bold", "assets/fonts/atkinson-hyperlegible-next/AtkinsonHyperlegibleNext-Bold.ttf", "atkinson", "instanciada de AtkinsonHyperlegibleNext[wght].ttf wght=700", True),
]
OFLS = [
    ("010-noto-sans-ofl", "assets/fonts/noto-sans/OFL.txt", "notosans"),
    ("011-oswald-ofl", "assets/fonts/oswald/OFL.txt", "oswald"),
    ("012-anton-ofl", "assets/fonts/anton/OFL.txt", "anton"),
    ("012-noto-sans-mono-ofl", "assets/fonts/noto-sans-mono/OFL.txt", "notosansmono"),
    ("012-atkinson-hyperlegible-next-ofl", "assets/fonts/atkinson-hyperlegible-next/OFL.txt", "atkinson"),
]
FAM_OFL_DIR = {"atkinson": "atkinsonhyperlegiblenext"}


def entry(entry_id, caminho, tipo, autor, fonte_url, restricoes):
    p = ROOT / caminho
    return {
        "autor": autor,
        "bytes": p.stat().st_size,
        "caminho": caminho,
        "data_aquisicao": DATE,
        "estado": "final",
        "fonte_url": fonte_url,
        "id": entry_id,
        "licenca_spdx": "OFL-1.1",
        "restricoes": restricoes,
        "sha256": hashlib.sha256(p.read_bytes()).hexdigest(),
        "tecnico": {"alpha": None, "loudness": None, "textura_max": None, "triangulos": None},
        "tipo": tipo,
        "verificacao": {
            "aprovado_por": None,
            "em_engine": None,
            "gltf_validator": None,
            "raster_qa": "auditoria de cmap em tools/originals/fontes-007/auditoria-glifos.md; "
                         "inspeção visual e smoke em-engine [NV] pendentes",
        },
    }


def main() -> int:
    arquivos = []
    for entry_id, caminho, fam, detalhe, sem_setas in TTFS:
        restricoes = [
            "OFL-1.1: manter o OFL.txt da família junto ao binário; não vender a fonte isoladamente",
            "sem subset aplicado (arquivo completo); subset só após auditoria de fallback [NV]",
            detalhe + " com fontTools.varLib.instancer (updateFontNames=True); peso conferido via name table/OS/2",
            "nenhum Reserved Font Name especificado após a linha de copyright do OFL arquivado",
        ]
        if sem_setas:
            restricoes.append("setas ↑↓←→ ausentes no cmap — [NV/bloqueio de subset-fallback]; "
                              "usar ícone-imagem (briefings 011/019–021) ou família com o glifo")
        arquivos.append(entry(entry_id, caminho, "fonte", AUTOR[fam], VARIAVEL[fam], restricoes))
    for entry_id, caminho, fam in OFLS:
        fam_dir = FAM_OFL_DIR.get(fam, fam)
        arquivos.append(entry(
            entry_id, caminho, "licenca", AUTOR[fam], f"{RAW}/{fam_dir}/OFL.txt",
            ["texto integral do OFL-1.1 da família; snapshot de 2026-12-12 do google/fonts (raw)"],
        ))
    out = ROOT / "tools/originals/manifest-fragments/007-010-012.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps({"arquivos": arquivos}, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
                   encoding="utf-8")
    print(f"{out}: {len(arquivos)} entradas")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
