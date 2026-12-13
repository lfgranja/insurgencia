# Release R7 — greve-geral

**SemVer:** MINOR no changelog local. A versão do workspace permanece
`0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-13

## Changelog

- Agitador R (Greve Geral, GDD §10.4) implementado, completando o kit do
  Agitador: ultimate instantânea (custo 45, alcance 25m, recarga 120s,
  nível 6, bloqueada por silêncio) que deixa PNJs e armadilhas
  inoperantes por 6s (cadências/armes/durações/gatilhos congelados) e
  revela o conjurador no minimapa por 8s, com sinal no feed. Efeito
  global declarado (protótipo sem `ilha_id`); Ilha Central intocada por
  construção. Cliente: tecla `U` + 8º slot (fileira 680px); minimapa
  esconde remoto invisível não revelado.

## Rastreabilidade

- FR-086-1..5, T001–T009 (`specs/086-greve-geral/tasks.md`).
- Assess com `go`: `.specify/assessments/greve-geral/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; o token sai da whitelist, os campos somem
do hash (goldens voltam), o minimapa volta a mostrar remotos sempre e a
fileira volta a 7 slots. Sem migração de dados.
