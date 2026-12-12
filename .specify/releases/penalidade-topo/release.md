# Release R7 — penalidade-topo

**SemVer:** MINOR no changelog local. A versão do workspace permanece
`0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-12

## Changelog

- Penalidade de grupo ×2 da Ilha do Topo (GDD §8.2): com um segundo
  aliado vivo da mesma equipe na vizinhança das alavancas, o efetivo de
  guardas dobra de 4 para 8 PNJs (ids reservados 101–104, latch único,
  sinal `penalidade_topo:<ilha>` no feed). Capturar a ilha desativa os
  extras. Solo permanece com 4 guardas, inalterado.
- Primeiro item da Fase 5 (elenco/penalidades) entregue depois que a
  condição de vitória passou a funcionar; nenhuma ação nova no contrato.

## Rastreabilidade

- FR-081-1..4, T001–T007 (`specs/081-penalidade-topo/tasks.md`).
- Assess com `go`: `.specify/assessments/penalidade-topo/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; o campo `penalidade_ativa` sai do estado e
do hash, e os guardas extras deixam de existir — sem migração de dados.
