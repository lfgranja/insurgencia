#!/usr/bin/env python3
"""Exports 008 (favicon) e 009 (icone de app) a partir dos mestres 002.

Sem desenho novo: fundo grafite #23272B (token 001) + simbolo cor-sobre-escuro
(reverso) ou variante pequena sobre grafite. Uso:
python3 tools/originals/marca/produzir_favicon_app.py
"""
import json
import shutil
from pathlib import Path

from PIL import Image

RAIZ = Path(__file__).resolve().parents[3]
ORIG = RAIZ / "tools/originals/marca"
FAV = RAIZ / "assets/core/ui/favicon"
APP = RAIZ / "assets/core/ui/app"
GRAFITE = (35, 39, 43, 255)

SIMBOLO_ESCURO = ORIG / "marca-simbolo-cor-escuro.png"        # 2048, transparente
SIMBOLO_PEQUENO_ESCURO = ORIG / "marca-simbolo-pequeno-escuro.png"  # 512, grafite cheio


def selo(tamanho, fracao):
    """Quadrado opaco grafite com o simbolo completo centrado (fracao do lado)."""
    base = Image.new("RGBA", (tamanho, tamanho), GRAFITE)
    simbolo = Image.open(SIMBOLO_ESCURO).convert("RGBA")
    lado = round(tamanho * fracao)
    simbolo = simbolo.resize((lado, lado), Image.LANCZOS)
    base.alpha_composite(simbolo, ((tamanho - lado) // 2, (tamanho - lado) // 2))
    return base


def produzir_008():
    FAV.mkdir(parents=True, exist_ok=True)
    pequeno = Image.open(SIMBOLO_PEQUENO_ESCURO).convert("RGBA")
    pequeno.save(FAV / "favicon.ico", sizes=[(16, 16), (32, 32), (48, 48)])
    print("favicon.ico (16/32/48)")
    pequeno.resize((32, 32), Image.LANCZOS).save(FAV / "favicon-32x32.png")
    shutil.copyfile(ORIG / "marca-simbolo-pequeno-escuro.svg", FAV / "favicon.svg")
    print("favicon.svg (copia da variante pequena sobre grafite)")
    selo(180, 0.80).save(FAV / "apple-touch-icon.png")
    selo(192, 0.80).save(FAV / "icon-192.png")
    selo(512, 0.80).save(FAV / "icon-512.png")
    selo(512, 0.80).save(FAV / "icon-maskable-512.png")  # arte <= 80% centrais (medido na validacao)
    manifesto = {
        "name": "Insurgência",
        "short_name": "Insurgência",
        "background_color": "#23272B",
        "theme_color": "#23272B",
        "icons": [
            {"src": "icon-192.png", "sizes": "192x192", "type": "image/png", "purpose": "any"},
            {"src": "icon-512.png", "sizes": "512x512", "type": "image/png", "purpose": "any"},
            {"src": "icon-maskable-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable"},
        ],
    }
    (FAV / "site.webmanifest").write_text(
        json.dumps(manifesto, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print("apple-touch-icon/icon-192/icon-512/icon-maskable-512/site.webmanifest")


def produzir_009():
    APP.mkdir(parents=True, exist_ok=True)
    selo(512, 0.80).save(APP / "icon-app-512.png")
    grande = selo(1024, 0.80)
    grande.save(APP / "icon-app-1024.png")
    grande.save(APP / "icon-app.ico",
                sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    print("icon-app-512/1024/.ico (16-256)")
    try:
        grande.save(APP / "icon-app.icns",
                    sizes=[(16, 16), (32, 32), (64, 64), (128, 128),
                           (256, 256), (512, 512), (1024, 1024)])
        print("icon-app.icns OK via PIL")
    except Exception as exc:  # registra e segue so com ico/png (instrucao do passe)
        print(f"icon-app.icns FALHOU via PIL: {type(exc).__name__}: {exc}")


if __name__ == "__main__":
    produzir_008()
    produzir_009()
    print("OK")
