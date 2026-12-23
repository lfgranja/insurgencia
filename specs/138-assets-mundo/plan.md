# Plan (138)

**Base**: `origin/dev` `ef4f210` · **Worktree**: `.specify/queue/worktrees/assets-mundo-138`

## Abordagem

1. `crates/cliente/src/lib.rs`: constantes `MODELO_NO`, `MODELO_ALAVANCA`, `MODELO_PONTO` + teste.
2. `crates/cliente/src/main.rs`: `escala_modelo(altura_px, altura_modelo_m)` (generaliza a da 136) e `spawnear_modelo` recebendo a altura do modelo; trocar nó/ponto por `spawnear_modelo` e a alavanca por `WorldAssetRoot` filho.
3. Evidência: teste da lib, captura real `--captura`, `./verify.sh`.

## Arquivos

- `crates/cliente/src/lib.rs` (+~15)
- `crates/cliente/src/main.rs` (+~40/-~30)
- `specs/138-assets-mundo/`, `.specify/assessments/assets-mundo/`, `.specify/{validations,releases}/assets-mundo/`
- `docs/evidencias/ciclo-138-mundo/`, `docs/media/ciclo-138-mundo/`

## Riscos

- Escala dos props: validada pela captura.
- Material padrão do loader: documentado; os props ficam claros.

## Rollback

Reverter o commit; nenhum estado persistido ou contrato muda.
