# Release R7 — rede-loopback

**SemVer:** MINOR no changelog local. A versão do workspace permanece `0.1.0`; nenhum `Cargo.toml` é bumpado neste ciclo.

**Data:** 2026-12-19

## Changelog

- Especificação da fatia mínima de rede autoritativa em loopback (`specs/100-rede-loopback/`): servidor contínuo Lightyear em `127.0.0.1`, snapshot determinístico, dois clientes com `Mundo` espelho, hash conferido, validação autoritativa e condições CL-7; sem LAN, hosting, contas, lobby ou deploy.

## Rastreabilidade

- FR-100-1..8, T001–T008 (`specs/100-rede-loopback/tasks.md`).
- Assess com `go`: `.specify/assessments/rede-loopback/decision.md` (herda `rede-real` rodada 3). Sem bug associado. R6 N/A (BF-007).

## Rollback

Reverter o commit: a spec e os artefatos SDD somem; nenhum runtime, dependência ou dado é afetado.
