# Release R7 — recarga-ponto-rede

**SemVer:** PATCH no changelog local (teste de aceite). O workspace permanece `0.1.0`.

**Data:** 2026-12-20

## Changelog

- Teste `ponto_esgota_recarrega_e_volta_a_creditar` (1200 ticks): 3 ciclos iniciais (15), recarga de 20 s e 4o ciclo → Materiais ≥ 20, provando a recarga. Nenhum código de produção muda.

## Rastreabilidade

- FR-110-001..005, T001. Sem bug associado. R6: sem issues.

## Rollback

Reverter o commit: o teste some. Nenhum dado ou migração.
