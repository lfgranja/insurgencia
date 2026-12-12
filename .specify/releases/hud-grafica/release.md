# Release R7 — hud-grafica

**SemVer:** PATCH no changelog. A versão do workspace permanece `0.1.0`
(protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-12

## Changelog

- HUD gráfica de verdade (widgets Bevy UI): painel de recursos inferior direito (barras Vida/Fôlego, Materiais/Suprimentos com flash de gasto, presença na ilha), medidor central de sincronia (pips + barra temporal + contador, verde/vermelho), barra de canalização sobre o avatar com flash de interrupção, mapa de rotas com M (malha schematic das ilhas, preenchimento por controle, Central com borda dupla) e debug recolhível com F1.
- Correção de escala das sementes prototípicas (PNJs do cliente e súdito do espelho) de pixels para metros — sem mudança de regra no núcleo.
- Fecha o item da HUD gráfica do desenho-alvo GDD §12 (escopo do ciclo: widgets + mapa schematic; anel circular literal e câmera seguidora ficam fora).

## Rastreabilidade

- FR-071-1..5, T001–T005
- Sem bug associado. R6 N/A (constituição v1.2.2; BF-007).

## Rollback

Reverter os commits do ciclo; nenhuma migração de dados, nenhum estado remoto. Ressalvas visuais (estados interativos não capturados) registradas na evidence.
