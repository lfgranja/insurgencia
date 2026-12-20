# Evidence — ponto-coleta-forjado (105)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/ponto-105`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor --test rede`
   → `Summary [ 10.739s] 14 tests run: 14 passed, 0 skipped`, incluindo `ponto_coleta_forjado_recusado_sem_credito` (4,180 s).
2. `cargo clippy -p insurgencia-servidor --all-targets -- -D warnings` → `cargo clippy: No issues found`.
3. `./verify.sh`
   → `Summary [ 15.459s] 394 tests run: 394 passed, 0 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções do teste novo

- O forjador recebe `destino ausente ou fora do ponto` e converge.
- `materiais(1)` e `materiais(2)` = 0 ao fim (nenhum crédito).
- 120 ticks > ciclo de 3 s: um aceite teria creditado.
