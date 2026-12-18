#!/usr/bin/env python3
"""Gera tools/originals/manifest-fragments/001-002-008-009.json com sha256/bytes.

Schema por asset: id, caminho, tipo, estado (final|planejado), licenca_spdx,
fonte_url, autor, data_aquisicao, sha256, bytes, restricoes, tecnico, verificacao.
Lockups (e a folha que os contem) = planejado: <text> provisorio [NV ate 011].
Uso: python3 tools/originals/gerar-manifesto-001-002-008-009.py
"""
import hashlib
import json
from pathlib import Path

from PIL import Image

RAIZ = Path(__file__).resolve().parents[2]
SAIDA = RAIZ / "tools/originals/manifest-fragments/001-002-008-009.json"
AUTOR = "projeto Insurgencia"
DATA = "2026-12-12"

# (id, caminho, tipo, estado, restricoes, nota_tecnica, nota_verificacao)
ENTRADAS = [
    ("001", "assets/art-direction-brief.md", "documento", "final", [],
     "Markdown UTF-8; tokens §3 com razoes WCAG do contraste.py", "contraste.py 38 pares 0 falhas"),
    ("001", "tools/originals/arte-001/contraste.py", "script", "final", [],
     "Python stdlib apenas", "executado: pares=38 falhas=0, exit 0"),
    ("001", "tools/originals/arte-001/moodboard-referencias.md", "documento-referencia", "final",
     ["nao distribuir; nenhuma imagem copiada"],
     "so URLs de licenca (CC0 Poly Haven/ambientCG) ou descricao textual",
     "licencas verificadas nas paginas dos detentores em 12/12/2026"),
    ("002", "tools/originals/marca/candidata-a.svg", "svg-candidata", "final", ["nao distribuido"],
     "512x512; 3 ilhas + 3 pontes + losango central", "XML parse OK; teste-16px.png"),
    ("002", "tools/originals/marca/candidata-b.svg", "svg-candidata", "final", ["nao distribuido"],
     "512x512; losango + 3 barras radiais", "XML parse OK; eliminada no teste"),
    ("002", "tools/originals/marca/candidata-c.svg", "svg-candidata", "final", ["nao distribuido"],
     "512x512; tabuleiro + 3 pilares + onda", "XML parse OK; eliminada no teste"),
    ("002", "tools/originals/marca/teste-16px.png", "png-folha-teste", "final", ["nao distribuido"],
     "16/24/32/48 px reais cor+mono; x8 so inspecao", "PIL abre; veredito-002.md"),
    ("002", "tools/originals/marca/veredito-002.md", "documento", "final", [],
     "vencedora A; revisores independentes pendentes [NV]", "inspeção visual única registrada"),
    ("002", "tools/originals/marca/marca-simbolo.svg", "svg-mestre", "final", [],
     "camadas fundo/ilhas-ou-barras/pontes-ou-radiais/centro/variante-16px (oculta)",
     "XML parse OK"),
    ("002", "tools/originals/marca/marca-simbolo-pequeno.svg", "svg-mestre", "final", [],
     "variante pequena: pontes 68/512 (>=1/8 a 16px)", "XML parse OK"),
    ("002", "tools/originals/marca/marca-simbolo-cor-escuro.svg", "svg-mestre", "final", [],
     "reverso p/ fundo grafite (tokens *-reverso do 001)", "XML parse OK"),
    ("002", "tools/originals/marca/marca-simbolo-pequeno-escuro.svg", "svg-mestre", "final", [],
     "variante pequena sobre grafite cheio", "XML parse OK"),
    ("002", "tools/originals/marca/marca-simbolo-cor-escuro.png", "png-derivado", "final", [],
     "2048x2048 via convert do SVG cor-escuro", "PIL abre; dimensoes conferidas"),
    ("002", "tools/originals/marca/marca-simbolo-pequeno.png", "png-derivado", "final", [],
     "512x512 via convert", "PIL abre; dimensoes conferidas"),
    ("002", "tools/originals/marca/marca-simbolo-pequeno-escuro.png", "png-derivado", "final", [],
     "512x512 opaco via convert", "PIL abre; dimensoes conferidas"),
    ("002", "tools/originals/marca/gerar_marcas.py", "script", "final", [],
     "geometria autoral em coordenadas; sem IA; Inkscape ausente", "executado; XML de todos os SVG OK"),
    ("002", "tools/originals/marca/produzir_pngs_marca.py", "script", "final", [],
     "convert + PIL; Noto Sans Bold provisorio nos PNG de lockup", "executado; folha inspecionada"),
    ("002", "assets/core/ui/marca/marca-simbolo-cor.svg", "svg", "final", [],
     "export do mestre vencedor (A)", "XML parse OK"),
    ("002", "assets/core/ui/marca/marca-simbolo-cor.png", "png", "final", [],
     "2048x2048 transparente via convert", "PIL abre; dimensoes conferidas"),
    ("002", "assets/core/ui/marca/marca-simbolo-mono-preto.svg", "svg", "final", [],
     "monocromatico #111111", "XML parse OK"),
    ("002", "assets/core/ui/marca/marca-simbolo-mono-preto.png", "png", "final", [],
     "2048x2048 transparente via convert", "PIL abre; dimensoes conferidas"),
    ("002", "assets/core/ui/marca/marca-simbolo-mono-branco.svg", "svg", "final", [],
     "monocromatico #FFFFFF (reverso)", "XML parse OK"),
    ("002", "assets/core/ui/marca/marca-simbolo-mono-branco.png", "png", "final", [],
     "2048x2048 transparente via convert", "PIL abre; dimensoes conferidas"),
    ("002", "assets/core/ui/marca/lockup-horizontal-cor.svg", "svg-lockup", "planejado",
     ["provisorio: <text> Oswald/Noto fallback, sem contornos [NV ate 011]"],
     "1024x256; simbolo + INSURGÊNCIA em texto vivo", "XML parse OK"),
    ("002", "assets/core/ui/marca/lockup-horizontal-cor.png", "png-lockup", "planejado",
     ["provisorio: fonte do sistema Noto Sans Bold [NV ate 011]"],
     "2048x512 via PIL", "PIL abre; dimensoes conferidas"),
    ("002", "assets/core/ui/marca/lockup-horizontal-mono-preto.svg", "svg-lockup", "planejado",
     ["provisorio [NV ate 011]"], "1024x256", "XML parse OK"),
    ("002", "assets/core/ui/marca/lockup-horizontal-mono-preto.png", "png-lockup", "planejado",
     ["provisorio [NV ate 011]"], "2048x512 via PIL", "PIL abre; dimensoes conferidas"),
    ("002", "assets/core/ui/marca/lockup-horizontal-mono-branco.svg", "svg-lockup", "planejado",
     ["provisorio [NV ate 011]"], "1024x256", "XML parse OK"),
    ("002", "assets/core/ui/marca/lockup-horizontal-mono-branco.png", "png-lockup", "planejado",
     ["provisorio [NV ate 011]"], "2048x512 via PIL", "PIL abre; dimensoes conferidas"),
    ("002", "assets/core/ui/marca/lockup-empilhado-cor.svg", "svg-lockup", "planejado",
     ["provisorio [NV ate 011]"], "1024x1024", "XML parse OK"),
    ("002", "assets/core/ui/marca/lockup-empilhado-cor.png", "png-lockup", "planejado",
     ["provisorio [NV ate 011]"], "2048x2048 via PIL", "PIL abre; dimensoes conferidas"),
    ("002", "assets/core/ui/marca/lockup-empilhado-mono-preto.svg", "svg-lockup", "planejado",
     ["provisorio [NV ate 011]"], "1024x1024", "XML parse OK"),
    ("002", "assets/core/ui/marca/lockup-empilhado-mono-preto.png", "png-lockup", "planejado",
     ["provisorio [NV ate 011]"], "2048x2048 via PIL", "PIL abre; dimensoes conferidas"),
    ("002", "assets/core/ui/marca/lockup-empilhado-mono-branco.svg", "svg-lockup", "planejado",
     ["provisorio [NV ate 011]"], "1024x1024", "XML parse OK"),
    ("002", "assets/core/ui/marca/lockup-empilhado-mono-branco.png", "png-lockup", "planejado",
     ["provisorio [NV ate 011]"], "2048x2048 via PIL", "PIL abre; dimensoes conferidas"),
    ("002", "docs/brand/folha-de-marca.png", "png-folha", "planejado",
     ["contem lockups provisorios [NV ate 011]"],
     "2400x1950; areas/proibicoes/tokens", "PIL abre; inspecion visual"),
    ("002", "docs/brand/folha-de-marca.pdf", "pdf-folha", "planejado",
     ["contem lockups provisorios [NV ate 011]"],
     "mesma pagina em PDF via PIL", "gerado via PIL save PDF"),
    ("008", "assets/core/ui/favicon/favicon.ico", "ico", "final", [],
     "entradas 16/32/48 (variante pequena)", "PIL: entries conferidas"),
    ("008", "assets/core/ui/favicon/favicon-32x32.png", "png", "final", [],
     "32x32 variante pequena opaca", "PIL abre; dimensoes conferidas"),
    ("008", "assets/core/ui/favicon/favicon.svg", "svg", "final", [],
     "variante pequena sobre grafite (sizes=any por ser vetor)", "XML parse OK"),
    ("008", "assets/core/ui/favicon/apple-touch-icon.png", "png", "final", [],
     "180x180 opaco, simbolo reverso centrado", "PIL abre; cantos alpha=255"),
    ("008", "assets/core/ui/favicon/icon-192.png", "png", "final", [],
     "192x192 purpose any", "PIL abre; dimensoes conferidas"),
    ("008", "assets/core/ui/favicon/icon-512.png", "png", "final", [],
     "512x512 purpose any", "PIL abre; dimensoes conferidas"),
    ("008", "assets/core/ui/favicon/icon-maskable-512.png", "png", "final", [],
     "512x512 purpose maskable; arte 64,6%x59,2% (medido, <=80%)", "PIL abre; bbox medido"),
    ("008", "assets/core/ui/favicon/site.webmanifest", "webmanifest", "final", [],
     "icons 192/512/maskable; nome/cores (start_url/display = site 240-254)",
     "JSON valido (json.load)"),
    ("008", "tools/originals/marca/produzir_favicon_app.py", "script", "final", [],
     "produz 008 e 009", "executado"),
    ("009", "assets/core/ui/app/icon-app-512.png", "png", "final", [],
     "512x512 opaco grafite; quadrado sem mascara previa (009 §2)", "PIL abre; cantos alpha=255"),
    ("009", "assets/core/ui/app/icon-app-1024.png", "png", "final", [],
     "1024x1024 opaco grafite", "PIL abre; dimensoes conferidas"),
    ("009", "assets/core/ui/app/icon-app.ico", "ico", "final", [],
     "entradas 16/32/48/64/128/256", "PIL: entries conferidas"),
    ("009", "assets/core/ui/app/icon-app.icns", "icns", "final", [],
     "gerado via PIL (entradas retina reportadas); validade macOS real [NV]",
     "PIL abre formato ICNS"),
    ("001", "tools/originals/gerar-manifesto-001-002-008-009.py", "script", "final", [],
     "gerador deste fragmento (o JSON nao se auto-hasheia)", "executado; JSON valido"),
    ("009", "tools/originals/marca/009-icone-janela-relatorio.md", "documento", "final", [],
     "bevy_window sem campo (EV docs.rs); winit 0.30.13 com API Windows/X11; integracao Bevy [NV]",
     "fontes primarias citadas com URL"),
]


