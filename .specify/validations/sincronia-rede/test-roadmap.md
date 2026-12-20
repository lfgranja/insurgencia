# Test roadmap — sincronia-rede (108)

- **Escopo**: sincronia da Ilha Meio exige peers distintos; um peer repetindo não inicia.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor --test rede` → 18 testes verdes.
  2. `./verify.sh` → `ALL STAGES OK`.
  3. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/servidor/src/rede.rs` (accessor), `crates/servidor/tests/rede.rs` (2 testes), artefatos SDD.
- **Automatização**: 100%.
- **Rollback**: reverter os commits do ciclo; sem estado persistido.
