# Roteiro de teste — hash-modulo-cliente (143)

**Escopo**: flag `--hash-modulo` no cliente Bevy e repasse no `EspectadorCompartilhado`.
**Pré-condições**: worktree em `origin/dev` + branch `feature/143-hash-modulo-cliente`; toolchain 1.99.1.
**Superfícies**: `insurgencia-cliente` (bin), `insurgencia-rede`/`servidor` (UDP loopback), `./verify.sh`, gates Python.

## Passos

1. `cargo test --locked -p insurgencia-cliente --bin insurgencia-cliente` — parse das flags.
2. `cargo test --locked -p insurgencia-servidor --test rede` — handshake com hash e espectador.
3. `./verify.sh` — check → clippy → nextest → fmt.
4. Gates Python (SDD/DAG/task-id/converge/hub-docs/assets) — 6/6 PASS.
5. CI do ALVO no head exato do PR.

## Rollback

Reverter o commit da feature; sem estado persistido.
