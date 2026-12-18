#!/usr/bin/env python3
"""Baixa Kenney Input Prompts CC0 e extrai a curadoria de 41 pecas (briefing 018).

Fontes [EV]: pagina https://kenney.nl/assets/input-prompts (selo CC0, 1.500 assets,
64x64); link de download assinado via https://kenney.nl/download-link/<id> obtido
do atributo data-download-id da pagina; LICENSE do pack (CC0) copiada verbatim.
So familias teclado/Xbox/PlayStation/generico (Default). Nenhum logotipo: as
pecas PS sao as formas genericas ○×△□ do pacote (cross, nao X com marca).
"""
import csv
import hashlib
import io
import json
import pathlib
import re
import urllib.request
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = ROOT / "assets/core/ui/prompts/kenney"
UA = ("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/130 Safari/537.36")
PAGE = "https://kenney.nl/assets/input-prompts"

# (familia_destino, arquivo_fonte_no_zip_default, funcao_gdd_12_2)
CURADORIA = [
    # teclado: molduras em branco (letra = texto vivo; remapeamento sem redesenho)
    ("teclado", "keyboard_outline.png", "moldura-tecla-em-branco (1 tecla)"),
    ("teclado", "keyboard_space.png", "moldura-barra-de-espaco / sinalizar sincronia"),
    ("teclado", "keyboard_enter.png", "moldura-tecla-larga / confirmar"),
    ("teclado", "keyboard_escape.png", "cancelar / fechar mapa (M) / sair de menu"),
    ("teclado", "keyboard_arrow_up.png", "alternativa mover: seta cima"),
    ("teclado", "keyboard_arrow_down.png", "alternativa mover: seta baixo"),
    ("teclado", "keyboard_arrow_left.png", "alternativa mover: seta esquerda"),
    ("teclado", "keyboard_arrow_right.png", "alternativa mover: seta direita"),
    ("teclado", "mouse_left.png", "interagir (botao esquerdo) / canalizar alt."),
    ("teclado", "mouse_right.png", "mover (botao direito do mouse)"),
    ("teclado", "mouse.png", "mouse (clique/mover generico)"),
    # Xbox Series (Default)
    ("xbox", "xbox_button_a.png", "sinalizar sincronia (proposta [SUPOSICAO] GDD)"),
    ("xbox", "xbox_button_b.png", "interagir/canalizar (proposta [SUPOSICAO])"),
    ("xbox", "xbox_button_x.png", "habilidade (proposta [SUPOSICAO])"),
    ("xbox", "xbox_button_y.png", "habilidade (proposta [SUPOSICAO])"),
    ("xbox", "xbox_lb.png", "sair da ilha manter 1s (proposta [SUPOSICAO])"),
    ("xbox", "xbox_rb.png", "confirmar habilidade (proposta [SUPOSICAO])"),
    ("xbox", "xbox_lt.png", "gatilho esquerdo (proposta [SUPOSICAO])"),
    ("xbox", "xbox_rt.png", "gatilho direito (proposta [SUPOSICAO])"),
    ("xbox", "xbox_dpad_up.png", "escolher habilidade Q (proposta [SUPOSICAO])"),
    ("xbox", "xbox_dpad_down.png", "escolher habilidade E (proposta [SUPOSICAO])"),
    ("xbox", "xbox_dpad_left.png", "escolher habilidade (proposta [SUPOSICAO])"),
    ("xbox", "xbox_dpad_right.png", "escolher habilidade (proposta [SUPOSICAO])"),
    # PlayStation generico (formas, sem logotipo)
    ("playstation", "playstation_button_cross.png", "sinalizar sincronia (proposta [SUPOSICAO])"),
    ("playstation", "playstation_button_circle.png", "interagir/canalizar (proposta [SUPOSICAO])"),
    ("playstation", "playstation_button_triangle.png", "habilidade (proposta [SUPOSICAO])"),
    ("playstation", "playstation_button_square.png", "habilidade (proposta [SUPOSICAO])"),
    ("playstation", "playstation_trigger_l1.png", "sair da ilha manter 1s (proposta [SUPOSICAO])"),
    ("playstation", "playstation_trigger_r1.png", "confirmar habilidade (proposta [SUPOSICAO])"),
    ("playstation", "playstation_trigger_l2.png", "gatilho L2 (proposta [SUPOSICAO])"),
    ("playstation", "playstation_trigger_r2.png", "gatilho R2 (proposta [SUPOSICAO])"),
    ("playstation", "playstation_dpad_up.png", "escolher habilidade (proposta [SUPOSICAO])"),
    ("playstation", "playstation_dpad_down.png", "escolher habilidade (proposta [SUPOSICAO])"),
    ("playstation", "playstation_dpad_left.png", "escolher habilidade (proposta [SUPOSICAO])"),
    ("playstation", "playstation_dpad_right.png", "escolher habilidade (proposta [SUPOSICAO])"),
    # generico + overlays manter/soltar (016)
    ("generico", "generic_button_trigger_a.png", "acao generica: confirmar"),
    ("generico", "generic_button_trigger_b.png", "acao generica: cancelar"),
    ("generico", "generic_button_finger.png", "interagir [F] generico"),
    ("generico", "generic_button_finger_pressed.png", "canalizar (manter) generico"),
    ("generico", "generic_button_circle_fill.png", "overlay manter-pressionado (016)"),
    ("generico", "generic_button_circle_outline.png", "overlay soltar (016)"),
]
ZIP_PATH = {
    "teclado": "Keyboard & Mouse/Default/",
    "xbox": "Xbox Series/Default/",
    "playstation": "PlayStation Series/Default/",
    "generico": "Generic/Default/",
}


