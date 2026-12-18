# Plan — 099 Rotas Comerciais

**Base**: `origin/dev` `43c6302`; worktree `.specify/queue/worktrees/ciclo-099`.
**Regra canônica**: GDD §10.7 (W) e §11.
**Constituição**: v1.2.2 aplicada; R1 = `decision.md` `go`; R3 = 0; R6 N/A (BF-007).

## Superfície de código

- `crates/sim/src/lib.rs`: constantes; token em `ACOES_PERMITIDAS`; nível 2 e bloqueio por silêncio; campos novos em `Jogador`/`Mundo`; struct `Rota`; `iniciar_rota`; `avancar_rotas`; crédito no `mover`; serialização do hash.
- `crates/sim/tests/simulacao.rs`: cenários de aceitação e recusa.
- Sem mudança em `servidor` (herda `ACOES_PERMITIDAS` e `acao_exige_destino`) e em `cliente` (declarado fora).

## Contrato

- Token `rotas_comerciais`; destino obrigatório (`acao_exige_destino` default `true`); nível 2; bloqueada por silêncio.
- Validação: destino a ≤12 m; Fôlego ≥35; recarga zerada.
- Canalização: 60 ticks; débito de 35 de Fôlego e recarga de 750 ticks no início; cancela por dano ou `mover`.
- Conclusão: `Rota { id, dono, equipe, inicio, fim, ticks_restantes: 600, travessias: 0 }`.
- Travessia: cruzamento de segmentos no `mover`; aliado do dono; +10 de Ouro; máximo 8 por rota.
- Expiração: 1 tick por tick do mundo.
- Hash: campos `rota_ticks`, `rota_destino`, `rota_recarga_ticks` e a coleção de rotas.

## Testes (T-)

- T-1 `rotas_comerciais_esta_na_whitelist_e_exige_destino`
- T-2 `rotas_canaliza_60_ticks_e_cria_passagem_de_600_ticks`
- T-3 `rotas_recusa_sem_folego_fora_de_alcance_e_sem_destino`
- T-4 `rotas_em_recarga_e_recusada_ate_o_fim`
- T-5 `rotas_dano_durante_canalizacao_cancela_sem_devolver_folego`
- T-6 `rotas_mover_durante_canalizacao_cancela`
- T-7 `rotas_travessia_aliada_credita_10_de_ouro_nas_duas_direcoes`
- T-8 `rotas_limite_de_oito_travessias`
- T-9 `rotas_inimigo_nao_credita`
- T-10 `rotas_expira_apos_a_duracao` (vida completa, 599→1→0)
- T-11 `hash_estado_cobre_rotas` (campos do jogador e da rota)
- T-12 `rotas_exige_nivel_2`
- T-13 `rotas_silenciado_e_recusado_e_cancela_canalizacao`
- T-14 `rotas_recusa_com_partida_encerrada`

## Riscos

- "Entre ilhas" é interpretação de protótipo (`[HIPÓTESE]`): registrada na spec e no research; o critério canônico preservado é o efeito (passagem, travessia, Ouro, cancelamento).
- O crédito no `mover` precisa ocorrer uma única vez por rota por comando; a checagem é feita no ponto único de mudança de posição.
- `segmentos_se_cruzam` exige cruzamento próprio (não conta tocar extremos); documentado nos testes.

## Fora de mudança

- GDD, contrato de protocolo (`contratos`), cliente, servidor, `Cargo.lock`.
