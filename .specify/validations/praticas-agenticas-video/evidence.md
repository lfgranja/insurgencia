# Evidence: praticas-agenticas-video

- **Executado em**: 2026-12-18 (worktree `assess-video`, head do PR #186 antes da publicação deste arquivo)
- **Roteiro**: `.specify/validations/praticas-agenticas-video/test-roadmap.md`

## Saída observada `[EV]`

```text
check_sdd_completeness: exit 0
check_work_order_dag: exit 0
check_task_id_uniqueness: exit 0
check_converge_append_only: exit 0
hub_docs_gate: exit 0
check_asset_manifest: exit 0
```

Renderer:

```text
ok render ok: docs/media/praticas-agenticas-video/out/01-assess.html
ok render ok: docs/media/praticas-agenticas-video/out/01-assess.png
```

Inspeção do PNG: 1400×900, logo MDMV colorida, sem overflow de texto (o renderer aborta se o layout exceder `ALTURA - 60`).

## Não executado

- `./verify.sh` / `cargo`: não aplicável (PR sem mudança Rust ou shared). O agregador `rust` do CI ainda avalia o PR.
- CI remoto: status no PR #186 (não copiado aqui para não envelhecer).
