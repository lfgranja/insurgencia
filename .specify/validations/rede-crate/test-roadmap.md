# Test roadmap — rede-crate (114)

- **Escopo**: extração do `protocolo` para `insurgencia-rede` e reexportação pelo `servidor`.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` → 51 testes verdes.
  2. `./verify.sh` → `ALL STAGES OK`.
  3. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/rede` (novo), `crates/servidor/{Cargo.toml,src/lib.rs}`, `Cargo.lock`, artefatos SDD.
- **Automatização**: 100%.
- **Rollback**: reverter os commits do ciclo.
