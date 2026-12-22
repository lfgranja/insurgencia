# Decision: elites semeadas (130)

- **Slug**: elites
- **Decided**: 2026-12-22
- **Veredito**: go
- **Go scope**: unconditional (SWE autorizou a composição em 2026-12-22)

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Elite existe mas nunca é semeada. |
| Evidence strength | strong | GDD 622/627 + código (seeds fixam false) + pesquisa web. |
| Value vs. inaction | strong | Torna a mecânica observável no jogo. |
| Feasibility / appetite fit | strong | API aditiva + helper puro. |
| Strategic fit | strong | Fecha "elites semeadas de fábrica" do ROADMAP. |
| Risk posture | medium | Hash muda se a composição entrar em estado semeado pela sim; mitigado por manter a composição no espelho do cliente. |

## Handoff

- Problema: elites nunca semeadas.
- Conceito: opção A.
- Dentro: `adicionar_pnj_elite`, `elite_inicial`, seed no cliente, testes.
- Fora: stats multiplicados (exigem orçamento de poder).
- Sucesso: 1 elite entre os 4 guardas, com teste; rumores 60 vs 120.
- Unknowns: nenhum.
