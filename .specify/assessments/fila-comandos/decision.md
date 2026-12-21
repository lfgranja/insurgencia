# Decision: fila de comandos (120)

- **Slug**: fila-comandos
- **Decided**: 2026-12-21
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Sem canal, a entrada não dirige a rede. |
| Evidence strength | strong | Restrição `!Send` e discriminação por posição verificadas. |
| Value vs. inaction | strong | Base da fase 3. |
| Feasibility / appetite fit | strong | Estrutura pequena + teste. |
| Strategic fit | strong | Plano da fatia jogável. |
| Risk posture | strong | Loopback; rollback trivial. |

## Handoff

- Problema: sem canal de entrada para o cliente de rede.
- Conceito: A.
- Dentro: `crates/rede`, teste no `servidor`. Fora: ligar o teclado do cliente (próximo ciclo).
- Sucesso: comando da fila aplicado no servidor (posição final distinta).
