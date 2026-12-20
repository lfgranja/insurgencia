# Decision: conexão no crate compartilhado (115)

- **Slug**: conexao-crate
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Sem a conexão compartilhada, o cliente jogável acopla ao servidor de teste. |
| Evidence strength | strong | Imports e grep de deps lidos; 51/51 verdes após o move. |
| Value vs. inaction | strong | Fase 1 do plano da fatia jogável. |
| Feasibility / appetite fit | strong | `git mv` + reexport + poda; sem mudança de lógica. |
| Strategic fit | strong | Seam correto entre cliente e servidor. |
| Risk posture | strong | Gate completo cobre a mudança mecânica. |

## Handoff

- Problema: conexão mora no crate errado.
- Conceito: A.
- Dentro: `crates/rede`, `servidor` (reesport + poda), `Cargo.lock`. Fora: dividir a API do cliente de teste (futuro).
- Sucesso: 6 gates + `verify.sh` verdes; `insurgencia_servidor::rede` preservado.
