# Intake: editor de conteúdo (131)

**Desvios:** nenhum.

## Vozes

- **Fonte (GDD)**: Módulos são pacotes de conteúdo (§14.2); o editor é Fase 5 (linha 1597).
- **Operador/SWE**: autorizou o editor de conteúdo (Fase 5) em 2026-12-22.
- **Captura (código atual)**: contrato `ModuloExterno`/`validar_modulo`/`conferir_modulo` em `crates/contratos/src/manifesto.rs`; `--modulo` no servidor; `modulos/exemplo` com `content_hash` = SHA-256 de `regras.cfg` conferido à mão por `sha256sum`. Não há ferramenta de autoria.

## Restate neutro

Não existe ferramenta para criar nem selar um Módulo: o autor edita JSON e recalcula o hash manualmente.

## NEEDS CLARIFICATION

Nenhuma.
