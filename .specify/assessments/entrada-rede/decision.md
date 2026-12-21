# Decision: entrada do jogador na rede (121)

- **Slug**: entrada-rede
- **Decided**: 2026-12-21
- **Veredito**: go
- **Go scope**: conditional
- **Conditions**:
  - C1: gate completo verde (cliente e rede).
  - C2: o resultado visual do movimento conectado é [NV] até venue de captura; o aceite é de compilação, smoke e teste da fila no crate `rede`.

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Sem enviar intenção não há multiplayer. |
| Evidence strength | adequate | Fila e fluxo lidos; throttle é [INF]. |
| Value vs. inaction | strong | Primeira entrada real do jogador na rede. |
| Feasibility / appetite fit | adequate | Variante + ramo + testes. |
| Strategic fit | strong | Fase 3 do plano. |
| Risk posture | adequate | Sem captura visual, o aceite é limitado e registrado. |

## Handoff

- Problema: entrada não chega ao servidor.
- Conceito: A.
- Dentro: `crates/rede`, `crates/cliente`. Fora: habilidades na fila.
- Sucesso: movimento enfileirado aplicado no servidor; visual [NV].
