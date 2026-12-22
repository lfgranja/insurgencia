# Evidence - elites-stats (133)

**Data**: 2026-12-22 · **Worktree**: `.specify/queue/worktrees/elites-stats-133` · **Base**: `fe46a9a` (origin/dev)

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-sim -E 'test(elite_tem_pv_dobrado_e_causa_dano_dobrado)'`
   -> `PASS insurgencia-sim::simulacao elite_tem_pv_dobrado_e_causa_dano_dobrado`; `Summary 1 test run: 1 passed, 281 skipped`; exit 0.
2. `cargo nextest run -p insurgencia-sim` -> `Summary 282 tests run: 282 passed, 0 skipped` (regressão de goldens verde).
   `cargo clippy -p insurgencia-sim --all-targets -- -D warnings` -> sem warnings; `cargo fmt --all` aplicado.
3. Gate completo (`./verify.sh`): [NV] ate o CI do ALVO rodar no head do PR.

## Observações

- `adicionar_pnj` continua com `PV_PNJ`; só a elite usa `PV_PNJ_ELITE`.
- Nenhum campo novo no `Pnj`: a serialização do hash não mudou.
