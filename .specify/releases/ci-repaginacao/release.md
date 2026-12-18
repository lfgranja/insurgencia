# Release R7 — ci-repaginacao

**SemVer:** MINOR no changelog local. A versão do workspace permanece `0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-18

## Changelog

- CI/CD path-aware: `changes` classifica os arquivos do evento (`scripts/ci/classificar_dominios.py`; shared e desconhecido forçam run completo), `rust-gate` só roda quando há domínio Rust/shared, e `rust` vira o agregador único `if: always()` que preserva o contexto protegido (verde se o pesado rodou ok ou foi pulado legitimamente; vermelho se falhou/cancelou). `gates` inalterado, cache de cargo por pool de confiança (save só em push, sem `target/`), run completo pós-merge e nightly agendado. Baseline p50 5,1 min/PR (2026-12-18).

## Rastreabilidade

- FR-098-1..7, T001–T009 (`specs/098-ci-repaginacao/tasks.md`).
- Assess com `go`: `.specify/assessments/ci-repaginacao/decision.md` (origem: INBOX do SWE de 2026-12-08). Sem bug associado. R6 N/A (BF-007).

## Rollback

Reverter os commits do ciclo: o workflow volta a um único job Rust sempre executado; sem migração de dados e sem impacto em proteção de branch.
