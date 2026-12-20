# Release R7 — roteiro-cliente-rede

**SemVer:** PATCH no changelog local (bancada de teste). O workspace permanece `0.1.0`.

**Data:** 2026-12-20

## Changelog

- `PassoRoteiro { tick, acao, destino }` e `ClienteRede::novo_com_roteiro`: o cliente de teste segue um roteiro determinístico; com roteiro, o mover padrão é desativado.
- Teste `coleta_legitima_por_roteiro_credita_materiais`: rota de 6 waypoints até o ponto, coleta legítima e crédito de Materiais ao coletor (≥ 5), com o outro peer em 0 e convergência.

## Rastreabilidade

- FR-106-001..005, T001–T004. Sem bug associado. R6: sem issues.

## Rollback

Reverter o commit: roteiro e teste somem; o mover padrão permanece. Nenhum dado ou migração.
