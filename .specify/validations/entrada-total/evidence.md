# Evidence — entrada-total (122)

**Data**: 2026-12-21 · **Worktree**: `.specify/queue/worktrees/entrada-total-122`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-cliente`
   → `Summary [ 0.762s] 43 tests run: 43 passed, 0 skipped`, incluindo `drenar_entrada_transfere_para_a_fila_em_ordem`.
2. `cargo clippy -p insurgencia-cliente --all-targets -- -D warnings` → `cargo clippy: No issues found`.
3. `./verify.sh`
   → `Summary [ 220.223s] 412 tests run: 412 passed (3 slow), 0 skipped`; `verify.sh: ALL STAGES OK`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções do teste unitário

- 2 comandos pendentes → fila com os 2 na ordem original, fila local vazia.
- Comandos com e sem destino preservam `(acao, destino)`.
