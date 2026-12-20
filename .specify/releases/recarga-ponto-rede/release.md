# Release R7 — recarga-ponto-rede

**SemVer:** PATCH no changelog local (bancada de teste). O workspace permanece `0.1.0`.

**Data:** 2026-12-20

## Changelog

- `ServidorRede::ponto_coleta(id)`: leitura somente-leitura de `(ciclos_restantes, recarga_ticks)`.
- Teste `ponto_esgota_e_recusa_durante_recarga` (520 ticks): 3 ciclos esgotam o estoque, a recarga fica ativa e a coleta durante a recarga não credita; sem divergência.

## Rastreabilidade

- FR-110-001..005, T001–T002. Sem bug associado. R6: sem issues.

## Rollback

Reverter o commit: accessor e teste somem. Nenhum dado ou migração.

## Limitação registrada

A duração exata de 20 s da recarga é provada pelo teste do `sim`; a rede cobre o esgotamento e a recusa. O desenho inicial que esperava a recarga inteira falhou no CI por lag do espelho em partidas longas e foi reduzido (ver `converge.md`).
