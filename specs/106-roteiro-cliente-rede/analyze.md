# Analyze: 106-roteiro-cliente-rede

**Fase**: analyze (read-only) · **Data**: 2026-12-20

| Requisito | Plano | Task | Status |
|---|---|---|---|
| FR-106-001 roteiro opcional | Design | T001, T003 | coberto |
| FR-106-002 sem mover padrão | Design | T002 | coberto |
| FR-106-003 coleta legitima | Design | T004 | coberto |
| FR-106-004 Materiais | Design | T004 | coberto |
| FR-106-005 convergência | Design | T004, T005 | coberto |

## Riscos

- **R-1**: atraso de rede faria o validador de `mover` (≤ 1,0 m) recusar um waypoint; espaçamento de 10 ticks mitiga, e uma recusa apareceria no teste.
- **R-2**: a coleta só credita se o jogador permanecer no ponto; o roteiro termina no `coletar_ponto`.
- **R-3**: testes existentes não mudam (roteiro é opt-in; mover padrão preservado com roteiro vazio).

## Constituição

PASS - sem regra nova, sem alteração no `sim`.
