# Evidence — rede-loopback (100)

Data: 2026-12-19 · worktree `.specify/queue/worktrees/ciclo-100` (base `origin/dev` `9ce5b26`).

Ciclo de especificação: não há execução de testes de runtime nesta entrega; o roteiro de aceitação da fatia fica para o ciclo de implementação.

## Gates Python determinísticos

```text
$ python3 scripts/ci/check_sdd_completeness.py
sdd-completeness: PASS (spec_dirs=95 gaps=0 baselined=0 strict_from=88)
$ python3 scripts/ci/check_work_order_dag.py
work-order-dag: PASS (files=95 tasks=918 edges=341 cycles=0)
$ python3 scripts/ci/check_task_id_uniqueness.py
task-id-uniqueness: PASS (tasks_files=95 duplicates=0 baselined=0)
$ python3 scripts/ci/check_converge_append_only.py
converge-append-only: PASS (files=74 baselined=74)
$ python3 scripts/ci/hub_docs_gate.py
hub-docs-gate: PASS (0 errors, 0 warnings)
$ python3 scripts/ci/check_asset_manifest.py
check_asset_manifest: PASS (entradas=267 erros=0)
```

## Não executado

- Testes de aceitação da fatia (implementação futura): `[NV]`.
- CI remoto no head do PR: `[NV]` até o push.

## Implementação (2026-12-19)

```text
$ cargo test -p insurgencia-servidor --test rede
running 2 tests
test comando_forjado_nao_e_replicado ... ok
test dois_clientes_convergem_em_loopback ... ok
test result: ok. 2 passed; 0 failed  (0.37s)

$ cargo nextest run -p insurgencia-servidor
Summary [   0.744s] 28 tests run: 28 passed, 0 skipped

$ ./verify.sh
verify.sh: ALL STAGES OK

$ 6 gates Python
sdd-completeness: PASS (spec_dirs=95 gaps=0)
work-order-dag: PASS (files=95 tasks=918 edges=341 cycles=0)
task-id-uniqueness: PASS (tasks_files=95 duplicates=0)
converge-append-only: PASS (files=74 baselined=74)
hub-docs-gate: PASS (0 errors, 0 warnings)
check_asset_manifest: PASS (entradas=267 erros=0)
```

## Correções da ACR (2026-12-19)

```text
$ cargo test -p insurgencia-servidor --test rede
test dois_clientes_convergem_em_loopback ... ok
test comando_forjado_nao_e_replicado ... ok
test result: ok. 2 passed; 0 failed  (2.38s, cadência real de 30 Hz)

$ ./verify.sh
verify.sh: ALL STAGES OK
```

## Resync (2026-12-19)

```text
$ cargo test -p insurgencia-servidor --test rede
test dois_clientes_convergem_em_loopback ... ok
test comando_forjado_nao_e_replicado ... ok
test cliente_recupera_tick_perdido_por_replay ... ok
test result: ok. 3 passed; 0 failed  (2.37s)

$ ./verify.sh
verify.sh: ALL STAGES OK
```

## Correções da ACR do #183 (2026-12-19)

```text
$ cargo test -p insurgencia-servidor --test rede
3 passed; 0 failed  (2.36s)

$ ./verify.sh
verify.sh: ALL STAGES OK
```

## Aceite MVP §16.4 em loopback (2026-12-19)

```text
$ cargo test -p insurgencia-servidor --test rede
test dois_clientes_convergem_em_loopback ... ok
test comando_forjado_nao_e_replicado ... ok
test cliente_recupera_tick_perdido_por_replay ... ok
test duas_partidas_consecutivas_uma_com_cliente_modificado ... ok
test result: ok. 4 passed; 0 failed  (6.79s)
```

## Extensão LAN (2026-12-19)

```text
$ cargo test -p insurgencia-servidor --test rede
test dois_clientes_convergem_em_loopback ... ok
test comando_forjado_nao_e_replicado ... ok
test cliente_recupera_tick_perdido_por_replay ... ok
test dois_clientes_convergem_fora_do_loopback ... ok
test duas_partidas_consecutivas_uma_com_cliente_modificado ... ok
test result: ok. 6 passed; 0 failed  (6.88s)
```

## Correções da ACR do #195 (2026-12-19)

```text
$ cargo test -p insurgencia-servidor --test rede
test result: ok. 6 passed; 0 failed  (6.55s)

$ ./verify.sh
verify.sh: ALL STAGES OK
```

## Duas máquinas de rede (2026-12-19)

```text
$ CARGO_TARGET_DIR=... ./scripts/testes/lan_duas_maquinas.sh
lan: servidor em 10.200.0.1:56172 (namespace A)
SERVIDOR 10.200.0.1:56172
FIM 60
CLIENTE id=2 ticks=60 divergiu=None convergiu=true
CLIENTE id=1 ticks=60 divergiu=None convergiu=true
lan ok: dois namespaces independentes convergiram via veth
```

## Token de peer (2026-12-19)

```text
$ cargo test -p insurgencia-servidor --test rede
test dois_clientes_com_token_convergem ... ok
test cliente_com_token_errado_e_recusado ... ok
... (8 passed; 0 failed)
```

```text
$ ./verify.sh
verify.sh: ALL STAGES OK
```

## Entrada tardia (2026-12-19)

```text
$ cargo test -p insurgencia-servidor --test rede
... 9 passed; 0 failed  (8.66s)
```

## Correções da ACR do #205 (2026-12-19)

```text
$ cargo test -p insurgencia-servidor --test rede
test result: ok. 11 passed; 0 failed  (9.05s)

$ ./verify.sh
verify.sh: ALL STAGES OK
```
