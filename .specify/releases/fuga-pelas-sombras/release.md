# Release R7 — fuga-pelas-sombras

**SemVer:** PATCH no changelog. A versão do workspace permanece `0.1.0`
(protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-11

## Changelog

- Adiciona `fuga_pelas_sombras` (19º token, Agitador W): invisibilidade de
  90 ticks (150 junto a barricada a ≤3 m), custo 25 de Fôlego, recarga 360,
  quebra ao atacar ou usar outra habilidade instantânea; estado serializado
  no `hash_estado`.
- Cliente: tecla `I` validada no espelho, linha `Invisível:` na HUD e dica.
- Fecha o item BF-002 Agitador W (GDD §10.4) com evidência deste ciclo.

## Rastreabilidade

- FR-068-1..4, T001–T004
- Sem bug associado. R6 N/A (constituição v1.2.2; BF-007).

## Rollback

Reverter os commits do ciclo (`dbf083f`, `45bf036`, `34bb1ea` e este docs);
nenhuma migração de dados, nenhum estado remoto.
