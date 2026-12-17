# Release R7 — a-revolta

**SemVer:** MINOR no changelog local. A versão do workspace permanece
`0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-17

## Changelog

- Camponês R (A Revolta, GDD §10.5) implementado: ação pessoal (custo 45
  de Fôlego + 20 Suprimentos, recarga 110 s, nível 6) que invoca três
  paramilitares aliados de 200 PV por 12 s, que atacam o jogador inimigo
  mais próximo na cadência de PNJ. Adaptações declaradas: paramilitares
  estáticos (o protótipo não move PNJs), não alvo de ataque e sem
  velocidade de ataque. Cliente: tecla `4` + 14º slot `4 Revolta`
  (fileira 1184px no normal; compacto recalibrado a 52/4) + rótulo no
  feed.

## Rastreabilidade

- FR-093-1..5, T001–T009 (`specs/093-a-revolta/tasks.md`).
- Assess com `go`: `.specify/assessments/a-revolta/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; o token sai da whitelist, `paramilitares` e
`revolta_recarga_ticks` somem do hash (goldens voltam), o sistema de
paramilitares some e a fileira volta a 13 slots/1100px. Sem migração de
dados.
