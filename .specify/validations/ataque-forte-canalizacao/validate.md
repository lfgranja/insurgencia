# Validate (R4) - ataque-forte-canalizacao (140)

**Status**: aprovado - **Data**: 2026-12-24

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-140-001 | `ataque_forte_canaliza_recarrega_e_cancela_ao_mover` (dano só no 36.º tick) | [EV] teste verde |
| FR-140-002 | `ataque_custa_30_e_causa_10_dano` + teste novo (dano/combate/recarga 180) | [EV] testes verdes |
| FR-140-003 | validação com `AtaqueForteEmRecarga` no teste novo | [EV] |
| FR-140-004 | cancelamento por `mover` e alvo inválido | [EV] |
| FR-140-005 | campos em `serializar_jogadores`; suíte `sim` | [EV] 286 passed |
| SC-140-002 | `./verify.sh` | [EV] local ALL STAGES OK |
| SC-140-003 | CI do ALVO no head do PR | [EV] observado no PR |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`).
