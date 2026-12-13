# Release R7 — espalhar-rumores

**SemVer:** MINOR no changelog local. A versão do workspace permanece
`0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-13

## Changelog

- Agitador E (Espalhar Rumores, GDD §10.4) implementado: ação instantânea
  de área (custo 30, alcance 10m, raio 5m, recarga 16s) que confunde PNJs
  ativos por 4s — elite por 2s via campo novo — fazendo-os atacar uns aos
  outros; jogadores são imunes por construção. `sim` (token 20, validação
  tipada, hash), cliente (tecla `Z`, 7º slot) e servidor (validação pela
  lista única, diff zero no binário).
- Fecha a fatia nº2 do diagnóstico do ciclo 082 (Fase 5 econômica).

## Rastreabilidade

- FR-084-1..5, T001–T009 (`specs/084-espalhar-rumores/tasks.md`).
- Assess com `go`: `.specify/assessments/espalhar-rumores/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; o token sai da whitelist, os campos novos
somem do hash (goldens voltam) e a fileira volta a 6 slots. Sem migração
de dados (estado só em memória/hash).
