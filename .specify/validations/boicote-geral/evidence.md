# Evidence — boicote-geral (101)

Data: 2026-12-19 · worktree `.specify/queue/worktrees/boicote-101` (base `origin/dev` `157384c`).

## 1. Testes focados (9 novos)

```text
$ cargo test -p insurgencia-sim --test simulacao boicote
running 9 tests
test boicote_congela_coleta_de_coletor_inimigo ... ok
test boicote_cancela_por_dano_e_por_mover ... ok
test boicote_fecha_rota_inimiga_durante_a_janela ... ok
test boicote_esta_na_whitelist_e_exige_destino ... ok
test boicote_recusas ... ok
test boicote_uma_ativacao_por_jogador_por_tick ... ok
test boicote_suspende_renda_de_monopolio_inimigo ... ok
test hash_estado_cobre_o_boicote ... ok
test boicote_canaliza_45_ticks_e_abre_janela_de_300 ... ok
test result: ok. 9 passed; 0 failed
```

## 2. Gate autoritativo

```text
$ ./verify.sh
verify.sh: ALL STAGES OK
```

## 3. Gates Python determinísticos

```text
sdd-completeness: PASS (spec_dirs=96 gaps=0)
work-order-dag: PASS (files=96 tasks=930 edges=341 cycles=0)
task-id-uniqueness: PASS (tasks_files=96 duplicates=0)
converge-append-only: PASS (files=75 baselined=75)
hub-docs-gate: PASS (0 errors, 0 warnings)
check_asset_manifest: PASS (entradas=267 erros=0)
```

## Correções da ACR (2026-12-19)

```text
$ cargo test -p insurgencia-sim --test simulacao boicote
13 passed; 0 failed

$ ./verify.sh
verify.sh: ALL STAGES OK
```

## ACR rodada 2 (2026-12-19)

```text
$ cargo test -p insurgencia-sim --test simulacao boicote
14 passed; 0 failed
```
