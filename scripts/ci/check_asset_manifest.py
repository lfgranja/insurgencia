#!/usr/bin/env python3
"""Gate determinístico: manifesto de pacote de assets (fail-closed, stdlib).

Valida assets/manifest.json (schema_version 1) contra os arquivos embarcados:
(a) cada entrada existe, sha256/bytes conferem, licenca_spdx tem texto integral
    em assets/LICENSES/<ID>.txt (OFL exige ainda OFL.txt companheiro ao lado do
    binário) e, com --release, estado != "planejado"; arquivo binário embarcado
    em assets/ sem entrada (órfão) também reprova;
(b) sha256_conteudo recalculado bate — linhas ordenadas "caminho\\0sha256hex\\n"
    de todas as entradas + arquivos auxiliares (LICENSES/, REUSE.toml e
    README.md sob assets/), excluindo manifest.json e modulo.yaml;
(c) allowlist glTF: entrada .glb/.gltf com extensão proibida em
    extensionsUsed/extensionsRequired reprova (Draco/meshopt/quantização/
    BasisU/WebP/GPU-instancing);
(d) tetos: textura declarada ≤2048², triângulos declarados ≤10000 e soma dos
    bytes embarcados ≤25 MB (25 MiB = 26214400 bytes).

Exit 0 = PASS, 1 = FAIL. Mensagens em pt-BR. Ver docs/governance/asset-pipeline.md.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PACOTE_MAX_BYTES = 25 * 1024 * 1024
TEXTURA_MAX = 2048
TRIS_MAX = 10000
EXTENSOES_PROIBIDAS_GLTF = {
    "KHR_draco_mesh_compression",
    "EXT_meshopt_compression",
    "KHR_meshopt_compression",
    "KHR_texture_basisu",
    "EXT_texture_webp",
    "KHR_mesh_quantization",
    "EXT_mesh_gpu_instancing",
}
EXTENSOES_EMBARCAVEIS = {
    ".glb", ".gltf", ".png", ".jpg", ".jpeg", ".ttf", ".otf", ".woff", ".woff2",
    ".ogg", ".wav", ".mp3", ".flac", ".ktx2", ".webp",
}
CAMPOS_OBRIGATORIOS = (
    "id", "caminho", "tipo", "estado", "licenca_spdx", "fonte_url", "autor",
    "data_aquisicao", "sha256", "bytes", "restricoes",
)
ESTADOS = {"greybox", "final", "planejado"}


def sha256_do_arquivo(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for bloco in iter(lambda: f.read(65536), b""):
            h.update(bloco)
    return h.hexdigest()


def arquivos_auxiliares(root: Path) -> dict[str, str]:
    """README.md, REUSE.toml e textos em LICENSES/ sob assets/ (caminho -> sha256)."""
    base = root / "assets"
    encontrados: dict[str, Path] = {}
    licenses = base / "LICENSES"
    if licenses.is_dir():
        for p in sorted(licenses.rglob("*")):
            if p.is_file():
                encontrados[p.relative_to(root).as_posix()] = p
    reuse = base / "REUSE.toml"
    if reuse.is_file():
        encontrados[reuse.relative_to(root).as_posix()] = reuse
    if base.is_dir():
        for p in sorted(base.rglob("README.md")):
            if p.is_file():
                encontrados[p.relative_to(root).as_posix()] = p
    return {rel: sha256_do_arquivo(p) for rel, p in encontrados.items()}


def linhas_do_conteudo(root: Path, entradas: list[dict]) -> list[str]:
    """Linhas ordenadas caminho\\0sha256hex do sha256_conteudo (regra travada)."""
    linhas: dict[str, str] = {}
    for e in entradas:
        caminho = str(e.get("caminho", ""))
        sha = str(e.get("sha256", ""))
        if caminho:
            linhas[caminho] = sha
    for rel, sha in arquivos_auxiliares(root).items():
        linhas.setdefault(rel, sha)
    return [f"{c}\0{linhas[c]}" for c in sorted(linhas)]


def calcular_sha256_conteudo(root: Path, entradas: list[dict]) -> str:
    blob = "".join(linha + "\n" for linha in linhas_do_conteudo(root, entradas))
    return hashlib.sha256(blob.encode("utf-8")).hexdigest()


def dimensoes_textura(valor: object) -> tuple[int, int] | None:
    """Normaliza textura_max declarado p/ (largura, altura); None se inválido/ausente."""
    if valor is None:
        return None
    if isinstance(valor, bool):
        return None
    if isinstance(valor, int):
        return (valor, valor)
    if isinstance(valor, (list, tuple)) and len(valor) == 2:
        a, b = valor
        if isinstance(a, int) and isinstance(b, int) and not isinstance(a, bool) and not isinstance(b, bool):
            return (a, b)
        return None
    if isinstance(valor, dict):
        larg = valor.get("largura")
        alt = valor.get("altura")
        if isinstance(larg, int) and isinstance(alt, int):
            return (larg, alt)
        return None
    if isinstance(valor, str):
        s = valor.strip().lower().replace("²", "").replace(" ", "")
        if s.isdigit():
            n = int(s)
            return (n, n)
        for sep in ("x", "×"):
            if sep in s:
                partes = s.split(sep)
                if len(partes) == 2 and partes[0].isdigit() and partes[1].isdigit():
                    return (int(partes[0]), int(partes[1]))
        return None
    return None


def extensoes_gltf_de_glb(path: Path) -> set[str]:
    with path.open("rb") as f:
        cab = f.read(12)
        if len(cab) < 12 or cab[:4] != b"glTF":
            raise ValueError("cabeçalho GLB inválido (magic != 'glTF')")
        _versao, _total = struct.unpack("<II", cab[4:12])
        chunk = f.read(8)
        if len(chunk) < 8:
            raise ValueError("chunk JSON ausente no GLB")
        tam, tipo = struct.unpack("<I4s", chunk)
        if tipo != b"JSON":
            raise ValueError("primeiro chunk do GLB não é JSON")
        bruto = f.read(tam)
    dados = json.loads(bruto.decode("utf-8"))
    return _extensoes_do_json(dados)


def _extensoes_do_json(dados: object) -> set[str]:
    if not isinstance(dados, dict):
        raise ValueError("JSON glTF não é um objeto")
    exts: set[str] = set()
    for chave in ("extensionsUsed", "extensionsRequired"):
        valor = dados.get(chave, [])
        if isinstance(valor, list):
            exts.update(str(x) for x in valor)
    return exts


def extensoes_gltf(path: Path) -> set[str]:
    if path.suffix.lower() == ".glb":
        return extensoes_gltf_de_glb(path)
    dados = json.loads(path.read_text(encoding="utf-8"))
    return _extensoes_do_json(dados)


def validar(root: Path, manifesto: dict, release: bool) -> list[str]:
    erros: list[str] = []
    if manifesto.get("schema_version") != 1:
        erros.append(f"manifesto: schema_version deve ser 1 (veio {manifesto.get('schema_version')!r})")
    entradas = manifesto.get("assets")
    if not isinstance(entradas, list):
        erros.append("manifesto: campo 'assets' ausente ou não é lista")
        return erros

    vistos_caminho: set[str] = set()
    vistos_id: set[str] = set()
    total_bytes = 0
    for i, e in enumerate(entradas):
        if not isinstance(e, dict):
            erros.append(f"assets[{i}]: entrada não é objeto")
            continue
        rotulo = str(e.get("caminho") or e.get("id") or f"assets[{i}]")
        for campo in CAMPOS_OBRIGATORIOS:
            if campo not in e:
                erros.append(f"{rotulo}: campo obrigatório ausente: {campo}")
        caminho_bruto = e.get("caminho")
        if not isinstance(caminho_bruto, str) or not caminho_bruto:
            continue
        caminho = Path(caminho_bruto)
        if caminho.is_absolute() or ".." in caminho.parts:
            erros.append(f"{rotulo}: caminho deve ser relativo e sem '..': {caminho_bruto}")
            continue
        if caminho_bruto in vistos_caminho:
            erros.append(f"{rotulo}: caminho duplicado no manifesto")
        vistos_caminho.add(caminho_bruto)
        id_bruto = e.get("id")
        if isinstance(id_bruto, str) and id_bruto:
            if id_bruto in vistos_id:
                erros.append(f"{rotulo}: id duplicado no manifesto: {id_bruto}")
            vistos_id.add(id_bruto)
        estado = e.get("estado")
        if estado not in ESTADOS:
            erros.append(f"{rotulo}: estado inválido {estado!r} (use greybox/final/planejado)")
        elif release and estado == "planejado":
            erros.append(f"{rotulo}: estado 'planejado' não entra em build de release (--release)")

        arquivo = root / caminho
        existe = arquivo.is_file()
        if not existe:
            erros.append(f"{rotulo}: arquivo embarcado não existe: {caminho_bruto}")
        else:
            total_bytes += arquivo.stat().st_size
            sha_real = sha256_do_arquivo(arquivo)
            if str(e.get("sha256", "")).lower() != sha_real:
                erros.append(f"{rotulo}: sha256 não confere (manifesto={e.get('sha256')!r} arquivo={sha_real})")
            if e.get("bytes") != arquivo.stat().st_size:
                erros.append(f"{rotulo}: bytes não confere (manifesto={e.get('bytes')!r} arquivo={arquivo.stat().st_size})")

        licenca = e.get("licenca_spdx")
        if isinstance(licenca, str) and licenca:
            texto = root / "assets" / "LICENSES" / f"{licenca}.txt"
            if not texto.is_file():
                erros.append(f"{rotulo}: texto integral da licença ausente: assets/LICENSES/{licenca}.txt")
            elif licenca.startswith("OFL"):
                companheiro = arquivo.parent / "OFL.txt" if existe else root / caminho.parent / "OFL.txt"
                if not companheiro.is_file():
                    erros.append(f"{rotulo}: licença OFL exige OFL.txt companheiro junto ao binário ({companheiro.relative_to(root).as_posix() if companheiro.is_relative_to(root) else companheiro})")

        tecnico = e.get("tecnico") if isinstance(e.get("tecnico"), dict) else {}
        if "textura_max" in tecnico and tecnico.get("textura_max") is not None:
            dims = dimensoes_textura(tecnico.get("textura_max"))
            if dims is None:
                erros.append(f"{rotulo}: tecnico.textura_max declarado em formato inválido: {tecnico.get('textura_max')!r}")
            elif dims[0] > TEXTURA_MAX or dims[1] > TEXTURA_MAX:
                erros.append(f"{rotulo}: textura declarada {dims[0]}x{dims[1]} acima do teto {TEXTURA_MAX}x{TEXTURA_MAX}")
        tris = tecnico.get("triangulos")
        if tris is not None:
            if not isinstance(tris, int) or isinstance(tris, bool) or tris < 0:
                erros.append(f"{rotulo}: tecnico.triangulos declarado inválido: {tris!r}")
            elif tris > TRIS_MAX:
                erros.append(f"{rotulo}: triângulos declarados {tris} acima do teto {TRIS_MAX}")

        if existe and caminho.suffix.lower() in (".glb", ".gltf"):
            try:
                exts = extensoes_gltf(arquivo)
            except Exception as exc:  # noqa: BLE001 - gate deve reportar, não estourar
                erros.append(f"{rotulo}: glTF ilegível: {exc}")
            else:
                proibidas = sorted(exts & EXTENSOES_PROIBIDAS_GLTF)
                if proibidas:
                    erros.append(f"{rotulo}: extensão(ões) glTF proibida(s): {', '.join(proibidas)}")

    if total_bytes > PACOTE_MAX_BYTES:
        erros.append(f"pacote: soma dos bytes embarcados {total_bytes} acima do teto {PACOTE_MAX_BYTES} (25 MB)")

    base = root / "assets"
    if base.is_dir():
        for p in sorted(base.rglob("*")):
            if p.is_file() and p.suffix.lower() in EXTENSOES_EMBARCAVEIS:
                rel = p.relative_to(root).as_posix()
                if rel not in vistos_caminho:
                    erros.append(f"{rel}: arquivo embarcado órfão (sem linha no manifesto)")

    esperado = calcular_sha256_conteudo(root, [e for e in entradas if isinstance(e, dict)])
    if str(manifesto.get("sha256_conteudo", "")).lower() != esperado:
        erros.append(f"manifesto: sha256_conteudo não confere (manifesto={manifesto.get('sha256_conteudo')!r} recalculado={esperado})")
    return erros


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Gate do manifesto de assets (determinístico, fail-closed)")
    ap.add_argument("--manifest", default=None, help="caminho do manifesto (default: <root>/assets/manifest.json)")
    ap.add_argument("--root", default=str(ROOT), help="raiz do repositório")
    ap.add_argument("--release", action="store_true", help="exige estado != planejado em todas as entradas")
    ap.add_argument("--json", action="store_true", help="emitir resumo legível por máquina")
    args = ap.parse_args(argv)
    root = Path(args.root)
    manifest_path = Path(args.manifest) if args.manifest else root / "assets" / "manifest.json"
    try:
        manifesto = json.loads(manifest_path.read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001
        print(f"check_asset_manifest: REPROVADO (não foi possível ler o manifesto {manifest_path}: {exc})", file=sys.stderr)
        return 1
    if not isinstance(manifesto, dict):
        print("check_asset_manifest: REPROVADO (manifesto não é um objeto JSON)", file=sys.stderr)
        return 1
    erros = validar(root, manifesto, args.release)
    ok = not erros
    entradas = manifesto.get("assets") if isinstance(manifesto.get("assets"), list) else []
    resumo = {
        "schema": "asset-manifest.1.0",
        "ok": ok,
        "entradas": len(entradas),
        "release": bool(args.release),
        "erros": erros,
    }
    if args.json:
        print(json.dumps(resumo, ensure_ascii=False, indent=2, sort_keys=True))
    else:
        print(f"check_asset_manifest: {'PASS' if ok else 'REPROVADO'} (entradas={len(entradas)} erros={len(erros)})")
        for erro in erros:
            print(f"  - {erro}")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
