# Decision: espectador na rede (116)

- **Slug**: espectador-rede
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Sem modo somente-recepção o cliente jogável não espelha o servidor. |
| Evidence strength | strong | Fluxo do `passo_cliente` e espelho lidos no código. |
| Value vs. inaction | strong | Destrava a fase 2. |
| Feasibility / appetite fit | strong | 1 flag + 1 construtor + 1 accessor; teste de loopback. |
| Strategic fit | strong | Caminho da fatia jogável. |
| Risk posture | strong | Loopback; rollback trivial. |

## Handoff

- Problema: falta cliente somente-recepção com espelho acessível.
- Conceito: A.
- Dentro: `crates/rede`. Fora: renderizar no cliente (próximo ciclo).
- Sucesso: espectador converge sem enviar comandos.
