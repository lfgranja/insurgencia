# Test roadmap — recarga-ponto-rede (110)

- **Escopo**: esgotamento após 3 ciclos, recarga de 20 s e retorno do crédito.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor --test rede` → 20 testes verdes.
  2. `./verify.sh` → `ALL STAGES OK`.
  3. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/servidor/tests/rede.rs` (test-only), artefatos SDD.
- **Automatização**: 100%.
- **Rollback**: reverter os commits do ciclo; sem estado persistido.
