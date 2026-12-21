# Decision: roteiro de teste em rede (125)

- **Slug**: roteiro-rede
- **Decided**: 2026-12-21
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Sem roteiro, o teste manual fica ad-hoc e sem registro. |
| Evidence strength | strong | Comandos e flags lidos do código no head. |
| Value vs. inaction | strong | Fecha o lado humano da fatia jogável (visual e LAN). |
| Feasibility / appetite fit | strong | Um documento. |
| Strategic fit | strong | Complementa o aceite automatizado. |
| Risk posture | strong | Sem código; sem risco. |

## Handoff

- Problema: falta roteiro atual de teste manual em rede.
- Conceito: A.
- Dentro: 1 documento. Fora: qualquer código.
- Sucesso: o operador consegue (1) ver o cliente conectado, (2) dois jogadores, (3) LAN, (4) rodar o aceite, com registro de evidência.
