# Decision: cliente conecta ao servidor (119)

- **Slug**: cliente-rede
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: conditional
- **Conditions**:
  - C1: gate completo verde (a mudança no cliente é compilada e testada).
  - C2: o resultado visual em modo conectado é registrado como [NV] até venue de captura.
  - C3: nenhuma regra do `sim` muda; o modo solo permanece idêntico (recurso default).

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Sem conexão o jogo compartilhado não é jogável. |
| Evidence strength | adequate | Fluxo local e espelho lidos; comportamento visual [NV]. |
| Value vs. inaction | strong | Primeira ponte entre rede e cliente. |
| Feasibility / appetite fit | adequate | 1 flag + 1 sistema + gate; venue visual é o limite. |
| Strategic fit | strong | Plano da fatia jogável. |
| Risk posture | adequate | Sem captura visual, o aceite é de compilação e gate; registrado. |

## Handoff

- Problema: cliente sem modo conectado.
- Conceito: A.
- Dentro: `crates/cliente`, `Cargo.lock`. Fora: entrada interativa (fase 3), LAN (fase 4).
- Sucesso: `--servidor` compila, lê o espelho e não regride o solo; visual [NV].
