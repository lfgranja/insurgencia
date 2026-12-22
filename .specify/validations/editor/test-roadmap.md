# Test roadmap - editor (131)

- **Escopo**: CLI de autoria de Módulos.
- **Pré-condições**: worktree sobre `origin/dev`.
- **Passos**:
  1. `cargo nextest run -p insurgencia-modulo-cli`
  2. `cargo run -p insurgencia-modulo-cli --bin insurgencia-modulo -- selar <copia-do-exemplo>` (hash preservado)
  3. `./verify.sh` no CI do ALVO.
- **Superfícies**: `crates/modulo-cli/`.
- **Automatização**: 100% automatizado.
- **Rollback**: reverter o commit (crate nova, sem consumidor no runtime).
