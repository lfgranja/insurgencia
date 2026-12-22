# Test roadmap - canonicalizacao-nos (132)

- **Escopo**: nota de supersessão no GDD.
- **Pré-condições**: worktree sobre `origin/dev`.
- **Passos**:
  1. `grep -n 'Nota de evolução' 'docs/GDD - Insurgência.md'` e ler a nota.
  2. Conferir que o texto antigo permanece.
  3. 6 gates Python locais; agregado Rust no CI.
- **Superfícies**: `docs/GDD - Insurgência.md` e artefatos SDD.
- **Automatização**: gates; a leitura é humana.
- **Rollback**: reverter o commit.
