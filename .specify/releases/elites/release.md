# Release R7 - elites

**SemVer:** MINOR (API pública nova em `sim` e composição de fábrica no espelho). Pacotes permanecem `0.1.0`.

**Data:** 2026-12-22

## Changelog

- `sim`: `Mundo::adicionar_pnj_elite(id, posicao)`.
- `cliente`: exatamente 1 dos 4 guardas de boot é defensor de elite (`elite_inicial`).

## Rastreabilidade

- FR-130-001..005, T001-T005. R6: não executada (ratificada, não executável sem adaptador).

## Rollback

Reverter o commit: a composição volta a ser toda de guardas comuns.

## Comunicação

- Nota no PR do ciclo.
