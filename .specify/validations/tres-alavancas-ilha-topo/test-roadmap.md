# Roteiro de testes — 063-tres-alavancas-ilha-topo

**Data**: 2026-12-07 · **Âncora**: `origin/dev = ca06491` · **Branch**: `feature/063-tres-alavancas-ilha-topo`.
**Escopo**: FR-001..FR-008 · SC-001..SC-005 · T001..T010.
**Superfície**: CLI/Cargo e inspeção de código (sem UI de produto observável nesta sessão — o cliente
greybox Bevy exige display; ver justificativa no `evidence.md`).

## Pré-condições

- Worktree limpa em `.specify/queue/worktrees/cycle-063` a partir de `origin/dev = ca06491`.
- Toolchain fixada em `rust-toolchain.toml` (1.99.1).
- Nenhuma credencial necessária; nenhuma chamada de rede nos passos.

## Passos

| # | Ação | Resultado esperado | Automatizável? |
|---:|---|---|---|
| 1 | `cargo test --locked -p insurgencia-sim --test simulacao` | 127 testes, 0 falhas | sim |
| 2 | `cargo test --locked -p insurgencia-servidor` | 18 testes (12 CLI + 6 unit), 0 falhas | sim |
| 3 | `cargo test --locked -p insurgencia-cliente --lib` | 10 testes, 0 falhas | sim |
| 4 | `cargo clippy --locked -p insurgencia-sim -p insurgencia-cliente --all-targets -- -D warnings` | sem warnings | sim |
| 5 | `cargo fmt --all -- --check` | sem diferenças | sim |
| 6 | `cargo check --locked -p insurgencia-cliente --all-targets` | `Finished` | sim |
| 7 | `python3 scripts/ci/check_sdd_completeness.py` | PASS | sim |
| 8 | `python3 scripts/ci/check_work_order_dag.py` | PASS, 0 ciclos | sim |
| 9 | `python3 scripts/ci/check_task_id_uniqueness.py` | PASS, 0 duplicatas | sim |
| 10 | `python3 scripts/ci/check_converge_append_only.py` | PASS | sim |
| 11 | `python3 scripts/ci/hub_docs_gate.py` | PASS | sim |
| 12 | Inspeção de `crates/sim/src/lib.rs` e `crates/cliente/src/main.rs` | ação, recusa, hash, tecla `L` e HUD presentes | manual |
| 13 | `git grep -c '#\[test\]' -- '*.rs'` | total 183 | sim |

## Rollback

`git revert <commit da feature>` na branch; nenhum baseline é reescrito (converge é append-only).
