# Evidence — recarga-ponto-rede (110)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/recarga-110`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor --test rede`
   → `Summary [ 58.893s] 20 tests run: 20 passed, 0 skipped`, incluindo `ponto_esgota_recarrega_e_volta_a_creditar` (42,318 s).
2. `cargo clippy -p insurgencia-servidor --all-targets -- -D warnings` → `cargo clippy: No issues found`.
3. `./verify.sh`
   → `Summary [ 67.483s] 400 tests run: 400 passed, 0 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções do teste novo

- `materiais(coletor) >= 20` (4 ciclos; impossível sem recarga, estoque inicial 15).
- `materiais(outro) == 0`.
- Ambos os clientes convergem no hash do servidor.
