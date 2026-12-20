# Release R7 — sincronia-rede

**SemVer:** PATCH no changelog local (bancada de teste). O workspace permanece `0.1.0`.

**Data:** 2026-12-20

## Changelog

- `ServidorRede::sincronias_iniciadas()`: leitura somente-leitura do contador da Ilha Meio.
- Testes `sincronia_exige_peers_distintos` (3 peers → 1) e `um_unico_peer_nao_inicia_sincronia` (1 peer, 2 sinalizações → 0).

## Rastreabilidade

- FR-108-001..005, T001–T003. Sem bug associado. R6: sem issues.

## Rollback

Reverter o commit: accessor e testes somem. Nenhum dado ou migração.
