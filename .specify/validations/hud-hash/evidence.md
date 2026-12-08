# Evidência — hud-hash

**Data:** 2026-12-08 · **Worktree:** `.specify/queue/worktrees/cycle-066` · **Branch:** `feature/066-hud-hash` · **Base:** `origin/dev = 7289c54`

## Roteiro executado (local, [EV])

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | `FMT_EXIT=0` | PASS |
| 2 | `cargo test -p insurgencia-cliente --lib` | `11 passed; 0 failed` (inclui `testes::hash_curto_limita_a_doze_caracteres ... ok`) | PASS |
| 3 | `cargo check -p insurgencia-cliente --all-targets` | `Finished \`dev\` profile ... in 4m 12s`, `CHECK_EXIT=0` | PASS |
| 4 | `cargo clippy -p insurgencia-cliente --all-targets -- -D warnings` | `CLIPPY_EXIT=0` | PASS |
| 5 | `python3 scripts/ci/check_sdd_completeness.py` | `sdd-completeness: PASS (spec_dirs=65 gaps=0)` | PASS |
| 6 | `python3 scripts/ci/check_work_order_dag.py` | `work-order-dag: PASS (files=65 tasks=675 edges=341 cycles=0)` | PASS |
| 7 | `python3 scripts/ci/check_task_id_uniqueness.py` | `task-id-uniqueness: PASS (tasks_files=65 duplicates=0)` | PASS |
| 8 | `python3 scripts/ci/check_converge_append_only.py` | `converge-append-only: PASS (files=44 baselined=44)` | PASS |
| 9 | `python3 scripts/ci/hub_docs_gate.py` | `hub-docs-gate: PASS (0 errors, 0 warnings)` | PASS |

## Observação visual

A HUD é renderizada pela Bevy e exige display; o ambiente desta execução é
headless. A linha `Hash: {hash}` foi verificada por revisão do `format!` e pelo
teste unitário do helper. Captura de tela: **dispensada** (sem display), conforme
justificativa registrada aqui.

## [NV]

- CI remoto (`gates`/`rust`) no head do PR — não observado nesta execução.
- Revisão de código agêntica independente — pendente no PR.
