# Release R7 — aceite-captura-forjada

**SemVer:** PATCH no changelog local (extensão de teste e de API de bancada). A versão do workspace permanece `0.1.0`; nenhum `Cargo.toml` é bumpado neste ciclo.

**Data:** 2026-12-20

## Changelog

- `ClienteRede::novo_com_acao_forjada(servidor, ticks, acao, destino)`: forja uma ação real configurável antes do primeiro comando; `novo(..., forjado: bool)` mantém a forja histórica `nao_existe`.
- `ServidorRede::ilhas_capturadas()`: leitura somente-leitura das ilhas de alavanca capturadas no mundo autoritativo.
- Teste `captura_forjada_recusada_e_ilha_neutra`: aceite do critério GDD §16.4 (cliente modificado pede captura sem pré-condição → recusa estável; ilha neutra; clientes convergem).

## Rastreabilidade

- FR-103-001..005, T001–T003 (`specs/103-aceite-captura-forjada/tasks.md`).
- Critério literal do GDD §16.4. Sem bug associado. R6: sem issues.

## Rollback

Reverter o commit: o construtor, o accessor e o teste somem; `novo` e o comportamento histórico permanecem. Nenhum dado ou migração.

## Limitação registrada (ACR do PR 210)

O mundo da fatia de rede é `Mundo::new()` sem ilhas semeadas e o snapshot não transporta estado de ilha; a neutralidade da ilha é uma guarda estrutural, não a prova completa do critério. O restante do critério (recusa estável e não replicação da ação real forjada) está provado.
