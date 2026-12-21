# Analyze: 119-cliente-rede

**Fase:** analyze (read-only) · **Data:** 2026-12-20

| Requisito | Plano | Task | Status |
|---|---|---|---|
| FR-119-001 `--servidor` | Design | T002 | coberto |
| FR-119-002 iniciar espectador + gate | Design | T002, T003 | coberto |
| FR-119-003 aplicar espelho | Design | T003 | coberto |
| FR-119-004 solo idêntico | Design | T002 | coberto (default None) |
| FR-119-005 sem regra/campo | Design | T001, T003 | coberto |

## Riscos

- **R-1**: o espelho é clonado por frame (118); aceitável no protótipo.
- **R-2**: a entrada local continua enfileirando comandos no mundo local, que é substituído a cada frame - inócua e desabilitada de fato; a fase 3 define a entrada própria.
- **R-3**: sem captura visual, o aceite visual é [NV]; o smoke prova apenas ausência de panic.

## Constituição

PASS.
