# Roteiro de teste — peer-id-dinamico (141)

**Escopo**: identidade do link no cliente conectado (`rede` + `cliente`).
**Pré-condições**: worktree em `origin/dev` + branch `feature/141-peer-id-dinamico`; toolchain 1.99.1.
**Superfícies**: `insurgencia-rede`, `insurgencia-cliente`, `./verify.sh`, gates Python.

## Passos

1. `cargo check --locked -p insurgencia-cliente --all-targets` — compila cliente + rede.
2. `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`.
3. `cargo nextest run --locked --workspace` — suíte completa (inclui rede UDP loopback).
4. `cargo test --locked -p insurgencia-servidor --test rede espectador_compartilhado_espelha_em_thread`.
5. `./verify.sh` — gate autoritativo.
6. Gates Python: SDD completeness, work-order DAG, task-id uniqueness, converge append-only, hub-docs, asset manifest.
7. CI do ALVO no head exato do PR (jobs `gates` e `rust`).

## Rollback

Reverter o commit da feature; nenhum estado persistido.
