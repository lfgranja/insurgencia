#!/usr/bin/env python3
"""Empacota os PNGs de icone em grade -> atlas (briefings 023 + tarefa 013-024).

Saidas:
- assets/core/ui/atlas/icones-atlas.png + icones-atlas.json (misto, grade unica,
  celula 264 = 256 + padding 8; coords por slug com x/y/w/h nativos)
- assets/core/ui/atlas/ui-atlas-256.png/.json, ui-atlas-128.png/.json,
  ui-atlas-64.png/.json (familias segregadas do briefing 023, padding 4px)
Ordem de celulas: ordem estavel por slug (alfabetica dentro da familia).
Deterministico: mesma entrada -> mesmos bytes (PNG salvo sem metadata variavel).
"""
import json
import pathlib

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parents[3]
ICONS = ROOT / "assets/core/ui/icones"
OUT = ROOT / "assets/core/ui/atlas"


def pack(items, cols, cell, pad, path_png, path_json, titulo):
    rows = (len(items) + cols - 1) // cols
    W, H = cols * cell, rows * cell
    atlas = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    coords = {}
    report = []
    for i, (slug, p) in enumerate(items):
        im = Image.open(p).convert("RGBA")
        cx, cy = (i % cols) * cell, (i // cols) * cell
        x, y = cx + pad, cy + pad
        atlas.paste(im, (x, y), im)
        coords[slug] = {"x": x, "y": y, "w": im.width, "h": im.height,
                        "celula": i, "arquivo_fonte": f"assets/core/ui/icones/{slug}.png"}
        report.append(slug)
    atlas.save(path_png, optimize=False)
    data = {
        "titulo": titulo,
        "formato": "RGBA8",
        "grade": {"colunas": cols, "linhas": rows, "celula_px": cell, "padding_px": pad},
        "dimensoes_atlas": [W, H],
        "celulas_total": len(items),
        "ordem_celulas_estavel": True,
        "coordenadas_por_slug": coords,
        "bytes_png": path_png.stat().st_size,
    }
    path_json.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    area_ocupada = sum(Image.open(p).width * Image.open(p).height for _s, p in items)
    desperdicio = round(100 * (1 - area_ocupada / (W * H)), 1)
    print(f"{path_png.name}: {len(items)} celulas, {W}x{H}, {data['bytes_png']} bytes, desperdicio {desperdicio}%")
    return data


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    todos = sorted(ICONS.glob("*.png"))
    itens = [(p.stem, p) for p in todos]
    # atlas misto (tarefa): celula 264 abriga o maior (256) com padding 8
    pack(itens, cols=8, cell=264, pad=4,
         path_png=OUT / "icones-atlas.png", path_json=OUT / "icones-atlas.json",
         titulo="Atlas misto de icones de UI (019+020+021)")
    # familias segregadas (briefing 023): padding 4 entre celulas
    for size, cols in ((256, 6), (128, 8), (64, 8)):
        fam = [(s, p) for s, p in itens if Image.open(p).width == size]
        pack(fam, cols=cols, cell=size + 8, pad=4,
             path_png=OUT / f"ui-atlas-{size}.png", path_json=OUT / f"ui-atlas-{size}.json",
             titulo=f"Atlas UI familia {size}px (briefing 023)")


if __name__ == "__main__":
    main()
