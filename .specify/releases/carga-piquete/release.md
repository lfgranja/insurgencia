# Release R7 — carga-piquete

**SemVer:** MINOR no changelog local. A versão do workspace permanece
`0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-14

## Changelog

- Guerreiro E (Carga de Piquete, GDD §10.6) implementado: instantânea
  (custo 25, destino ≤6 m, recarga 12 s, nível 3, bloqueada por
  silêncio) que desloca o conjurador e empurra jogadores no corredor
  de 1,5 m por 2 m, com lentidão de 15% por 2 s via limite de `mover`
  ×0,85. Só jogadores (PNJs fora, limitação declarada); sem colisão de
  terreno (semântica atual do `mover`). Cliente: tecla `X` + 9º slot
  `X Carga` (fileira 764px) + rótulo no feed.

## Rastreabilidade

- FR-087-1..5, T001–T009 (`specs/087-carga-piquete/tasks.md`).
- Assess com `go`: `.specify/assessments/carga-piquete/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; o token sai da whitelist, os campos
somem do hash (goldens voltam), a lentidão some da validação de
`mover` e a fileira volta a 8 slots/680px. Sem migração de dados.
