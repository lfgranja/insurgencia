# Decisão enxuta — HUD gráfica (ciclo 071)

**Origem:** feedback do operador após o ciclo 070 — “entregou um monte de texto, ZERO HUD” — + desenho-alvo do GDD §12 apresentado pelo operador (painel de recursos, barra de sincronia, barra de canalização, mapa de rotas, acessibilidade).
**Problema provado:** o ciclo 070 entregou marcadores 3D + texto reorganizado; nenhum widget gráfico (painel com fundo, barras desenhadas, medidor central, barra sobre avatar, mapa) existe no cliente [EV captura do ciclo 070 + inventário do assess anterior].

## Opções

- **A (escolhida) — Widgets GDD §12:** painel de recursos inferior-esquerdo com barras gráficas de vida/fôlego, medidor central de sincronia (pips + barra + contador, verde/vermelho), barra de canalização sobre o avatar, contador de presença na ilha, mapa de rotas com M (malha schematic das 4 ilhas, preenchida = controlada, Central com borda dupla) e debug recolhível (F1). Sem assets externos; lógica de frações na lib pura testada.
- **B — Mapa primeiro:** inverter a ordem (mapa M antes dos widgets centrais). Rejeitada: o elemento mais importante do desenho do operador é a barra de sincronia; o mapa foi DEFER no assess 070 e a câmera fixa já mostra o arquipélago.
- **C — Anel circular literal de sincronia via shader/sprite:** rejeitada neste ciclo (custo desproporcional; medidor de pips+barra entrega a mesma legibilidade — desvio registrado, não promessa visual).

## Veredito: go

**go** — implementar a Option A no ciclo 071 (`071-hud-grafica`), com capturas antes/depois obrigatórias em venue virtual/headless (nunca no display do operador). R6 N/A/bloqueado (constituição v1.2.2; BF-007).
