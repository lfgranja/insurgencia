# Test roadmap — no-central-rede (113)

- **Escopo**: conversão do Nó 1 por Propaganda canalizada após nível 3, na rede.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor --test rede` → todos verdes.
  2. `./verify.sh` → `ALL STAGES OK`.
  3. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/servidor/src/rede.rs` (accessores), `crates/servidor/tests/rede.rs` (1 teste), artefatos SDD.
- **Automatização**: 100%.
- **Rollback**: reverter os commits do ciclo.
