# Test roadmap — oficina-de-campo (102)

- **Escopo**: implementação da Oficina de Campo e dos três itens tier 1 no crate `sim`.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**: `cargo test -p insurgencia-sim --test simulacao oficina` → `cargo nextest run --workspace` → `./verify.sh` → 6 gates Python.
- **Superfícies**: `crates/sim/src/lib.rs`, `crates/sim/tests/simulacao.rs`, `crates/servidor/tests/cli.rs`.
- **Automatização**: 100%.
- **Rollback**: reverter o commit/PR; sem estado persistido.
