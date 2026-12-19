# Evidence — oficina-de-campo (102)

Data: 2026-12-19 · worktree `.specify/queue/worktrees/oficina-102` (base `origin/dev` `7020f7e`).

## 1. Testes

```text
$ cargo test -p insurgencia-sim --test simulacao
test result: ok. 274 passed; 0 failed  (inclui os 11 cenários da Oficina)
```

## 2. Gate autoritativo

```text
$ ./verify.sh
verify.sh: ALL STAGES OK
```

## 3. Gates Python determinísticos

```text
sdd-completeness: PASS (spec_dirs=97 gaps=0)
work-order-dag: PASS (files=97 tasks=938 edges=341 cycles=0)
task-id-uniqueness: PASS (tasks_files=97 duplicates=0)
converge-append-only: PASS (files=76 baselined=76)
hub-docs-gate: PASS (0 errors, 0 warnings)
check_asset_manifest: PASS (entradas=267 erros=0)
```

## Correções da ACR (2026-12-19)

```text
$ cargo test -p insurgencia-sim --test simulacao
test result: ok. 281 passed; 0 failed

$ ./verify.sh
verify.sh: ALL STAGES OK
```
