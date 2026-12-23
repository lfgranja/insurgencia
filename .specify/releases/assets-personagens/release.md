# Release R7 - assets-personagens

**SemVer:** PATCH (apresentação do cliente e assets; nenhum contrato muda). Pacotes permanecem `0.1.0`.

**Data:** 2026-12-23

## Changelog

- `assets`: 31 GLB regenerados com geometria articulada/chanfrada e PBR (personagens com 7 materiais e 3 animações; props detalhados) e `assets/manifest.json` re-hashado - `check_asset_manifest: PASS (267/0)`.
- `cliente`: o avatar usa o modelo da `Funcao`; PNJ (comum/elite) e Súdito usam os GLB de personagem via `WorldAssetRoot`, com base colorida preservando a semântica visual.

## Rastreabilidade

- FR-136-001..005, T001-T006. R6: não executada (ratificada, não executável sem adaptador).

## Rollback

Reverter o commit; nenhum estado persistido ou migração.

## Comunicação

- Nota no PR do ciclo.
