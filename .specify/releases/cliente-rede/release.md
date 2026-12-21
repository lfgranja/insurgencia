# Release R7 — cliente-rede

**SemVer:** MINOR no changelog local deste release (nova interface de linha de comando e modo conectado); não há arquivo de changelog versionado. As versões dos pacotes permanecem `0.1.0`.

**Data:** 2026-12-20

## Changelog

- Cliente aceita `--servidor <endereco>`; em modo conectado, `EspectadorCompartilhado` alimenta `Simulacao(Mundo)` via `sincronizar_rede` (`PreUpdate`) e o avanço local é desligado.
- Sem a flag, o comportamento solo é idêntico (`ModoRede(None)`).
- `crates/cliente` passa a depender de `insurgencia-rede`; `Cargo.lock` atualizado.

## Rastreabilidade

- FR-119-001..005, T001–T003. Fase 2 do assess `fatia-jogavel-rede`. R6: não executada (ratificada, mas não executável sem adaptador).

## Rollback

Reverter os commits: a flag, o recurso e o sistema somem; o solo permanece. Nenhum dado ou migração.

## Limitação

O resultado visual conectado é [NV] sem venue de captura; o smoke prova apenas ausência de panic.
