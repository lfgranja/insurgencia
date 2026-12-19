# Test roadmap: praticas-agenticas-video

- **Escopo**: PR docs-only (assessment do funil + mídia didática). Nenhuma mudança de código, gate ou harness.
- **Pré-condições**: worktree `assess-video` criada de `origin/dev` (`ae279f7`); `python3` com PIL 12.3.0; sem display.
- **Superfícies**: arquivos markdown em `.specify/assessments/praticas-agenticas-video/`; mídia estática em `docs/media/praticas-agenticas-video/out/`.
- **Automatização**: sim (comandos abaixo).
- **Rollback**: reverter o commit `docs(assess)` do PR; nada depende desses arquivos.

## Passos

1. `python3 scripts/ci/check_sdd_completeness.py`
2. `python3 scripts/ci/check_work_order_dag.py`
3. `python3 scripts/ci/check_task_id_uniqueness.py`
4. `python3 scripts/ci/check_converge_append_only.py`
5. `python3 scripts/ci/hub_docs_gate.py`
6. `python3 scripts/ci/check_asset_manifest.py`
7. `python3 docs/media/praticas-agenticas-video/render.py` (determinístico; gera `out/01-assess.{html,png}`)
8. Inspecionar `out/01-assess.png` (1400×900, logo MDMV, sem overflow).

## Fora do roteiro

- `cargo`/`verify.sh`: não aplicável a PR docs-only (o classificador path-aware pula `rust-gate`; o agregador `rust` ainda roda no CI).
- Captura de UI: não há superfície de usuário neste PR.
