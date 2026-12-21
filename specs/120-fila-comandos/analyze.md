# Analyze: 120-fila-comandos

**Fase:** analyze (read-only) · **Data:** 2026-12-21

| Requisito | Plano | Task | Status |
|---|---|---|---|
| FR-120-001 FilaComandos | Design | T001 | coberto |
| FR-120-002 consumo | Design | T002 | coberto |
| FR-120-003 sem mover padrão | Design | T002 | coberto |
| FR-120-004 teste discriminante | Design | T003 | coberto |
| FR-120-005 sem regra/campo | Design | T001 | coberto |

## Riscos

- **R-1**: empréstimo de `estado.fila` no `if let` conflitaria com mutações no corpo; o comando é retirado antes num `let da_fila = ...`.
- **R-2**: o mover padrão deve ficar desativado quando a fila existe (mesmo vazia), senão a posição final não discrimina.
- **R-3**: nenhum código do `sim` muda.

## Constituição

PASS.
