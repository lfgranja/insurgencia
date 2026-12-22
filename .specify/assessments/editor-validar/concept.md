# Concept: editor validar (134)

## Opções

- **A - `validar <DIR> [--json]` + `ErroModulo::Invalido` com exit 1** (recomendada): reusa `validar_modulo`/`conferir_modulo`, sem escrita.
- **B - `selar --check`**: menos explícito e ainda acopla ao fluxo de escrita.
- **C - Nada (revisar à mão)**: não fecha o achado da ACR.

## Recomendação

A.
