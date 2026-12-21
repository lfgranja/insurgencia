# Release R7 — vitoria-rede

**SemVer:** MINOR no changelog local deste release (novo accessor público); não há arquivo de changelog versionado. As versões dos pacotes permanecem `0.1.0`.

**Data:** 2026-12-20

## Changelog

- `ServidorRede::vitoria()`: leitura do resultado autoritativo.
- Teste `vitoria_completa_na_rede` (3900 ticks): os 3 Nós são canalizados em sequência e o pulso final declara a vitória (Resistência 0).

## Rastreabilidade

- FR-117-001..005, T001–T002. Sem bug associado. R6: não executada (ratificada, mas não executável sem adaptador).

## Rollback

Reverter o commit: accessor e teste somem. Nenhum dado ou migração.

## Limitação

O aceite formal dos 18 critérios em duas partidas consecutivas (GDD §16.6) segue aberto; este teste prova o caminho de vitória na rede, uma vez.
