# Validate (R4) - escambo-monopolio-hud (145)

**Status**: aprovado - **Data**: 2026-12-26

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-145-001 | tecla `6` agenda `escambo_materiais` com destino no ponto de coleta | `[EV]` teste `solicitar_escambo_materiais` + `ValidacaoComandos` OK no sim |
| FR-145-002 | tecla `7` agenda `escambo_suprimentos` com destino no ponto de coleta | `[EV]` teste `solicitar_escambo_suprimentos` + `ValidacaoComandos` OK no sim |
| FR-145-003 | tecla `8` agenda `monopolio_local` com nível ≥ 3 e ponto livre | `[EV]` `atualizado_invalido_monopolio` + `ValidacaoComandos` OK no sim |
| FR-145-004 | `seq`/`request_id` monotônicos, recusa não avança | `[EV]` contrato idêntico a `solicitar_sabotagem_estrutural`; testes de recusa |
| FR-145-005 | `acao_exige_destino` respeitado (servidor exige `[x y]`) | `[EV]` ações não entram na exception list de `acao_exige_destino` |
| SC-145-001 | `./verify.sh` | `[EV]` ALL STAGES OK (461 passed, 1 skipped) |
| SC-145-002 | 6 gates Python | `[EV]` 6/6 PASS (após complementar assessment/validate/release) |
| SC-145-003 | CI do ALVO | `[NV]` até CI do PR |
| SC-145-004 | URLs raw das mídias/capturas | `[NV]` até push do PR |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`).
