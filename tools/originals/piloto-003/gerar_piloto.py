#!/usr/bin/env python3
"""Gera o piloto sintético 003 (fora do pacote): triangulo-teste.glb + piloto.png.

GLB mínimo válido escrito à mão com struct+json (1 triângulo, POSITION/NORMAL/
índices, sem extensões glTF) e PNG 64x64 via PIL. Determinístico: sem datas
embutidas; regerar sobrescreve os dois arquivos com o mesmo conteúdo lógico.
Validar com check_asset_manifest.py via manifesto temporário (ver
docs/governance/asset-pipeline.md, passo a passo do piloto).
"""
from __future__ import annotations

import json
import struct
from pathlib import Path

DESTINO = Path(__file__).resolve().parent


def chunk(tipo: bytes, dados: bytes) -> bytes:
    return struct.pack("<I4s", len(dados), tipo) + dados


def gerar_glb(destino: Path) -> None:
    posicoes = struct.pack("<9f", -0.5, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.5, 0.0)
    normais = struct.pack("<9f", 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0)
    indices = struct.pack("<3H", 0, 1, 2)
    binario = posicoes + normais + indices
    binario += b"\0" * (-len(binario) % 4)  # padding do chunk BIN até múltiplo de 4
    gltf = {
        "asset": {"version": "2.0", "generator": "insurgencia piloto-003 (gerar_piloto.py)"},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0, "name": "triangulo-teste"}],
        "meshes": [
            {
                "name": "triangulo-teste",
                "primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1}, "indices": 2, "mode": 4}],
            }
        ],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3",
             "min": [-0.5, 0.0, 0.0], "max": [0.5, 0.5, 0.0]},
            {"bufferView": 1, "componentType": 5126, "count": 3, "type": "VEC3"},
            {"bufferView": 2, "componentType": 5123, "count": 3, "type": "SCALAR"},
        ],
        "bufferViews": [
            {"buffer": 0, "byteOffset": 0, "byteLength": len(posicoes), "target": 34962},
            {"buffer": 0, "byteOffset": len(posicoes), "byteLength": len(normais), "target": 34962},
            {"buffer": 0, "byteOffset": len(posicoes) + len(normais), "byteLength": len(indices), "target": 34963},
        ],
        "buffers": [{"byteLength": len(binario)}],
    }
    js = json.dumps(gltf, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    js += b" " * (-len(js) % 4)  # padding do chunk JSON (espaços) até múltiplo de 4
    corpo = chunk(b"JSON", js) + chunk(b"BIN\0", binario)
    cabecalho = struct.pack("<4sII", b"glTF", 2, 12 + len(corpo))
    destino.write_bytes(cabecalho + corpo)


def gerar_png(destino: Path) -> None:
    from PIL import Image, ImageDraw

    img = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    draw.polygon([(32, 6), (58, 54), (6, 54)], fill=(32, 200, 160, 255))
    img.save(destino, format="PNG")


def main() -> None:
    gerar_glb(DESTINO / "triangulo-teste.glb")
    gerar_png(DESTINO / "piloto.png")
    print("piloto-003: triangulo-teste.glb e piloto.png gerados em", DESTINO)


if __name__ == "__main__":
    main()
