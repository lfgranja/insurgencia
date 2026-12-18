#!/usr/bin/env python3
"""Instancia as fontes variáveis do google/fonts em TTFs estáticos (briefings 007/010/011/012).

Baixa (se ausente no cache) os arquivos variáveis/estáticos de
raw.githubusercontent.com/google/fonts/main/ofl/<família>/ e instancia pesos
com fontTools.varLib.instancer (updateFontNames=True, para a name table refletir
o peso). Anton é copiada direta (estática única publicada). Não sobrescreve
assets/fonts/NotoSans-Regular.ttf (arquivo que o cliente carrega hoje).

Uso: python3 tools/originals/fontes-007/instanciar.py [--src-dir DIR]
"""
import argparse
import shutil
import urllib.request
from pathlib import Path

from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

RAW = "https://raw.githubusercontent.com/google/fonts/main/ofl"

# (família google/fonts, arquivo-fonte, URL crua)
SOURCES = {
    "notosans": ("NotoSans[wdth,wght].ttf", f"{RAW}/notosans/NotoSans%5Bwdth%2Cwght%5D.ttf"),
    "oswald": ("Oswald[wght].ttf", f"{RAW}/oswald/Oswald%5Bwght%5D.ttf"),
    "anton": ("Anton-Regular.ttf", f"{RAW}/anton/Anton-Regular.ttf"),
    "notosansmono": (
        "NotoSansMono[wdth,wght].ttf",
        f"{RAW}/notosansmono/NotoSansMono%5Bwdth%2Cwght%5D.ttf",
    ),
    "atkinsonhyperlegiblenext": (
        "AtkinsonHyperlegibleNext[wght].ttf",
        f"{RAW}/atkinsonhyperlegiblenext/AtkinsonHyperlegibleNext%5Bwght%5D.ttf",
    ),
}

# destino -> (família-fonte, eixos pinados ou None para cópia direta)
TARGETS = [
    ("assets/fonts/noto-sans/NotoSans-Regular.ttf", "notosans", {"wght": 400, "wdth": 100}),
    ("assets/fonts/noto-sans/NotoSans-SemiBold.ttf", "notosans", {"wght": 600, "wdth": 100}),
    ("assets/fonts/noto-sans/NotoSans-Bold.ttf", "notosans", {"wght": 700, "wdth": 100}),
    ("assets/fonts/noto-sans/NotoSans-ExtraBold.ttf", "notosans", {"wght": 800, "wdth": 100}),
    ("assets/fonts/oswald/Oswald-Medium.ttf", "oswald", {"wght": 500}),
    ("assets/fonts/oswald/Oswald-SemiBold.ttf", "oswald", {"wght": 600}),
    ("assets/fonts/oswald/Oswald-Bold.ttf", "oswald", {"wght": 700}),
    ("assets/fonts/anton/Anton-Regular.ttf", "anton", None),
    ("assets/fonts/noto-sans-mono/NotoSansMono-Regular.ttf", "notosansmono", {"wght": 400, "wdth": 100}),
    ("assets/fonts/noto-sans-mono/NotoSansMono-Bold.ttf", "notosansmono", {"wght": 700, "wdth": 100}),
    (
        "assets/fonts/atkinson-hyperlegible-next/AtkinsonHyperlegibleNext-Regular.ttf",
        "atkinsonhyperlegiblenext",
        {"wght": 400},
    ),
    (
        "assets/fonts/atkinson-hyperlegible-next/AtkinsonHyperlegibleNext-Bold.ttf",
        "atkinsonhyperlegiblenext",
        {"wght": 700},
    ),
]

OFL_DEST = {
    "notosans": "assets/fonts/noto-sans/OFL.txt",
    "oswald": "assets/fonts/oswald/OFL.txt",
    "anton": "assets/fonts/anton/OFL.txt",
    "notosansmono": "assets/fonts/noto-sans-mono/OFL.txt",
    "atkinsonhyperlegiblenext": "assets/fonts/atkinson-hyperlegible-next/OFL.txt",
}


def fetch(url: str, dest: Path) -> Path:
    if not dest.exists() or dest.stat().st_size == 0:
        dest.parent.mkdir(parents=True, exist_ok=True)
        print(f"download {url} -> {dest}")
        urllib.request.urlretrieve(url, dest)  # noqa: S310 - URL oficial fixa acima
    return dest


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--src-dir", type=Path, default=Path("/tmp/opencode/fonts007-src"))
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[3])
    args = parser.parse_args()
    root = args.root

    src_paths = {}
    for family, (filename, url) in SOURCES.items():
        src_paths[family] = fetch(url, args.src_dir / filename)

    for rel_dest, family, axes in TARGETS:
        dest = root / rel_dest
        dest.parent.mkdir(parents=True, exist_ok=True)
        if axes is None:
            shutil.copyfile(src_paths[family], dest)
            print(f"copy  {src_paths[family].name} -> {rel_dest}")
        else:
            font = TTFont(src_paths[family])
            instantiateVariableFont(font, axes, inplace=True, updateFontNames=True)
            font.save(dest)
            name2 = font["name"].getDebugName(2)
            name4 = font["name"].getDebugName(4)
            print(f"inst  {rel_dest} axes={axes} name2={name2!r} name4={name4!r} "
                  f"os2={font['OS/2'].usWeightClass}")

    for family, rel_dest in OFL_DEST.items():
        dest = root / rel_dest
        fetch(f"{RAW}/{family}/OFL.txt", dest)
        print(f"OFL   {rel_dest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
