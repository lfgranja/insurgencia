# Release R7 — rede-crate

**SemVer:** MINOR no changelog local deste release (novo crate público no workspace); não há arquivo de changelog versionado. As versões dos pacotes permanecem `0.1.0`.

**Data:** 2026-12-20

## Changelog

- Novo crate `insurgencia-rede` (`crates/rede`) com o módulo `protocolo` (movido por `git mv` do `insurgencia-servidor`).
- `insurgencia-servidor` depende de `insurgencia-rede` e reexporta `protocolo`, preservando `insurgencia_servidor::protocolo` e `crate::protocolo`.
- `Cargo.lock` atualizado.

## Rastreabilidade

- FR-114-001..005, T001–T003. Fase 1 do assess `fatia-jogavel-rede`. R6: não executada (ratificada, mas não executável sem adaptador).

## Rollback

Reverter o commit: o crate some e o protocolo volta ao servidor. Nenhum dado ou migração.
