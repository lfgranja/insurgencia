# Validate (R4) - peer-id-dinamico (141)

**Status**: aprovado - **Data**: 2026-12-24

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-141-001 | `ClienteRede::id()` em `rede.rs` | [EV] compilação + revisão |
| FR-141-002 | teste `espectador_compartilhado_espelha_em_thread` | [EV] asserta id=1 |
| FR-141-003 | `PeerLocal` + `sincronizar_rede` | [EV] compilação + revisão |
| FR-141-004 | `grep PEER_ID` restante só `PEER_ID_PADRAO`; testes `sincronia_conectada_usa_o_peer_do_link_e_solo_rotaciona`, `presenca_conectada_conta_peers_2_e_3_e_solo_exclui_scaffolds`, `rotulo_da_moldura_marca_voce_no_peer_local`; revisão ACR r2 | [EV] testes verdes (6 passed no bin) |
| FR-141-005 | modo solo default 1 | [EV] testes do workspace |
| SC-141-002 | `./verify.sh` | [EV] ALL STAGES OK (441 passed, 1 skipped) |
| SC-141-003 | CI do ALVO no PR | [NV] até o CI do head exato (evidência no PR) |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`).
