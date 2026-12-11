# Release R7 — critico-ilha-meio

**SemVer:** PATCH no changelog. A versão do workspace permanece `0.1.0`
(protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-11

## Changelog

- Adiciona `intentar_critico_ilha_meio` (18º token): registra o tick do
  crítico da Ilha Meio em `Jogador`, serializado no `hash_estado`, com custo
  de 5 de Fôlego e pré-condições observáveis (partida em curso, vivo, ainda
  não criticou). Zero efeito sobre resultado, loot, súditos, PNJs ou ilhas.
- Cliente: tecla `N` agenda a ação validada no espelho; HUD ganha a linha
  `Crítico Ilha Meio:` e a dica de teclas.
- Fecha BF-009a (menor corte: registro/HUD + hash; moderação remota é arco
  futuro, fora do escopo).

## Rastreabilidade

- FR-067-1..4, T001–T004
- Sem bug associado. R6 N/A (constituição v1.2.2; BF-007).

## Rollback

Reverter os commits `2581a0d` (docs) e `9d1f6f8` (feat) do ciclo; nenhuma
migração de dados, nenhum estado remoto. O PR #91 precursor permanece
preservado como histórico (diff só de spec, sem implementação).
