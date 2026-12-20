# Test roadmap — roteiro-cliente-rede (106)

- **Escopo**: roteiro determinístico no cliente de teste e coleta legítima creditada na rede.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor --test rede` → 15 testes verdes (inclui `coleta_legitima_por_roteiro_credita_materiais`).
  2. `./verify.sh` → `ALL STAGES OK`.
  3. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/servidor/src/rede.rs`, `crates/servidor/tests/rede.rs`, artefatos SDD.
- **Automatização**: 100%.
- **Rollback**: reverter os commits do ciclo; sem estado persistido.
