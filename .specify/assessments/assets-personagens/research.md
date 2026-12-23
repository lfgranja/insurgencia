# Research - assets de personagem

## Fontes (locais, primárias no próprio repo)

- `assets/modulos/insurgencia-vanilla/personagens/*.glb` - 7 arquivos regenerados (2026-12-23) com geometria articulada/chanfrada e PBR: rig humanoide `RI-HUM-01` (16 juntas), 3 animações (`idle_teste`, `walk_teste`, `hit_teste`), 7 materiais nomeados, ~3,9-4,3 mil vértices, altura ~1,87-2,07 m; cena única `Scene0`. Manifesto: `check_asset_manifest: PASS (entradas=267 erros=0)`.
- `assets/manifest.json` - 267 entradas com hash de conteúdo; gate `scripts/ci/check_asset_manifest.py`.
- `crates/cliente/src/main.rs` - primitivas atuais do avatar (cone + esfera) e dos marcadores (cone/esfera).
- `crates/sim/src/lib.rs` - `Funcao` (5 papéis) e `Jogador.funcao`; o GDD trata funções como papéis materiais, sem classes mágicas.
- `docs/governance/asset-pipeline.md` - a fonte da HUD em `assets/fonts/` não deve ser movida sem mudar o carregamento.

## Evidência lida

- Os GLB compartilham o mesmo rig e bbox humanoide; o material é ausente, então o loader da Bevy aplica o material padrão.
- O cliente já tem `AssetServer` no sistema de startup (`fontes: Res<AssetServer>`) e um `caminho_assets()` para resolvar a raiz.
- Bevy 0.20 com `bevy_gltf`, `bevy_scene` e `bevy_audio` já compilados (nada de dependência nova).

## O que muda

- Reaproveitar GLB versionados via `WorldAssetRoot`; escala derivada de 1,85 m de altura e 100 px/m.

## O que não muda

- Regras do `sim`, hash, protocolo, rede, HUD e o manifesto de assets.
