# Test roadmap — entrada-total (122)

- **Escopo**: toda a entrada local encaminhada para a fila da rede no modo conectado.
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1.
- **Passos**:
  1. `cargo nextest run -p insurgencia-cliente` → 43 verdes.
  2. `./verify.sh` → `ALL STAGES OK`.
  3. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/cliente/src/{lib,main}.rs`, artefatos SDD.
- **Automatização**: 100% no gate; o visual conectado é [NV].
- **Rollback**: reverter os commits do ciclo.
