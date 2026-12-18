#!/usr/bin/env python3
"""Classifica arquivos do CI em domínios (stdin: um caminho por linha).

Imprime `true` quando o gate Rust completo é necessário e `false` quando o
evento pode pular o job pesado. O conjunto *shared* e qualquer caminho sem
classificação forçam o run completo (default seguro). A lista é versionada
aqui: mudou um domínio, muda este arquivo no mesmo PR.
"""
from __future__ import annotations

import sys

# Domínios que NÃO afetam o build Rust (podem pular o gate pesado).
NAO_RUST = (
    "docs/",
    "specs/",
    ".specify/",
    "assets/",
    "tools/",
    "modulos/",
    "nucleo/",
    "ferramentas/",
    "tests/",
    "logs/",
)
# Sufixos/arquivos soltos que também são não-Rust.
NAO_RUST_SUFIXOS = (".md",)
NAO_RUST_ARQUIVOS = {
    "LICENSE",
    "COPYRIGHT.txt",
    "icon.svg",
    "icon.svg.import",
    "project.godot",
    "Makefile",
    "manifesto.json",
    ".editorconfig",
    ".gitattributes",
    ".gitignore",
}


def exige_rust(caminho: str) -> bool:
    """Indica se `caminho` pertence a domínio Rust/shared ou é desconhecido."""
    if caminho in NAO_RUST_ARQUIVOS or caminho.endswith(NAO_RUST_SUFIXOS):
        return False
    return not caminho.startswith(NAO_RUST)


def principal() -> int:
    if sys.argv[1:] == ["--self-test"]:
        casos = {
            "docs/nota.md": False,
            "specs/098-ci/spec.md": False,
            ".specify/feature.json": False,
            "assets/fonts/x.ttf": False,
            "tools/spike/a.py": False,
            "modulos/exemplo/module.json": False,
            "nucleo/mundo.gd": False,
            "Makefile": False,
            "README.md": False,
            "crates/sim/src/lib.rs": True,
            "Cargo.toml": True,
            "Cargo.lock": True,
            "rust-toolchain.toml": True,
            "clippy.toml": True,
            "verify.sh": True,
            ".github/workflows/ci-gates.yml": True,
            "scripts/ci/hub_docs_gate.py": True,
            "arquivo-desconhecido.xyz": True,
        }
        falhas = [c for c, esperado in casos.items() if exige_rust(c) != esperado]
        if falhas:
            print(f"self-test FAIL: {falhas}", file=sys.stderr)
            return 1
        print(f"self-test PASS ({len(casos)} casos)")
        return 0
    caminhos = [linha.strip() for linha in sys.stdin if linha.strip()]
    print("true" if any(exige_rust(c) for c in caminhos) else "false")
    return 0


if __name__ == "__main__":
    raise SystemExit(principal())
