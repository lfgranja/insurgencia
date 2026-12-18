# Evidence — rotas-comerciais (099)

Data: 2026-12-18 · worktree `.specify/queue/worktrees/ciclo-099` (base `origin/dev` `43c6302`).

## 1. Testes focados (12 novos)

```text
$ cargo test -p insurgencia-sim --test simulacao rotas
cargo test: 14 passed, 235 filtered out (1 suite, 0.02s)
```

## 2. Suíte completa

```text
$ cargo nextest run --workspace
Summary [   2.271s] 343 tests run: 343 passed, 0 skipped
```

## 3. Gate autoritativo

```text
$ ./verify.sh
verify.sh: stage 1/4 — cargo check
verify.sh: stage 1 ok (8s)
verify.sh: stage 2/4 — cargo clippy
verify.sh: stage 2 ok (5s)
verify.sh: stage 3/4 — cargo nextest run --workspace
verify.sh: stage 3 ok (27s)
verify.sh: stage 4/4 — cargo fmt --all -- --check
verify.sh: stage 4 ok (1s)
verify.sh: ALL STAGES OK
```

## 4. Gates Python determinísticos

```text
$ python3 scripts/ci/check_sdd_completeness.py
sdd-completeness: PASS (spec_dirs=94 gaps=0 baselined=0 strict_from=88)
$ python3 scripts/ci/check_work_order_dag.py
work-order-dag: PASS (files=94 tasks=910 edges=341 cycles=0)
$ python3 scripts/ci/check_task_id_uniqueness.py
task-id-uniqueness: PASS (tasks_files=94 duplicates=0 baselined=0)
$ python3 scripts/ci/check_converge_append_only.py
converge-append-only: PASS (files=73 baselined=73)
$ python3 scripts/ci/hub_docs_gate.py
hub-docs-gate: PASS (0 errors, 0 warnings)
$ python3 scripts/ci/check_asset_manifest.py
check_asset_manifest: PASS (entradas=267 erros=0)
```

## 5. Não executado

- CI remoto no head do PR: `[NV]` até o push.
