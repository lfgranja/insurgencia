# Concept: editor de conteúdo (131)

## Opções

- **A - CLI mínima `insurgencia-modulo` com `novo` e `selar`** (recomendada): reusa `validar_modulo`/`conferir_modulo`, sem dependência nova além de sha2/serde_json já usados no workspace.
- **B - Editor visual no cliente Bevy**: grande, sem regra canônica do layout; adia.
- **C - Só documentar o `sha256sum`**: não é editor.

## Recomendação

A: dois subcomandos, exit codes estáveis (0/2), testes de integração incluindo o fixture `modulos/exemplo`.
