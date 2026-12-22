# Decision: editor de conteúdo (131)

- **Slug**: editor
- **Decided**: 2026-12-22
- **Veredito**: go
- **Go scope**: unconditional (SWE autorizou o editor da Fase 5 em 2026-12-22)

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Autoria manual com risco de selo divergente. |
| Evidence strength | strong | Contrato existente + práticas de OCI/JCS/CLIG pesquisadas. |
| Value vs. inaction | strong | Primeira ferramenta de autoria da comunidade. |
| Feasibility / appetite fit | strong | Reusa o contrato; um binário. |
| Strategic fit | strong | Fecha a fatia "editor" da Fase 5 no mínimo verificável. |
| Risk posture | medium | Novo membro do workspace; mitigado por não tocar o `sim`. |

## Handoff

- Problema: sem ferramenta de autoria.
- Conceito: opção A.
- Dentro: crate `modulo-cli` (`novo`, `selar`), testes com `modulos/exemplo`.
- Fora: JCS, assinatura, editor visual, `validar --json`.
- Sucesso: `selar` reproduz `b2c11e6d…` do exemplo e recusa manifesto inválido.
- Unknowns: nenhum.
