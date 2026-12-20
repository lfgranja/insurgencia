# Evidence — captura-topo-rede (107)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/topo-107`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor --test rede`
   → `Summary [ 16.903s] 16 tests run: 16 passed, 0 skipped`, incluindo `captura_legitima_da_ilha_topo_pela_rede` (5,501 s).
2. `cargo clippy -p insurgencia-servidor --all-targets -- -D warnings` → `cargo clippy: No issues found`.
3. `./verify.sh`
   → `Summary [ 23.277s] 396 tests run: 396 passed, 0 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções do teste novo

- Ambos os clientes convergem no hash do servidor.
- `ilhas_capturadas()` contém a ilha 1.
- `progresso_alavancas()` contém `(1, 3)`.
