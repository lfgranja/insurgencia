# Research — ci-repaginacao

## Estado atual (origin/dev `c0339c6`)
- `.github/workflows/ci-gates.yml` (65 linhas): trigger `pull_request`/`push` para `dev` e `main`; jobs `gates` (5 scripts Python, ~10 s) e `rust` (`./verify.sh`, ~5 min). Sem `paths:`, sem agregador, sem cache, sem `schedule`, sem job de deploy.
- Proteção de `dev`/`main`: required checks `gates` e `rust`; `strict=true`; sem force-push/deleção; sem exigência de revisão.
- Baseline medida em 2026-12-18 (`gh run list --workflow deterministic-gates`, 40 runs verdes): **p50 = 5,1 min**, mín 3,8, máx 6,5 ⇒ ~5,2 runner-minutos por PR (dois jobs em paralelo).

## Fontes
- INBOX do SWE (`.specify/memory/INBOX-repaginação-ci-cd-2026-12-08.md`) com a instrução redigida do assess do hub.
- `documentos/padrao-autonomia-merge-dev.md` (HQ): não alterar nomes de contexto/proteção; merge em `dev` autônomo com tríade.
- GitHub Actions: `pull_request` usa o workflow do merge ref; jobs condicionais com `needs` + agregador `if: always()` preservam o nome do contexto.
