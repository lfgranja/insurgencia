# Test roadmap - editor-validar (134)

- **Escopo**: subcomando `validar` (read-only).
- **Pré-condições**: worktree sobre `origin/dev`.
- **Passos**:
  1. `cargo nextest run -p insurgencia-modulo-cli --no-fail-fast`
  2. `cargo run -p insurgencia-modulo-cli --bin insurgencia-modulo -- validar modulos/exemplo`
  3. `./verify.sh` no CI do ALVO.
- **Superfícies**: `crates/modulo-cli/`.
- **Automatização**: 100%.
- **Rollback**: reverter o commit (subcomando novo).
