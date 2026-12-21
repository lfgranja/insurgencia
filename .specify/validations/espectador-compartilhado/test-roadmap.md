# Test roadmap — espectador-compartilhado (118)

- **Escopo**: espelho da rede publicado por thread com leitura externa.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` → 54 verdes.
  2. `./verify.sh` → `ALL STAGES OK`.
  3. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/sim/src/lib.rs` (derive), `crates/rede/src/{lib,espectador}.rs`, `crates/servidor/tests/rede.rs`, artefatos SDD.
- **Automatização**: 100%.
- **Rollback**: reverter os commits do ciclo.
