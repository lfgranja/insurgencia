# Release R7 — hud-hash

**Versão:** PATCH (0.1.0 → 0.1.1 conceitual; o workspace mantém `0.1.0`).
**Data:** 2026-12-08

## Changelog

- Adiciona `hash_curto` e a linha `Hash:` na HUD do cliente, ligada a
  `Mundo::hash_estado`.
- Fecha BF-014 (ferramenta de diagnóstico de determinismo no cliente).

## Rastreabilidade

- FR-066.1/2/3, CA-066.1/2/3
- T001–T004
- Sem bug associado.

## Rollback

Reverter o commit do ciclo; nenhuma migração de dados, nenhum estado remoto.
