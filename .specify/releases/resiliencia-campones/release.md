# Release R7 — resiliencia-campones

**SemVer:** PATCH no changelog. A versão do workspace permanece `0.1.0`
(protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-11

## Changelog

- Adiciona a passiva Resiliência (Camponês E): nível ≥3 recupera 1 de vida a
  cada 15 ticks (2%/s) e a cada 6 ticks (5%/s) a até 4 m de um ponto de
  coleta; gás lacrimogêneo suspende; acumulador serializado no hash, teto
  `VIDA_MAXIMA` sem burst. Sem token novo e sem mudança no cliente/servidor.
- Fecha o item BF-002 Camponês E (GDD §10.5) com evidência deste ciclo.

## Rastreabilidade

- FR-069-1..4, T001–T004
- Sem bug associado. R6 N/A (constituição v1.2.2; BF-007).

## Rollback

Reverter os commits do ciclo (`bb9a8ad`, `4c1feae`, `6e81fa8` e este docs);
nenhuma migração de dados, nenhum estado remoto.
