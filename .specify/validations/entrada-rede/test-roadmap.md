# Test roadmap — entrada-rede (121)

- **Escopo**: movimento do jogador na rede via fila.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; display local para o smoke.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor -p insurgencia-rede -E 'test(espectador_compartilhado_com_fila)'` → PASS.
  2. `timeout 6 ./target/debug/insurgencia-cliente --minimizado --servidor=127.0.0.1:1` → 124 esperado, sem panic.
  3. `./verify.sh` → `ALL STAGES OK`.
  4. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/rede/src/espectador.rs`, `crates/cliente/src/main.rs`, `crates/servidor/tests/rede.rs`, artefatos SDD.
- **Automatização**: 100% no gate; smoke manual.
- **Rollback**: reverter os commits do ciclo.
