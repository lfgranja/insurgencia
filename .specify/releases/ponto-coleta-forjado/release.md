# Release R7 — ponto-coleta-forjado

**SemVer:** PATCH no changelog local (bancada de teste). O workspace permanece `0.1.0`.

**Data:** 2026-12-20

## Changelog

- `ServidorRede::materiais(peer_id)`: leitura somente-leitura dos Materiais no mundo autoritativo.
- Teste `ponto_coleta_forjado_recusado_sem_credito` (120 ticks): coleta forjada no ponto a partir do spawn é recusada (`DestinoInvalido`) e nenhum Material é creditado.

## Rastreabilidade

- FR-105-001..005, T001–T002. Sem bug associado. R6: sem issues.

## Rollback

Reverter o commit: accessor e teste somem. Nenhum dado ou migração.
