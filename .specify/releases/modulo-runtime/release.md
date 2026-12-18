# Release R7 — modulo-runtime

**SemVer:** MINOR no changelog local. A versão do workspace permanece
`0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-18

## Changelog

- Módulos externos em runtime: o contrato tipado do Módulo
  (`ModuloExterno`, `validar_modulo`, `conferir_modulo`) valida
  `module.json` (campos, tipos, versão de protocolo e hash do arquivo de
  regras); o núcleo expõe `carregar_modulo` (I/O por closure, SHA-256 das
  regras) com `ErroModulo` e código literal estável; o servidor aceita
  `--ticks N --modulo DIR` e imprime o relatório de carga em stderr.
  As regras do Módulo ainda não são executadas pelo motor (adaptação
  declarada).

## Rastreabilidade

- FR-095-1..4, T001–T009 (`specs/095-modulo-runtime/tasks.md`).
- Assess com `go`: `.specify/assessments/modulo-runtime/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; `--modulo` sai da CLI, `carregar_modulo`/
`ErroModulo`/`ModuloExterno` somem do núcleo e dos contratos, e o servidor
volta a aceitar só `--ticks N`. Sem migração de dados.
