# Decision: roteiro no cliente de teste (106)

- **Slug**: roteiro-cliente-rede
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Sem posicionamento scriptado, os critérios de ilha não são exercitáveis na rede. |
| Evidence strength | adequate | Semântica de mover e crédito lidas no código; timing é [INF] até o teste. |
| Value vs. inaction | strong | Destrava todos os critérios de posição seguintes. |
| Feasibility / appetite fit | adequate | Mudança pequena no cliente de teste + 1 teste; timing é o risco. |
| Strategic fit | strong | Caminho crítico do aceite §16.4. |
| Risk posture | adequate | Se o timing falhar, o teste fica vermelho no ciclo e o roteiro é ajustado. |

## Handoff

- Problema: falta roteiro determinístico no cliente de teste.
- Conceito: opção A (PassoRoteiro + teste de coleta legítima).
- Dentro: `crates/servidor`. Fora: cliente do jogo; demais critérios.
- Sucesso: Materiais ≥ 5 no coletor, 0 no outro, convergência.
