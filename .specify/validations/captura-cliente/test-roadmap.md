# Test roadmap - captura-cliente (126)

- **Escopo**: flag de captura do cliente e prova visual do modo conectado.
- **Pré-condições**: worktree sobre `origin/dev`; servidor de exemplo compilado.
- **Passos**:
  1. `cargo nextest run -p insurgencia-cliente --lib -E 'test(captura)'`
  2. Servidor loopback + cliente `--servidor=127.0.0.1:7777 --captura <png> --captura-quadro <N>`.
  3. `./verify.sh` no CI do ALVO.
- **Superfícies**: `crates/cliente/src/{lib,main}.rs`, `docs/evidencias/ciclo-126-captura/`.
- **Automatização**: 1-2 automatizados; a inspeção do PNG é visual.
- **Rollback**: reverter o commit (flag nova, sem migração).
