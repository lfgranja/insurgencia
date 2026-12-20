# Test roadmap — gas-escalonado-rede (109)

- **Escopo**: entrada fora da janela não captura; sinalização na memória escalonada aplica gás.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor --test rede` → 19 testes verdes.
  2. `./verify.sh` → `ALL STAGES OK`.
  3. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/servidor/src/rede.rs` (accessor), `crates/servidor/tests/rede.rs` (1 teste), artefatos SDD.
- **Automatização**: 100%.
- **Rollback**: reverter os commits do ciclo; sem estado persistido.
