# Release R7 — conexao-crate

**SemVer:** MINOR no changelog local deste release (API pública reorganizada no crate compartilhado); não há arquivo de changelog versionado. As versões dos pacotes permanecem `0.1.0`.

**Data:** 2026-12-20

## Changelog

- `insurgencia-rede` passa a conter a conexão (`rede`) além do `protocolo`; recebe `bevy`, `bevy_state` e `lightyear`.
- `insurgencia-servidor` reexporta `{protocolo, rede}` e reduz dependências a `insurgencia-sim` + `insurgencia-rede`.
- `Cargo.lock` atualizado.

## Rastreabilidade

- FR-115-001..005, T001–T003. Fase 1 do assess `fatia-jogavel-rede`. R6: não executada (ratificada, mas não executável sem adaptador).

## Rollback

Reverter o commit: a conexão volta ao servidor. Nenhum dado ou migração.
