# Release R7 — espectador-compartilhado

**SemVer:** MINOR no changelog local deste release (nova API pública no crate compartilhado); não há arquivo de changelog versionado. As versões dos pacotes permanecem `0.1.0`.

**Data:** 2026-12-20

## Changelog

- `insurgencia_sim::Mundo` passa a derivar `Clone` (todos os campos já eram `Clone`).
- `insurgencia_rede::espectador::EspectadorCompartilhado`: thread com o cliente espectador, espelho sob `Mutex`, `espelho()`, `encerrar()` e `Drop`; erro de bind propagado por canal.
- Teste `espectador_compartilhado_espelha_em_thread`.

## Rastreabilidade

- FR-118-001..005, T001–T003. Fase 2 do assess `fatia-jogavel-rede`. R6: não executada (ratificada, mas não executável sem adaptador).

## Rollback

Reverter os commits: o derive, o módulo e o teste somem. Nenhum dado ou migração.

## Limitação

O espelho é clonado integralmente a cada leitura; a arquitetura final (plugin Bevy no app do cliente) evita o clone e é ciclo futuro.
