# Release R7 — bots-locais

**SemVer:** MINOR no changelog local. A versão do workspace permanece
`0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-12

## Changelog

- Bots locais determinísticos opt-in (`--bots`): policy pura na lib emite
  um `propaganda_no` pré-validado por bot-líder (1/Nó, nível ≥3, 1× via
  `no_alvo`), semeia peers 4..=10 no espelho e rotula a HUD com
  `Bots locais: 7 (espelho, sem rede)` enquanto ativa.
- Partida local 10-peer até a vitória provável, provada por harness
  tick-a-tick com hash reproduzível; sem a flag, cliente idêntico ao 075.
- Fecha o passo C (não-rede) da sequência do assess `rede-real` (076).

## Rastreabilidade

- FR-077-1..5, T001–T009 (`specs/077-bots-locais/tasks.md`).
- Assess com `go`: `.specify/assessments/bots-locais/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; nenhuma migração de dados. Sem `--bots`,
nenhum comportamento novo permanece observável.
