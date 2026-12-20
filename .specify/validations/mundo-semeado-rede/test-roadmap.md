# Test roadmap — mundo-semeado-rede (104)

- **Escopo**: semeadura opt-in do mundo-semente no servidor e no espelho da fatia de rede.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor --test rede` → 13 testes verdes (inclui `mundo_semeado_captura_forjada_nao_avanca`).
  2. `./verify.sh` → `ALL STAGES OK`.
  3. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/servidor/src/rede.rs`, `crates/servidor/tests/rede.rs`, artefatos SDD.
- **Automatização**: 100%.
- **Rollback**: reverter os commits do ciclo; sem estado persistido.
