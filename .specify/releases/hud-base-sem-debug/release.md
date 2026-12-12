# Release R7 — hud-base-sem-debug

**SemVer:** PATCH no changelog. A versão do workspace permanece `0.1.0`
(protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-12

## Changelog

- HUD base testável sem depender de debug: o debug nasce recolhido
  (sincronizado no spawn) e continua a um `F1`; o painel principal ganha
  fundo, largura limitada e quebra de linha, e deixa de duplicar
  Vida/Fôlego/Materiais/Suprimentos (fonte única no painel gráfico).
- Sincronia íntegra: texto e medidor leem o mesmo estado nos quatro
  estados, com latch de falha visível por 45 ticks no instante do gás
  escalonado (antes o medidor sumia e o texto contradizia o medidor).
- Redundância além da cor: súdito convertido achatado, Nó convertido de
  ponta invertida, canalização interrompida com rótulo textual.
- Piso de leitura: rótulos primários ≥18px e texto principal/debug sempre
  sobre fundo; hash de estado calculado só com o debug aberto.
- Fecha o item "testar sem mensagens de debug" do assess `hud-base-sem-debug`
  (Opção A). Ficam DEFER: minimapa persistente, frames/feed de aliados
  (sem rede), customização plena.

## Rastreabilidade

- FR-072-1..7, T001–T013 (tasks em `specs/072-hud-base-sem-debug/tasks.md`).
- Sem bug associado. R6 N/A (BF-007): nenhum adapter `taskstoissues` neste
  alvo; nada simulado.

## Rollback

Reverter os commits do ciclo; nenhuma migração de dados, nenhum estado
remoto. Ressalvas visuais (falha aplicada/canalização/800×600 `[NV]`)
registradas na evidence e no README de evidências do ciclo.
