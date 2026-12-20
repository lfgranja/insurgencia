# Test roadmap — limite-passos-espelho (112)

- **Escopo**: limite de updates derivado do alvo e partida longa completa com 4º ciclo.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor --test rede` → 21 testes verdes.
  2. `./verify.sh` → `ALL STAGES OK`.
  3. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/servidor/src/rede.rs`, `crates/servidor/tests/rede.rs`, artefatos SDD.
- **Automatização**: 100%.
- **Rollback**: reverter os commits do ciclo.
