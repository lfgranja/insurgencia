# Release R7 — limite-passos-espelho

**SemVer:** PATCH no changelog local (bancada de teste). O workspace permanece `0.1.0`.

**Data:** 2026-12-20

## Changelog

- `limite_passos` do cliente de teste passa a ser derivado de `ticks_alvo` (20.000 + 100/tick, saturando), em vez do teto fixo de 20.000 que truncava partidas acima de ~20 s sem divergência nem erro.
- Teste `recarga_completa_permite_quarto_ciclo` (1300 ticks): 3 ciclos, recarga de 20 s e 4º ciclo creditado (`materiais >= 20`).

## Rastreabilidade

- FR-112-001..004, T001–T002. Causa raiz provada por sonda no assess `limite-passos-espelho`. R6: sem issues.

## Rollback

Reverter o commit: o limite volta ao fixo e o teste longo some. Nenhum dado ou migração.
