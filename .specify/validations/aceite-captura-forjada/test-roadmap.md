# Test roadmap — aceite-captura-forjada (103)

- **Escopo**: critério do §16.4 "cliente modificado pede captura sem pré-condição → recusa; ilha neutra".
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor --test rede` → 12 testes de integração verdes (inclui `captura_forjada_recusada_e_ilha_neutra`).
  2. `./verify.sh` → `ALL STAGES OK`.
  3. 6 gates Python (cobertos pelo CI `gates`).
- **Superfícies**: `crates/servidor/src/rede.rs`, `crates/servidor/tests/rede.rs`, artefatos SDD.
- **Automatização**: 100%.
- **Rollback**: reverter os commits do ciclo; nenhum estado persistido ou migração.
