# Intake: editor validar (134)

**Desvios:** nenhum.

## Vozes

- **Fonte (GDD)**: Módulos são pacotes de conteúdo (§14.2).
- **Operador/SWE**: autorizou o editor de conteúdo (Fase 5) em 2026-12-22.
- **Captura (código atual)**: `insurgencia-modulo novo/selar` existe (spec 131); não há como verificar um Módulo sem regravá-lo; a ACR do #280 pediu teste de exit codes na CLI.
- **Pesquisa (spec 131)**: CLIG recomenda exit codes estáveis e `--json` em stdout com erros em stderr; Fabled valida conteúdo, não só formato.

## Restate neutro

Falta um subcomando de verificação: hoje o único jeito de conferir um Módulo é `selar`, que grava.

## NEEDS CLARIFICATION

Nenhuma.
