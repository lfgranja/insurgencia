# Plan (140) — ataque_forte: canalização e recarga

## Abordagem

1. Constantes `TICKS_CANALIZACAO_ATAQUE_FORTE = 36` e `RECARGA_ATAQUE_FORTE_TICKS = 180` em `crates/sim/src/lib.rs` (`[HIPÓTESE]`/GDD §16.3/§16.4).
2. Campos `ataque_forte_ticks`, `ataque_forte_alvo`, `ataque_forte_recarga_ticks` em `Jogador`; inicialização em `adicionar_jogador`; serialização em `serializar_jogadores`.
3. `CodigoRecusa::AtaqueForteEmRecarga` e checagem em `validar_ataque_forte`.
4. `avancar_ataques_fortes`: decrementa recarga de todos e avança canalizações; conclui com dano/combate/recarga; cancela alvo inválido; chamado em `avancar_tick` antes de `fase_skills`.
5. `aplicar_ataque` passa a iniciar a canalização (debita Fôlego, quebra Fuga, entra em combate, grava alvo/ticks).
6. `mover` cancela a canalização.
7. Testes: atualizar os existentes que assumiam dano imediato e adicionar `ataque_forte_canaliza_recarrega_e_cancela_ao_mover`.

## Arquivos

- `crates/sim/src/lib.rs`
- `crates/sim/tests/simulacao.rs`

## Riscos

- Hash muda para todos os mundos (campo novo na serialização) — aceito: testes comparam hashes relativos e o CLI calcula `Mundo::new().hash_estado()` em tempo de execução.
- Regeneração de Fôlego durante a canalização: marcado combate no início para reduzir a taxa (período 6), alinhado ao estado de combate.
