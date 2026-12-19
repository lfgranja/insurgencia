# Evidence: praticas-agenticas-video

- **Executado em**: 2026-12-18 (worktree `assess-video`, PR #186)
- **Roteiro**: `.specify/validations/praticas-agenticas-video/test-roadmap.md`

## Saída observada `[EV]`

```text
$ python3 scripts/ci/check_sdd_completeness.py
sdd-completeness: PASS (spec_dirs=95 gaps=0 baselined=0 strict_from=88)
exit=0

$ python3 scripts/ci/check_work_order_dag.py
work-order-dag: PASS (files=95 tasks=918 edges=341 cycles=0)
exit=0

$ python3 scripts/ci/check_task_id_uniqueness.py
task-id-uniqueness: PASS (tasks_files=95 duplicates=0 baselined=0)
exit=0

$ python3 scripts/ci/check_converge_append_only.py
converge-append-only: PASS (files=74 baselined=74)
exit=0

$ python3 scripts/ci/hub_docs_gate.py
hub-docs-gate: PASS (0 errors, 0 warnings)
exit=0

$ python3 scripts/ci/check_asset_manifest.py
check_asset_manifest: PASS (entradas=267 erros=0)
exit=0

$ python3 docs/media/praticas-agenticas-video/render.py
render ok: docs/media/praticas-agenticas-video/out/01-assess.html docs/media/praticas-agenticas-video/out/01-assess.png
exit=0
```

Inspeção do PNG: 1400×900, logo MDMV colorida, sem overflow de texto (o renderer aborta se o layout exceder `ALTURA - 60`).

CI remoto observado no PR #186 (run `50440272409`): `changes` pass · `gates` pass · `rust-gate` skipping · agregador `rust` pass.

## Não executado

- `./verify.sh` / `cargo`: não aplicável (PR sem mudança Rust ou shared); o agregador `rust` do CI ainda avalia o PR.
