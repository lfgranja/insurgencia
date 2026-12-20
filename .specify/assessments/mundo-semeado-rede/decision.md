# Decision: mundo semeado na rede (104)

- **Slug**: mundo-semeado-rede
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Sem ilhas no mundo da rede, o aceite de captura é vazio por construção (registrado no 103). |
| Evidence strength | adequate | Código lido no head; a convergência com mundo semeado é [INF] até o teste rodar. |
| Value vs. inaction | adequate | Torna os critérios de ilha exercitáveis na rede; não muda regras do jogo. |
| Feasibility / appetite fit | strong | Uma chamada nas duas pontas; sem protocolo novo na opção A. |
| Strategic fit | strong | Avanço direto do aceite §16.4 (item 1 do backlog). |
| Risk posture | adequate | Se a convergência quebrar, os testes ficam vermelhos no ciclo e a opção B é escalada. |

## Handoff

- Problema: mundo vazio na fatia de rede torna o aceite de ilha vazio.
- Conceito: opção A (semear nas duas pontas).
- Dentro: `crates/servidor/src/rede.rs`, teste de aceite, artefatos SDD. Fora: protocolo v3 (opção B), demais critérios.
- Sucesso: os 12+ testes de rede verdes com o mundo semeado e a asserção de progresso zero após a captura forjada.
