# Analyze: 121-entrada-rede

**Fase:** analyze (read-only) · **Data:** 2026-12-21

| Requisito | Plano | Task | Status |
|---|---|---|---|
| FR-121-001 variante | Design | T001 | coberto |
| FR-121-002 enfileirar | Design | T003 | coberto |
| FR-121-003 throttle 0,5 m | Design | T003 | coberto |
| FR-121-004 solo idêntico | Design | T003 | coberto |
| FR-121-005 sem regra/campo | Design | T001, T003 | coberto |

## Riscos

- **R-1**: o destino validado localmente pode ficar > 1,0 m do servidor se o espelho atrasar; passo de 0,5 m dá folga.
- **R-2**: `local.intencao` acumula em pixels mesmo sem envio; o throttle usa metros - unidades separadas documentadas.
- **R-3**: nenhum código do `sim` muda; o visual é [NV].

## Constituição

PASS.
