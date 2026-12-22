# Evidence - editor-validar (134)

**Data**: 2026-12-22 · **Worktree**: `.specify/queue/worktrees/editor-validar-134` · **Base**: `65d3ebd` (origin/dev)

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-modulo-cli --no-fail-fast`
   -> `Summary 7 tests run: 7 passed, 0 skipped` (exit 0): 5 anteriores + `validar_aprova_modulo_selado_e_recusa_hash_divergente` + `validar_pela_linha_de_comando_usa_exit_codes_estaveis` (0/1/2 reais do binário).
2. `cargo clippy -p insurgencia-modulo-cli --all-targets -- -D warnings` -> sem warnings.
3. `cargo fmt --all` aplicado.
4. Gate completo (`./verify.sh`): [NV] até o CI do ALVO no head do PR.

## Observações

- `validar` não grava: nenhum arquivo do Módulo muda (os testes releem o hash depois).
- `--json` imprime em stdout; erros continuam em stderr.
