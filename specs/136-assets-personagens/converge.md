# Converge (136) - append-only

- FR-136-001 → `crates/cliente/src/lib.rs`: `caminho_personagem`, `MODELO_PNJ`, `MODELO_SUDITO` + teste `caminho_personagem_cobre_as_cinco_funcoes`.
- FR-136-002 → `crates/cliente/src/main.rs`: `spawnear_modelo`/`WorldAssetRoot` no avatar (`criar_avatar`), PNJ estático e dinâmico, súdito.
- FR-136-003 → `escala_modelo(altura_px)` com `ALTURA_MODELO_M = 1,85` e `PIXELS_POR_METRO`; constantes de altura por marcador.
- FR-136-004 → diff sem `crates/sim` ou `crates/rede`; hash/serialização intocados.
- FR-136-005 → `docs/evidencias/ciclo-136-assets/{antes,depois}.png` + `evidence.md`.
- Assets regenerados (31 GLB + manifesto) versionados junto; `check_asset_manifest` PASS.
- T001–T006 cobertas; nada removido.
