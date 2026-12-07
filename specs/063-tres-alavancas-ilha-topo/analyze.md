# Analyze (READ-ONLY) — 063-tres-alavancas-ilha-topo

**Data**: 2026-12-07 · **Âncora**: `origin/dev = ca06491` · Nenhum artefato de implementação foi
alterado nesta fase.

## Consistência spec ↔ plan ↔ tasks

| Verificação | Resultado |
|---|---|
| Todo FR tem task | PASS — FR-001..FR-008 cobertos por T001..T009 (FR-008 é ausência de mudança, verificada em T010). |
| Toda task tem FR | PASS — nenhuma task órfã. |
| SC observáveis | PASS — SC-001..SC-005 têm comando/teste explícito. |
| Fora de escopo respeitado | PASS — nenhuma task toca Cargo, `PROTOCOL_VERSION`, CI, GDD ou rede. |

## Divergências detectadas e corrigidas na fonte

1. `fase_controle_ilhas` limparia a captura no tick seguinte. Corrigido no plan/tasks com T006
   (conjunto `capturadas` antes do destructuring) e coberto pelo teste de 5 ticks.
2. O teste existente `desbloqueio_q_w_e_r` validava `sinalizar_alavanca` sem alavanca e passaria a
   falhar. Corrigido na fonte de teste (T010) semeando três alavancas, sem afrouxar a asserção.

## Riscos residuais

- Nenhuma UI real observada: a HUD e a tecla `L` são verificadas por inspeção e compilação, não por
  captura. Registrado como `[NV]` na validação.
