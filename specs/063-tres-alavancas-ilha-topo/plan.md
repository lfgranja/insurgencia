# Plan — 063-tres-alavancas-ilha-topo

**Data**: 2026-12-07 · **Âncora**: `origin/dev = ca06491` · **Branch**: `feature/063-tres-alavancas-ilha-topo`.

## Abordagem

Implementação aditiva em quatro pontos, sem dependência nova:

1. **Estado** (`crates/sim/src/lib.rs`): `Alavanca`, `DesafioAlavanca`, campos em `Mundo`,
   `adicionar_alavanca`, `alavanca_mais_proxima`, `avancar_desafios_alavanca`,
   `aplicar_sinalizar_alavanca`.
2. **Contrato de validação**: `CodigoRecusa::AlavancaForaDeAlcance` e o ramo de
   `sinalizar_alavanca` em `ValidacaoComandos::validar`.
3. **Integração**: ramo em `fase_skills`, chamada de `avancar_desafios_alavanca` em `avancar_tick`,
   preservação de ilha capturada em `fase_controle_ilhas`, serialização no hash.
4. **Consumidor**: `POSICOES_ALAVANCAS_LOCAIS` em `semear_espelho_local`; `solicitar_sinalizar_alavanca`
   (tecla `L`) e linha `Alavancas` na HUD do cliente.

## Ordem de execução

T001 → T002 → T003 → T004 → T005 → T006 → T007 → T008 → T009 → T010.

## Testes

- 6 testes novos em `crates/sim/tests/simulacao.rs`: recusa de alcance, monotônicos preservados,
  captura, erro de ordem, janela de 8 s e limite de 45 s.
- 1 teste existente ajustado (`desbloqueio_q_w_e_r`) para semear alavancas antes de validar a ação.
- Verificação local: testes da sim, `clippy -D warnings`, `fmt --check`, `check` do cliente e os cinco
  gates Python.

## Riscos e mitigação

| Risco | Mitigação |
|---|---|
| Captura desfeita por `fase_controle_ilhas` | Conjunto `capturadas` calculado antes do destructuring; teste de 5 ticks. |
| Ambiguidade de alavanca | Distância + menor `id`, com posições separadas por 10 m nos testes. |
| Hash divergente entre replays | Serialização ordenada por `BTreeMap`; teste de igualdade entre mundos equivalentes. |

## Rollback

`git revert` do commit da feature. Não reescrever histórico, não remover artefatos de outros ciclos.
