# Analyze: 105-ponto-coleta-forjado

**Fase**: analyze (read-only) · **Data**: 2026-12-20

| Requisito | Plano | Task | Status |
|---|---|---|---|
| FR-105-001 accessor | Design | T001 | coberto |
| FR-105-002 recusa sem consumo | Design | T002 | coberto |
| FR-105-003 zero crédito | Design | T002 | coberto |
| FR-105-004 convergência | Design | T002, T003 | coberto |
| FR-105-005 sem protocolo | Design | T001 | coberto |

## Riscos

- **R-1**: se o ponto estivesse ao alcance do spawn, a coleta seria legítima; distância 5,66 m > 1,0 m elimina o caso.
- **R-2**: crédito a cada 90 ticks; com 120 ticks um aceite teria creditado, então a asserção não é vazia.
- **R-3**: nenhum teste existente muda.

## Constituição

PASS - sem regra nova, sem alteração no `sim`.
