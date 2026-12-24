# Roteiro de teste — modulo-handshake (142)

**Escopo**: handshake `Ola`/`Recusa` com hash de Módulo em `crates/rede`.
**Pré-condições**: worktree em `origin/dev` + branch `feature/142-modulo-handshake`; toolchain 1.99.1.
**Superfícies**: `insurgencia-rede`, `insurgencia-servidor` (rede UDP loopback), `./verify.sh`, gates Python.

## Passos

1. `cargo test --locked -p insurgencia-servidor --test rede` — suíte de rede (inclui 2 testes novos).
2. `cargo test --locked -p insurgencia-rede --lib` — protocolo/testes unitários.
3. `./verify.sh` — check → clippy → nextest → fmt.
4. Gates Python: SDD completeness, work-order DAG, task-id uniqueness, converge append-only, hub-docs, asset manifest.
5. CI do ALVO no head exato do PR (jobs `gates` e `rust`).

## Rollback

Reverter o commit da feature; nenhum estado persistido.
