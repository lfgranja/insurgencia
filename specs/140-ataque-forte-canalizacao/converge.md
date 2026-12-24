# Converge (140) - append-only

- FR-140-001 → `aplicar_ataque` inicia canalização; `avancar_ataques_fortes` avança até 36 ticks; teste `ataque_forte_canaliza_recarrega_e_cancela_ao_mover` (verde).
- FR-140-002 → conclusão aplica `DANO_ATAQUE`, marca combate e liga `RECARGA_ATAQUE_FORTE_TICKS`; testes `ataque_custa_30_e_causa_10_dano` e `ataque_forte_canaliza_recarrega_e_cancela_ao_mover` (verde).
- FR-140-003 → `validar_ataque_forte` retorna `CodigoRecusa::AtaqueForteEmRecarga`; asserção no teste novo (verde).
- FR-140-004 → `mover` limpa `ataque_forte_ticks`/`ataque_forte_alvo`; alvo inválido cancela em `avancar_ataques_fortes`; asserção no teste novo (verde).
- FR-140-005 → três campos adicionados a `serializar_jogadores`; hash relativo validado pela suíte `sim`.
- Correção ACR rodada 1: dano no atacante, morte do atacante/alvo, alvo fora de alcance e partida encerrada cancelam a canalização; `ataque_forte_cancela_por_dano_morte_do_alvo_e_atacante_morto` e `ataque_forte_hash_cobre_campos` (verdes, 288 passed); mídia sem U+2192 (`->`).
