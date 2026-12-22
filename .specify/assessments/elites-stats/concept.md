# Concept: stats de elite (133)

## Opções

- **A - Multiplicadores constantes no uso** (recomendada): `PV_PNJ_ELITE = 2x` no seed e `MULTIPLICADOR_DANO_ELITE = 2` no ataque, sem campo novo no `Pnj` (hash inalterado).
- **B - Campos novos por PNJ** (pv_max, dano): muda a serialização do hash e todos os goldens.
- **C - Tabela de níveis por PNJ**: complexa demais para o protótipo.

## Recomendação

A: menor blast radius, determinística, testável (PV e dano comparados entre mundos).
