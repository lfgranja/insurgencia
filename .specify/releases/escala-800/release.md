# Release R7 — escala-800

**SemVer:** PATCH no changelog. A versão do workspace permanece `0.1.0`
(protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-12

## Changelog

- Escala responsiva de UI: abaixo de 900px de largura, `UiScale` de 0,78
  (helper puro testado) com recentralização do medidor e do mapa de
  rotas; modo compacto oculta o feed, eleva a fileira de slots para cima
  do minimapa/recursos e limita o painel principal a 58% da altura.
  A 800×600 nenhuma caixa primária se sobrepõe (captura headless);
  a 1280×720 o layout do 074 permanece inalterado.
- Fecha a limitação conhecida de escala do ciclo 074.

## Rastreabilidade

- FR-075-1..4, T001–T008 (`specs/075-escala-800/tasks.md`).
- Sem bug associado além do defeito de escala do 074. R6 N/A (BF-007):
  sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; nenhuma migração de dados. Trade-off
documentado: texto efetivo ~14px a <900px (volta a 18px a ≥900px).
