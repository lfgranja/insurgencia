# Test roadmap — boicote-geral (101)

- **Escopo**: implementação do Boicote Geral no crate `sim`, mais regressão do workspace.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo test -p insurgencia-sim --test simulacao boicote` → 9 testes novos verdes.
  2. `cargo nextest run --workspace` → suíte completa verde (inclui os tripwires de contagem 33/26).
  3. `./verify.sh` → `ALL STAGES OK`.
  4. 6 gates Python.
- **Superfícies**: `crates/sim/src/lib.rs`, `crates/sim/tests/simulacao.rs`, `crates/servidor/tests/cli.rs`.
- **Automatização**: 100% (sem captura visual; sem superfície de usuário).
- **Rollback**: reverter o commit/PR; nenhum estado persistido ou migração.
