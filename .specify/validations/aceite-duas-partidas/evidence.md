# Evidence — aceite-duas-partidas (124)

**Data**: 2026-12-21 · **Worktree**: `.specify/queue/worktrees/aceite-124`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor -E 'test(aceite_duas_partidas)' --run-ignored only`
   → `PASS [ 277.755s]`, `Summary [ 277.771s] 1 test run: 1 passed (1 slow), 51 skipped`, `EXIT=0`.
   - Partida 1: dois clientes normais → vitória.
   - Partida 2: cliente modificado (forja `sinalizar_alavanca`) → vitória, sem divergência; a forja não captura.
2. `./verify.sh` (gate padrão, aceite ignorado)
   → `Summary [ 265.948s] 413 tests run: 413 passed (3 slow), 1 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
3. Gates Python e CI do ALVO: registrados no head final do PR.

## Nota

O teste é `#[ignore]` de propósito (custo de ~278 s); o gate padrão não o executa. A execução acima é a prova única registrada neste ciclo.

## 2026-12-22 - rodada 2

1. `cargo nextest run -p insurgencia-servidor -E 'test(aceite_duas_partidas)' --run-ignored only`
   → `PASS [ 283.155s]`, `Summary [ 283.160s] 1 test run: 1 passed (1 slow), 51 skipped`, `EXIT=0`.
   - Worktree `.specify/queue/worktrees/reconcile-269` (base `dev` `a19fdb8` + merge de `main` `d786183`).
   - Partida 1: dois clientes normais → vitória.
   - Partida 2: cliente modificado (forja `sinalizar_alavanca`) → vitória, sem divergência; a forja não captura.

## 2026-12-22 - rodada 3 (após elites/stats/visual/posição)

1. `cargo nextest run -p insurgencia-servidor -E 'test(aceite_duas_partidas)' --run-ignored only`
   → `PASS [ 274.865s]`, `Summary [ 274.868s] 1 test run: 1 passed (1 slow), 51 skipped`, `EXIT=0`.
   - Worktree `.specify/queue/worktrees/aceite-r3-138`, base `origin/dev` `2848d0b`.
   - Partida 1: dois clientes normais → vitória.
   - Partida 2: cliente modificado (forja `sinalizar_alavanca`) → vitória, sem divergência; a forja não captura.
   - Nenhuma regressão após as specs 130/133/135/137.
