# Release R7 — ferramentas-agricolas

**SemVer:** MINOR no changelog local. A versão do workspace permanece
`0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-16

## Changelog

- Camponês W (Ferramentas Agrícolas, GDD §10.5) implementado: ação
  pessoal sem destino (custo 10 de Fôlego, recarga 3 s, nível 2) que
  alterna a postura do jogador entre **Enxada** (ataques básicos
  aplicados a jogador ou PNJ infligem 2 s de lentidão; PNJ lento tem
  cadência reduzida a 4/5) e **Familiaridade com o Terreno** (no
  Delta, junto a Ponto de Coleta: +25% de limite de `mover` e +10% de
  resistência à lentidão). Cliente: tecla `O` + 10º slot com o nome da
  postura corrente (fileira 848px) + rótulo no feed com a postura.

## Rastreabilidade

- FR-088-1..6, T001–T009 (`specs/088-ferramentas-agricolas/tasks.md`).
- Assess com `go`: `.specify/assessments/ferramentas-agricolas/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; o token sai da whitelist, `postura`/
`ferramentas_recarga_ticks`/`lentidao` de PNJ somem do hash (goldens
voltam), a Enxada para de aplicar lentidão, o ramo de Familiaridade
sai da validação de `mover` e a fileira volta a 9 slots/764px. Sem
migração de dados.
