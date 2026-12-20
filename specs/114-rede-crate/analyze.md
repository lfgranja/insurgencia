# Analyze: 114-rede-crate

**Fase**: analyze (read-only) · **Data**: 2026-12-20

| Requisito | Plano | Task | Status |
|---|---|---|---|
| FR-114-001 crate novo | Design | T001 | coberto |
| FR-114-002 reexport | Design | T002 | coberto |
| FR-114-003 sem regra/campo | Design | T001, T002 | coberto |
| FR-114-004 Cargo.lock | Design | T003 | coberto |
| FR-114-005 gate | Design | T004 | coberto |

## Riscos

- **R-1**: caminhos `crate::protocolo` quebrariam sem a reexportação; coberto por ela.
- **R-2**: `--locked` falharia com `Cargo.lock` velho; atualizado antes do gate.
- **R-3**: nenhum comportamento do jogo muda.

## Constituição

PASS.
