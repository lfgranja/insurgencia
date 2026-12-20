# Release R7 — captura-topo-rede

**SemVer:** PATCH no changelog local (teste de aceite). O workspace permanece `0.1.0`.

**Data:** 2026-12-20

## Changelog

- Teste `captura_legitima_da_ilha_topo_pela_rede`: roteiro de 7 waypoints e 3 `sinalizar_alavanca` na ordem 1→2→3; a Ilha Topo é capturada pelo servidor autoritativo, com progresso 3 e convergência dos clientes.
- Nenhuma mudança em código de produção.

## Rastreabilidade

- FR-107-001..005, T001. Sem bug associado. R6: sem issues.

## Rollback

Reverter o commit: o teste some. Nenhum dado ou migração.
