# Release R7 — gas-escalonado-rede

**SemVer:** PATCH no changelog local (bancada de teste). O workspace permanece `0.1.0`.

**Data:** 2026-12-20

## Changelog

- `ServidorRede::vida(peer_id)`: leitura somente-leitura da vida no mundo autoritativo.
- Teste `entrada_pingada_aplica_gas_na_rede` (320 ticks): 2 sinalizações cedo, janela expira, terceira sinalização aplica gás; sem captura e com convergência.

## Rastreabilidade

- FR-109-001..005, T001–T002. Sem bug associado. R6: sem issues.

## Rollback

Reverter o commit: accessor e teste somem. Nenhum dado ou migração.
