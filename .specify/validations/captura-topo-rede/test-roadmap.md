# Test roadmap — captura-topo-rede (107)

- **Escopo**: captura legítima da Ilha Topo pela sequência 1→2→3 sobre a rede.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor --test rede` → 16 testes verdes (inclui `captura_legitima_da_ilha_topo_pela_rede`).
  2. `./verify.sh` → `ALL STAGES OK`.
  3. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/servidor/tests/rede.rs`, artefatos SDD (nenhum código de produção muda).
- **Automatização**: 100%.
- **Rollback**: reverter os commits do ciclo; sem estado persistido.
