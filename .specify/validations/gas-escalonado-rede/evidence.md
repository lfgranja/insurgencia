# Evidence — gas-escalonado-rede (109)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/gas-109`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor --test rede`
   → `Summary [ 22.373s] 19 tests run: 19 passed, 0 skipped`, incluindo `entrada_pingada_aplica_gas_na_rede` (12,349 s).
2. `cargo clippy -p insurgencia-servidor --all-targets -- -D warnings` → `cargo clippy: No issues found`.
3. `./verify.sh`
   → `Summary [ 30.847s] 399 tests run: 399 passed, 0 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções do teste novo

- `sincronias_iniciadas() == 0` (entrada pingada não captura).
- `vida(peer) < VIDA_MAXIMA` para os peers 1, 2 e 3.
- Os três clientes convergem no hash do servidor.
