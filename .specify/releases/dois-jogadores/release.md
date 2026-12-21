# Release R7 — dois-jogadores

**SemVer:** sem mudança de API (teste). O workspace permanece `0.1.0`.

**Data:** 2026-12-21

## Changelog

- Teste `dois_jogadores_agem_na_rede`: dois clientes ativos com rotas distintas; o servidor aplica cada comando ao próprio peer e ambos convergem.

## Rastreabilidade

- FR-123-001..004, T001. Sem bug associado. R6: não executada (ratificada, mas não executável sem adaptador).

## Rollback

Reverter o commit: o teste some. Nenhum dado ou migração.
