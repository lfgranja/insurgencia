# Converge (138) - append-only

- FR-138-001 → `crates/cliente/src/lib.rs`: `MODELO_NO`/`MODELO_ALAVANCA`/`MODELO_PONTO` + teste `modelo_mundo_aponta_para_os_props`; `escala_modelo(altura_px, altura_modelo_m)` em `main.rs`.
- FR-138-002 → `main.rs` `criar_marcadores_estaticos`: nó e ponto via `spawnear_modelo`; alavanca com `WorldAssetRoot` filho.
- FR-138-003 → raízes mantêm `Marcador*`/`Transform`/`Visibility`; nó mantém rotação e cor; `Hash`/`sim` intocados.
- FR-138-004 → diff sem `crates/sim` ou `crates/rede`.
- FR-138-005 → `docs/evidencias/ciclo-138-mundo/{antes,depois}.png`.
- T001–T006 cobertas; nada removido.
