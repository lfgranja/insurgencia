# Decision: editor validar (134)

- **Slug**: editor-validar
- **Decided**: 2026-12-22
- **Veredito**: go
- **Go scope**: unconditional (área do editor já autorizada pelo SWE em 2026-12-22)

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Sem verificação sem escrita e sem teste de exit codes. |
| Evidence strength | strong | CLIG/Fabled da pesquisa da 131 + ACR do 280. |
| Value vs. inaction | strong | Revisores e automação ganham um comando read-only. |
| Feasibility / appetite fit | strong | Reusa o contrato e os testes existentes. |
| Strategic fit | strong | Completa a fatia mínima do editor. |
| Risk posture | strong | Só leitura + um variant de erro. |

## Handoff

- Problema: falta validar sem gravar.
- Conceito: opção A.
- Dentro: `validar`, `--json`, `Invalido` (exit 1), testes de lib e de CLI.
- Fora: JCS, assinatura, editor visual.
- Sucesso: exit codes 0/1/2 provados na linha de comando.
- Unknowns: nenhum.
