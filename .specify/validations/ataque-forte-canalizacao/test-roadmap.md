# Roteiro de teste — ataque-forte-canalizacao (140)

**Escopo**: `crates/sim` (`atacar_forte` com canalização de 1,2 s e recarga de 6 s) + artefatos SDD.
**Pré-condições**: worktree em `origin/dev` + branch `feature/140-ataque-forte-canalizacao`; toolchain 1.99.1.
**Superfícies**: `insurgencia-sim` (unit/integration), `./verify.sh`, gates Python.

## Passos

1. `cargo test --locked -p insurgencia-sim --test simulacao` — suíte completa do `sim`.
2. `cargo test --locked -p insurgencia-sim --test simulacao ataque_forte_canaliza_recarrega_e_cancela_ao_mover` — foco na nova regra.
3. `cargo test --locked -p insurgencia-servidor --test cli` — CLI e hashes.
4. `./verify.sh` — gate autoritativo (check → clippy → nextest → fmt).
5. Gates Python: `check_sdd_completeness.py`, `check_work_order_dag.py`, `check_task_id_uniqueness.py`, `check_converge_append_only.py`, `hub_docs_gate.py`, `check_asset_manifest.py`.
6. CI do ALVO no head exato do PR (jobs `gates` e `rust`).
7. `git diff --stat` — conferir escopo restrito a `sim`, testes e artefatos.

## Rollback

Reverter o commit da feature (`git revert <sha>`); nenhum dado persistido ou migração.
