# Release R7 — hud-hash

**SemVer:** PATCH no changelog. A versão do workspace permanece `0.1.0`
(protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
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
