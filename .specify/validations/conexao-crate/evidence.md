# Evidence — conexao-crate (115)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/conexao-115`

## Comandos e saídas observadas

1. `cargo check -p insurgencia-servidor --all-targets` → compila.
2. `cargo nextest run -p insurgencia-servidor -p insurgencia-rede`
   → `Summary [ 98.987s] 51 tests run: 51 passed (1 slow), 0 skipped`.
3. `./verify.sh`
   → `Summary [ 111.458s] 403 tests run: 403 passed (1 slow), 0 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Observações

- `rede.rs` migrou por `git mv`; nenhum arquivo de `crates/sim` no diff.
- `servidor` ficou com `insurgencia-sim` + `insurgencia-rede` apenas.
