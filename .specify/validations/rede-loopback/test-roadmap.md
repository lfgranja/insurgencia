# Test roadmap — rede-loopback (100)

- **Escopo**: implementação da fatia mínima de rede autoritativa em loopback.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo test -p insurgencia-servidor --test rede` → 4 testes de integração verdes.
  2. `cargo test -p insurgencia-servidor --lib` → 3 testes do protocolo verdes.
  3. `./verify.sh` → `ALL STAGES OK`.
  4. 6 gates Python: SDD, DAG, IDs, converge, hub-docs, assets.
- **Superfícies**: `crates/servidor/` (lib `protocolo`/`rede`, `Cargo.toml`), `Cargo.lock`, artefatos SDD.
- **Automatização**: 100%.
- **Rollback**: reverter os commits do ciclo; nenhum estado persistido ou migração.
