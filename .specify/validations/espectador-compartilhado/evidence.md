# Evidence — espectador-compartilhado (118)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/espelho-118`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor -p insurgencia-rede`
   → `Summary [ 189.532s] 54 tests run: 54 passed (2 slow), 0 skipped`, incluindo `espectador_compartilhado_espelha_em_thread`.
2. `cargo clippy -p insurgencia-rede -p insurgencia-sim -p insurgencia-servidor --all-targets -- -D warnings` → sem achados após 2 correções.
3. `./verify.sh`
   → `Summary [ 212.196s] 406 tests run: 406 passed (2 slow), 0 skipped`; `verify.sh: ALL STAGES OK`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções do teste novo

- `espelho().tick == TICKS` após a partida e o encerramento da thread.
