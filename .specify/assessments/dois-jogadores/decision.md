# Decision: dois jogadores na rede (123)

- **Slug**: dois-jogadores
- **Decided**: 2026-12-21
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Multiplayer sem dois atores não está provado. |
| Evidence strength | strong | Rotas e discriminação por posição verificadas no código. |
| Value vs. inaction | strong | Fecha a lacuna central da jogabilidade multiplayer. |
| Feasibility / appetite fit | strong | Teste de 60 ticks, sem produção. |
| Strategic fit | strong | Fase 4 e aceite. |
| Risk posture | strong | Loopback; rollback trivial. |

## Handoff

- Problema: sem prova de dois jogadores agindo na rede.
- Conceito: A.
- Dentro: teste no `servidor`. Fora: LAN física.
- Sucesso: ambos convergem e cada um termina na posição da própria rota.