def tecnico_de(caminho: Path, nota: str) -> dict:
    tec = {"nota": nota}
    if caminho.suffix == ".png":
        with Image.open(caminho) as img:
            tec.update({"largura": img.width, "altura": img.height, "modo": img.mode})
    elif caminho.suffix == ".ico":
        with Image.open(caminho) as img:
            tec.update({"entradas": [list(s) for s in sorted(img.ico.sizes())]})
    elif caminho.suffix == ".icns":
        with Image.open(caminho) as img:
            tec.update({"formato_leitura_pil": img.format, "entradas_pil": str(img.info.get("sizes"))})
    elif caminho.suffix == ".webmanifest":
        json.loads(caminho.read_text(encoding="utf-8"))
        tec.update({"json_valido": True})
    return tec


def main() -> None:
    assets = []
    for id_, rel, tipo, estado, restricoes, nota, verificacao in ENTRADAS:
        caminho = RAIZ / rel
        if not caminho.exists():
            raise SystemExit(f"ausente: {rel}")
        dados = caminho.read_bytes()
        assets.append({
            "id": id_,
            "caminho": rel,
            "tipo": tipo,
            "estado": estado,
            "licenca_spdx": "MIT",
            "fonte_url": "original (SVG autoral)",
            "autor": AUTOR,
            "data_aquisicao": DATA,
            "sha256": hashlib.sha256(dados).hexdigest(),
            "bytes": len(dados),
            "restricoes": restricoes,
            "tecnico": tecnico_de(caminho, nota),
            "verificacao": {"metodo": verificacao},
        })
        print(f"{rel} sha256={assets[-1]['sha256'][:12]}... bytes={len(dados)}")
    SAIDA.parent.mkdir(parents=True, exist_ok=True)
    SAIDA.write_text(json.dumps({"assets": assets}, ensure_ascii=False, indent=2) + "\n",
                     encoding="utf-8")
    print(f"OK {SAIDA.relative_to(RAIZ)} assets={len(assets)}")


if __name__ == "__main__":
    main()
