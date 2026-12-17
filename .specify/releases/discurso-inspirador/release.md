# Release R7 — discurso-inspirador

**SemVer:** MINOR no changelog local. A versão do workspace permanece
`0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-17

## Changelog

- Intelectual Q (Discurso Inspirador, GDD §10.2) implementado: ação
  pessoal sem destino (custo 25, recarga 8 s, nível 1) que atribui moral
  de 4 s ao conjurador, aos aliados da mesma equipe e aos Súditos a ≤8 m.
  Moral amplia o limite de `mover` em 20% (compõe com lentidão) e faz
  Súditos panfletarem (propaganda +1/tick; adaptação declarada do GDD).
  Sem o bônus de velocidade de ataque (inexistente no protótipo). Cliente:
  tecla `3` + 13º slot `3 Discurso` (fileira 1100px no normal; compacto
  recalibrado a 56/4) + rótulo no feed.

## Rastreabilidade

- FR-092-1..6, T001–T009 (`specs/092-discurso-inspirador/tasks.md`).
- Assess com `go`: `.specify/assessments/discurso-inspirador/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; o token sai da whitelist, `moral_ticks`
(jogador e Súdito) e `discurso_recarga_ticks` somem do hash (goldens
voltam), o multiplicador sai da validação de `mover`, a propaganda extra
some e a fileira volta a 12 slots/1016px. Sem migração de dados.
