# Evidence — aceite-captura-forjada (103)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/captura-103` · **Head do PR**: `019f891`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor --test rede`
   → `Summary [ 8.460s] 12 tests run: 12 passed, 0 skipped`, incluindo `captura_forjada_recusada_e_ilha_neutra`.
2. `cargo clippy -p insurgencia-servidor --all-targets -- -D warnings`
   → `cargo clippy: No issues found`.
3. `./verify.sh` (head `019f891`)
   → `Summary [ 11.734s] 392 tests run: 392 passed, 0 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
4. Gates Python (worktree): `sdd-completeness` PASS (98 specs, 0 gaps), `work-order-dag` PASS (98 arquivos, 959 tarefas, 0 ciclos), `task-id-uniqueness` PASS, `converge-append-only` PASS (77 baselinados, 0 reescritos), `hub-docs-gate` PASS, `asset-manifest` PASS.
5. CI do ALVO: run 50605740562 no head `494aba9` (superseded) verde em `changes`/`gates`/`rust-gate`/`rust`; o head final `019f891` é reavaliado antes do merge (`gh pr checks 210`).

## Asserções do teste novo

- `modificado.forjado_enviado` = true; `modificado.recusas` contém `alavanca fora de alcance`.
- `modificado.forjados_replicados == 0` (contador casa `peer_id` + `seq` do comando forjado).
- `modificado.convergiu()` e `normal.convergiu()`.
- `servidor.ilhas_capturadas()` vazio ao fim da partida (guarda estrutural; mundo da fatia sem ilhas).

## Limitação registrada

O mundo da fatia de rede é `Mundo::new()` sem ilhas semeadas e o snapshot não transporta estado de ilha; a neutralidade da ilha é uma guarda estrutural, não a prova completa do critério. Recusa estável e não replicação da ação real forjada estão provadas.
