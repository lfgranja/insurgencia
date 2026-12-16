# Evidence — estado-pos-087 (docs-only)

Head base: `origin/dev=a108c44`. Worktree: `.specify/queue/worktrees/estado-pos-087`, branch `docs/estado-pos-087`.
Sessão: `20261216T042407Z-estado-pos-087` ("Insurgência - estado pós-087").

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | 5 gates Python de CI (`scripts/ci/check_*.py`, `hub_docs_gate.py`) na worktree, 2026-12-16 | `sdd-completeness: PASS (spec_dirs=83 gaps=0 baselined=0 strict_from=88)`; `work-order-dag: PASS (files=83 tasks=812 edges=341 cycles=0)`; `task-id-uniqueness: PASS (tasks_files=83 duplicates=0)`; `converge-append-only: PASS (files=62 baselined=62)`; `hub-docs-gate: PASS (0 errors, 0 warnings)` | PASS |
| 2 | `./verify.sh` na worktree (target aquecida do ciclo-087 via `CARGO_TARGET_DIR`), 2026-12-16 | stage 1 check ok (6s); stage 2 clippy ok (6s); stage 3 nextest **274 passed, 0 skipped** (20s); stage 4 fmt ok (1s); `verify.sh: ALL STAGES OK` | PASS |
| 3 | Revisão factual do diff contra `origin/dev` (recomputada do repo) | diff: `AGENTS.md` 6 hunks intencionados; `ROADMAP.md`/`OBJETIVO.md` só inserções de notas datadas + troca de cabeçalho da nota 2026-12-13 para histórica | PASS |
| 4 | ACR independente (agente `general`, contexto limpo, sem autoavaliação; sessão `ses_d82e74fe0ffexctpoIG6981GIx`) | veredito **sem bloqueadores**; 1 achado `[low]` (PNJs `101+` → `101–104 hoje`, corrigido neste ciclo) e 2 `[advisory]` registrados (cadeia histórica de notas; execução local 2026-12-14 só verificável intra-diff, já marcada `[NV]`) | PASS |
| 5 | CI remoto no head exato do PR (`gh pr checks`) + recheck pré-merge | (preencher após o PR) | pendente |

Capturas: `N/A — sem superfície de usuário` (mudança apenas documental).
