# Test roadmap — cliente-rede (119)

- **Escopo**: modo conectado do cliente (`--servidor`) lendo o espelho da rede.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; display local para o smoke.
- **Passos**:
  1. `cargo build -p insurgencia-cliente` → OK.
  2. `timeout 6 ./target/debug/insurgencia-cliente --minimizado --servidor 127.0.0.1:1` → sem panic (124 esperado).
  3. `./verify.sh` → `ALL STAGES OK`.
  4. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/cliente/src/main.rs`, `crates/cliente/Cargo.toml`, `Cargo.lock`, artefatos SDD.
- **Automação**: smoke manual com timeout; 100% automatizável no gate.
- **Rollback**: reverter os commits do ciclo.
