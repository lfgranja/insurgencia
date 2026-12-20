# Release R7 — mundo-semeado-rede

**SemVer:** PATCH no changelog local (bancada de teste). O workspace permanece `0.1.0`.

**Data:** 2026-12-20

## Changelog

- `ServidorRede::semear()` e `ClienteRede::semear()`: semeiam o mundo do protótipo (`sim::semear_espelho_local`) antes do primeiro tick.
- `ServidorRede::progresso_alavancas()`: leitura do progresso das sequências por ilha.
- Teste `mundo_semeado_captura_forjada_nao_avanca`: com ilhas reais, a captura forjada não captura nem avança, e o espelho converge.

## Rastreabilidade

- FR-104-001..005, T001–T003. Sem bug associado. R6: sem issues.

## Rollback

Reverter o commit: métodos e teste somem; a fatia volta ao mundo vazio. Nenhum dado ou migração.
