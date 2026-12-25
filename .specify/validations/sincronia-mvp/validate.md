# Validate (R4) - sincronia-mvp (144)

**Status**: aprovado - **Data**: 2026-12-25

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-144-001 | `SINALIZADORES_SINCRONIA = 2` + condição no sim | `[EV]` diff + 291 testes do sim PASS |
| FR-144-002 | docs do sim citam §16.3/§16.4 e produção=3 | `[EV]` revisão do diff |
| FR-144-003 | testes do sim adaptados/novos | `[EV]` 291 passed (`dois_sinais...`, `peer_repetido...`, `segundo_sinal_espacado...`, `terceiro_peer_apos_inicio...`, `jogador_silenciado...`) |
| FR-144-004 | testes de rede (2 peers, 3º, pingada) | `[EV]` 3/3 PASS (`dois_peers_distintos_iniciam_sincronia`, `terceiro_peer_nao_inicia_segunda_sincronia`, `entrada_pingada_aplica_gas_na_rede`) + suíte 452 |
| FR-144-005 | HUD/medidor/pips/rodízio solo usam a constante; P3 removido | `[EV]` testes 452 + capturas reais `SINCRONIA 3/3`→`2/2` |
| FR-144-006 | capturas headless + mídia + gates | `[EV]` `docs/evidencias/ciclo-144-sincronia-mvp/{hud-antes,hud-depois}.png` (1400×900, sha256 registrados) + `docs/media/sincronia-mvp/` |
| SC-144-001 | `./verify.sh` | `[EV]` ALL STAGES OK (452 passed, 1 skipped) |
| SC-144-002 | 6 gates Python | `[EV]` 6/6 PASS |
| SC-144-003 | CI do ALVO | `[NV]` até CI do PR |
| SC-144-004 | URLs raw das mídias/capturas | `[EV]` local; `[NV]` raw HTTP até push |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`).