def fetch(url, headers=None, timeout=60):
    h = {"User-Agent": UA, "Referer": PAGE}
    if headers:
        h.update(headers)
    with urllib.request.urlopen(urllib.request.Request(url, headers=h), timeout=timeout) as r:
        return r.read()


def download_zip_bytes():
    html = fetch(PAGE).decode("utf-8", "replace")
    m = re.search(r"data-download-id=['\"]([^'\"]+)['\"]", html)
    if not m:
        raise SystemExit("data-download-id nao encontrado na pagina (520/estrutura mudou?)")
    link = json.loads(fetch(f"https://kenney.nl/download-link/{m.group(1)}",
                            headers={"Accept": "application/json"}))["url"]
    return fetch(link)


def main():
    data = download_zip_bytes()
    z = zipfile.ZipFile(io.BytesIO(data))
    OUT.mkdir(parents=True, exist_ok=True)
    lic = z.read("License.txt")
    (OUT / "LICENSE-kenney-input-prompts.txt").write_bytes(lic)
    rows = []
    from PIL import Image as PILImage
    for fam, nome, funcao in CURADORIA:
        src = ZIP_PATH[fam] + nome
        # normaliza p/ RGBA (pack vem em modo paleta P) sem reescalar: 64x64 nativo
        buf = io.BytesIO()
        PILImage.open(io.BytesIO(z.read(src))).convert("RGBA").save(buf, format="PNG")
        blob = buf.getvalue()
        dest = OUT / fam / f"kenney-{nome}"
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(blob)
        rows.append({
            "arquivo_exportado": str(dest.relative_to(ROOT)),
            "familia": fam,
            "arquivo_fonte_zip": src,
            "funcao": funcao,
            "licenca_spdx": "CC0-1.0",
            "fonte_url": PAGE,
            "sha256": hashlib.sha256(blob).hexdigest(),
            "bytes": len(blob),
        })
    with open(OUT / "inventario.csv", "w", newline="", encoding="utf-8") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        w.writeheader()
        w.writerows(rows)
    print(f"prompts Kenney: {len(rows)} pecas CC0-1.0 -> {OUT}")
    print(f"zip fonte: {len(data)} bytes, {len(z.namelist())} itens no pack (extraidas so as 41 curadas + License.txt)")
    assert len(rows) == 41


if __name__ == "__main__":
    main()
