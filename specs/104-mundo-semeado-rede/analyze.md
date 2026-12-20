# Analyze: 104-mundo-semeado-rede

**Fase**: analyze (read-only) · **Data**: 2026-12-20

| Requisito | Plano | Task | Status |
|---|---|---|---|
| FR-104-001 semear opt-in | Design | T001 | coberto |
| FR-104-002 convergência | Design | T003, T004 | coberto |
| FR-104-003 progresso | Design | T002 | coberto |
| FR-104-004 sem protocolo | Design | T001 | coberto |
| FR-104-005 sem regressão | Design | T004 | coberto |

## Riscos

- **R-1**: a semeadura ocorre após a construção do app e antes do primeiro `passo()`; o update inicial do servidor só registra sistemas (nenhum tick ocorre), então o estado é mutado uma única vez na thread chamadora. Asserido pela convergência no teste.
- **R-2**: dinâmica do Súdito semeado pode divergir se o espelho não a replicar; é exatamente o que o teste de convergência detecta. Fallback: opção B (snapshot de estado de ilha) escalada.
- **R-3**: nenhum teste existente muda (semeadura opt-in).

## Constituição

PASS - sem regra canônica nova, sem mudança no `sim`.
