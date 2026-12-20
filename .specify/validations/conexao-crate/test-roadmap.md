# Test roadmap — conexao-crate (115)

- **Escopo**: mover `rede.rs` para `insurgencia-rede`, reexportar no `servidor` e podar dependências.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` → 51 verdes.
  2. `./verify.sh` → `ALL STAGES OK`.
  3. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/rede`, `crates/servidor/{Cargo.toml,src/lib.rs}`, `Cargo.lock`, artefatos SDD.
- **Automatização**: 100%.
- **Rollback**: reverter os commits do ciclo.
