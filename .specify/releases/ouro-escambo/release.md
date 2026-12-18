# Release R7 — ouro-escambo

**SemVer:** MINOR no changelog local. A versão do workspace permanece `0.1.0`
(protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-18

## Changelog

- Aliança Mercantil Q (Escambo, GDD §10.7) implementada: `escambo_materiais` e
  `escambo_suprimentos` (29ª/30ª ações) trocam 20 de Ouro do time por 15 Materiais
  ou 15 Suprimentos junto a um ponto de coleta a ≤3 m, com 10 de Fôlego e recarga
  de 8 s. Adaptação declarada: a execução de 0,5 s do GDD é aplicada no tick.
- Ouro entra como reserva do time em `Mundo` (`ouro`), coberto pelo hash; abate
  de PNJ via `atacar_pnj` credita 12 de Ouro (`[HIPÓTESE]`: PNJ ≙ Súdito inimigo,
  GDD §11).
- Recusas tipadas: `EscamboEmRecarga` (nova), `SaldoInsuficiente`,
  `DestinoInvalido`, `FolegoInsuficiente`.
- Cliente ainda sem tecla/HUD de Ouro e Escambo: limitação declarada.

## Rastreabilidade

- FR-096-1..6, T001–T008 (`specs/096-ouro-escambo/tasks.md`).
- Assess com `go`: `.specify/assessments/ouro-escambo/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

`git revert <commit do ciclo>`; sem migração, sem estado persistido, hash
volta ao valor anterior.
