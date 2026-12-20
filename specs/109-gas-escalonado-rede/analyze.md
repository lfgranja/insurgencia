# Analyze: 109-gas-escalonado-rede

**Fase**: analyze (read-only) · **Data**: 2026-12-20

| Requisito | Plano | Task | Status |
|---|---|---|---|
| FR-109-001 accessor | Design | T001 | coberto |
| FR-109-002 sem captura | Design | T002 | coberto |
| FR-109-003 gás | Design | T002 | coberto |
| FR-109-004 convergência, sem sim | Design | T002, T003 | coberto |
| FR-109-005 sem protocolo | Design | T001 | coberto |

## Riscos

- **R-1**: o tick exato da expiração da janela varia com o lag; 5/10/200 dá folga (expira ~160, memória até ~310).
- **R-2**: o terceiro sinalizador também recebe gás (inserido antes do apply) - a asserção usa os três.
- **R-3**: nenhum código de produção do `sim` muda.

## Constituição

PASS.
