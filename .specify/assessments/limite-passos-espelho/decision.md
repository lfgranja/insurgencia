# Decision: limite de passos do espelho (112)

- **Slug**: limite-passos-espelho
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Sonda reproduziu o truncamento e a contraprova o removeu. |
| Evidence strength | strong | Duas execuções com e sem o limite elevado, mesmo cenário. |
| Value vs. inaction | strong | Destrava todo critério de partida longa na rede. |
| Feasibility / appetite fit | strong | Uma expressão no construtor + teste longo. |
| Strategic fit | strong | Caminho crítico do aceite do MVP. |
| Risk posture | strong | Trava anti-loop continua existindo, proporcional. |

## Handoff

- Problema: teto fixo de updates trunca o espelho em partidas longas.
- Conceito: A (derivado de `ticks_alvo`).
- Dentro: `crates/servidor`. Fora: mudanças de protocolo.
- Sucesso: partida de 1300+ ticks completa com recarga e novo ciclo, e o teste falharia com o limite antigo.
