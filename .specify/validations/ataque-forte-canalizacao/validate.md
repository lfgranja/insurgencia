# Validate (R4) - ataque-forte-canalizacao (140)

**Status**: aprovado - **Data**: 2026-12-24

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-140-001 | `ataque_forte_canaliza_recarrega_e_cancela_ao_mover` (dano só no 36.º tick) | [EV] teste verde |
| FR-140-002 | `ataque_custa_30_e_causa_10_dano` + teste novo (dano/combate/recarga 180) | [EV] testes verdes |
| FR-140-003 | validação com `AtaqueForteEmRecarga` no teste novo | [EV] |
| FR-140-004 | cancelamento por `mover`, dano, morte, alvo inválido/fora de alcance; atacante morto recusado | [EV] `ataque_forte_cancela_por_dano_morte_do_alvo_e_atacante_morto` verde |
| FR-140-005 | `ataque_forte_hash_cobre_campos` + suíte `sim` | [EV] 288 passed |
| SC-140-002 | `./verify.sh` | [EV] local ALL STAGES OK |
| SC-140-003 | CI do ALVO no head do PR | [EV] observado no PR |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`).
