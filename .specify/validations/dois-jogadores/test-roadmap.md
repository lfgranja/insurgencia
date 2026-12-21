# Test roadmap — dois-jogadores (123)

- **Escopo**: dois clientes ativos no mesmo mundo autoritativo, sem interferência.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` → todos verdes.
  2. `./verify.sh` → `ALL STAGES OK`.
  3. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/servidor/tests/rede.rs`, artefatos SDD.
- **Automatização**: 100%.
- **Rollback**: reverter os commits do ciclo.
