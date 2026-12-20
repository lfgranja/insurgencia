# Evidence — sincronia-rede (108)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/sinc-108`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor --test rede`
   → `Summary [ 18.097s] 18 tests run: 18 passed, 0 skipped`, incluindo `sincronia_exige_peers_distintos` (2,400 s) e `um_unico_peer_nao_inicia_sincronia` (2,236 s).
2. `cargo clippy -p insurgencia-servidor --all-targets -- -D warnings` → `cargo clippy: No issues found`.
3. `./verify.sh`
   → `Summary [ 23.659s] 398 tests run: 398 passed, 0 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções dos testes novos

- 3 peers distintos sinalizando → `sincronias_iniciadas() == 1`; todos convergem.
- 1 peer sinalizando duas vezes → `sincronias_iniciadas() == 0`; converge.
