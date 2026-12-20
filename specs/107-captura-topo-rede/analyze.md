# Analyze: 107-captura-topo-rede

**Fase**: analyze (read-only) · **Data**: 2026-12-20

| Requisito | Plano | Task | Status |
|---|---|---|---|
| FR-107-001 rota e sinais | Design | T001 | coberto |
| FR-107-002 ilha capturada | Design | T001 | coberto |
| FR-107-003 progresso 3 | Design | T001 | coberto |
| FR-107-004 convergência, sem produção | Design | T001, T002 | coberto |
| FR-107-005 janelas | Design | T001 | coberto (sinais espaçados ≤ 35 ticks) |

## Riscos

- **R-1**: um waypoint pode cair > 1,0 m se o tick do espelho disparar antes de o anterior ser aplicado; espaçamento de 10 ticks mitiga e o teste ficaria vermelho.
- **R-2**: a alavanca mais próxima em cada parada precisa ser inequívoca; distâncias calculadas das constantes públicas.
- **R-3**: nenhum código de produção muda.

## Constituição

PASS - sem regra nova, sem alteração no `sim`.
