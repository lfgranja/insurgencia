# Release R7 — aceite-duas-partidas

**SemVer:** sem mudança de API (teste). O workspace permanece `0.1.0`.

**Data:** 2026-12-21

## Changelog

- Teste `aceite_duas_partidas_consecutivas` (`#[ignore]`): duas partidas de vitória em sequência, a segunda com cliente modificado; ambas vitoriosas e sem divergência.
- `roteiro_vitoria()` extraído e compartilhado com o teste de vitória.

## Rastreabilidade

- FR-124-001..005, T001–T002. GDD §16.6. R6: não executada (ratificada, mas não executável sem adaptador).

## Rollback

Reverter o commit: o helper volta ao teste de vitória e o aceite some.

## Limitação

O teste não roda no CI padrão (custo); é executado sob demanda com o comando documentado e registrado em evidence.
