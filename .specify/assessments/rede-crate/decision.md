# Decision: crate de rede compartilhado (114)

- **Slug**: rede-crate
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Protocolo no crate errado bloqueia a integração do cliente. |
| Evidence strength | strong | Dependências e caminhos de import lidos; suíte verde após a mudança. |
| Value vs. inaction | strong | Fase 1 do plano da fatia jogável. |
| Feasibility / appetite fit | strong | `git mv` + reexport; 51/51 verdes. |
| Strategic fit | strong | Seam certo entre cliente e servidor. |
| Risk posture | strong | Mudança mecânica com gate completo. |

## Handoff

- Problema: protocolo acoplado ao servidor de teste.
- Conceito: A (crate `insurgencia-rede` com `protocolo`).
- Dentro: `crates/rede`, `servidor` (dep + reexport), `Cargo.lock`. Fora: mover `rede.rs` (próximo ciclo).
- Sucesso: 6 gates + `verify.sh` verdes; cliente pode depender de `insurgencia-rede` sem Bevy/Lightyear.
