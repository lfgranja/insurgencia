# Evidence — aceite-captura-forjada (103)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/captura-103` · **Head do PR**: `494aba9`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor --test rede`
   → `Summary [ 9.196s] 12 tests run: 12 passed, 0 skipped`, incluindo `captura_forjada_recusada_e_ilha_neutra` (2,323 s).
2. `cargo clippy -p insurgencia-servidor --all-targets -- -D warnings`
   → `cargo clippy: No issues found`.
3. `./verify.sh`
   → `Summary [ 11.658s] 392 tests run: 392 passed, 0 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
4. Gates Python (worktree): `sdd-completeness` PASS (98 specs, 0 gaps), `work-order-dag` PASS (98 arquivos, 959 tarefas, 0 ciclos), `task-id-uniqueness` PASS, `converge-append-only` PASS (77 baselinados), `hub-docs-gate` PASS, `asset-manifest` PASS.
5. CI do ALVO no head `494aba9` (run 50605740562): `changes` pass, `gates` pass, `rust-gate` pass (6m34s), agregador `rust` pass.

## Asserções do teste novo

- `modificado.forjado_enviado` = true; `modificado.recusas` contém `alavanca fora de alcance`.
- `modificado.forjados_replicados == 0`.
- `modificado.convergiu()` e `normal.convergiu()`.
- `servidor.ilhas_capturadas()` vazio ao fim da partida.
