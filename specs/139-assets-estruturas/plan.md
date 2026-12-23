# Plan (139)

**Base**: `origin/dev` `60c7002` · **Worktree**: `.specify/queue/worktrees/estruturas-139`

## Abordagem

1. `crates/cliente/src/lib.rs`: `modelo_barreira(pv)` e `modelo_ponte(pv)` puros, com limiares em fração do PV máximo (`PV_BARREIRA`/`PV_PONTE` do `sim`) documentados como `[HIPÓTESE]` visual, + testes de fronteira.
2. `crates/cliente/src/main.rs`: `EstadoModelo(&'static str)` na raiz; em `sincronizar_marcadores_dinamicos`, quando o modelo muda, despawna a raiz (recriada no caminho vacante); spawn via `spawnear_modelo` com as alturas dos GLB de `mapas/`.
3. Evidência: testes da lib, captura real, `./verify.sh`.

## Arquivos

- `crates/cliente/src/lib.rs`, `crates/cliente/src/main.rs`
- `specs/139-assets-estruturas/`, `.specify/assessments/assets-estruturas/`, `.specify/{validations,releases}/assets-estruturas/`
- `docs/evidencias/ciclo-139-estruturas/`, `docs/media/ciclo-139-estruturas/`

## Riscos

- Respawn a cada mudança de estado: custo desprezível, mas dois frames de transição.
- Limiares de PV são visuais, não cânone.

## Rollback

Reverter o commit; sem estado persistido.
