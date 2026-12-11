# Release R7 — hud-indicadores-visuais

**SemVer:** PATCH no changelog. A versão do workspace permanece `0.1.0`
(protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-11

## Changelog

- Cliente: marcadores procedurais sincronizados do espelho (PNJs, súditos,
  nós com cor de convertido, alavancas, ponto de coleta) e dinâmicos
  reconciliados por id (barreiras, pontes, armadilhas).
- HUD em blocos [Estado]/[Progresso]/[Debug] com barras de vida/fôlego,
  medidores de canalização e sincronia, objetivo (direção cardeal +
  distância) e prompt contextual por alcance; lógica de apresentação na
  lib pura com testes. Núcleo/servidor intactos.

## Rastreabilidade

- FR-070-1..4, T001–T004 (Option A do assess `hud-indicadores-visuais`)
- Sem bug associado. R6 N/A (constituição v1.2.2; BF-007).

## Rollback

Reverter os commits do ciclo; nenhuma migração de dados, nenhum estado remoto. Ressalva visual registrada na evidence (captura pós-correção [NV] por venue do operador).
