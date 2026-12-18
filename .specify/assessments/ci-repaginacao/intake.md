# Intake — ci-repaginacao

- **Slug**: ci-repaginacao
- **Data**: 2026-12-18
- **Origem**: instrução obrigatória do SWE preservada em `.specify/memory/INBOX-repaginação-ci-cd-2026-12-08.md` (fonte: assess `ci-cd-repaginacao-zero-path-aware` da factory). Vale para o próximo ciclo 80/20 do repo.
- **Pedido**: repaginar o CI/CD do repo antes de feature nova: baseline registrada, workflow sempre dispara, job `changes` determinístico, jobs por domínio condicionais, um agregador `if: always()` como required preservando o nome protegido, conjunto `shared⇒full` versionado, cache por pool de confiança, full pós-merge + nightly, provas com canários.
- **Contexto verificado**: workflow único `.github/workflows/ci-gates.yml` com jobs `gates` (Python) + `rust` (`./verify.sh`); contextos obrigatórios `gates` e `rust` na proteção de `dev`/`main` (`strict=true`); sem filtro de paths, sem agregador, sem cache, sem schedule.
- **Tier 4 (não tocável)**: nomes de contexto required, proteção de branch, secrets, cache compartilhado entre pools de confiança, deploy.
