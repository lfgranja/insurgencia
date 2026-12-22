# Test roadmap - elite-visual (135)

- **Escopo**: distinção visual da elite no cliente.
- **Pré-condições**: worktree sobre `origin/dev`.
- **Passos**:
  1. `cargo nextest run -p insurgencia-cliente --lib -E 'test(dimensoes_marcador)'`
  2. Captura real: `insurgencia-cliente --captura docs/evidencias/ciclo-135-elite/elite-visual.png --captura-quadro 240`
  3. `./verify.sh` no CI do ALVO.
- **Superfícies**: `crates/cliente/src/{lib,main}.rs`, `docs/evidencias/ciclo-135-elite/`.
- **Automatização**: teste do helper automatizado; a inspeção da captura é visual.
- **Rollback**: reverter o commit (apresentação apenas).
