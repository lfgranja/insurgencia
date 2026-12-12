# Plano 071 — HUD gráfica (widgets GDD §12)

**ID:** `071-hud-grafica` · **Origem:** feedback do operador + GDD §12; decisão enxuta Option A em `.specify/assessments/hud-grafica/decision.md`.

## Entregáveis

- `crates/cliente/src/lib.rs`: `fracao(atual,total)->f32` clampada e `contar_presentes(posicoes_px, ilha)` puras + testes.
- `crates/cliente/src/main.rs`: widgets Bevy UI (painel de recursos com barras %, medidor central de sincronia com pips/barra/contador, painel de presença), barra de canalização sobre o avatar (sprites 3D filhos do avatar com flash de interrupção), mapa de rotas `M` (nós schematic das 4 ilhas + arestas, preenchimento por `controlada`, borda dupla na Central), debug recolhível `F1`; sistemas de sync dedicados na cadeia `Update`.
- Evidência: capturas antes (base) × depois (head) sob Xvfb próprio via screenshot API, versionadas em `docs/evidencias/ciclo-071-hud/` (regra obrigatória de PRs de UI); `converge.md`, R4, R7, `STATE.md`, baseline de converge +1.

## Fronteiras e riscos

- **Venue:** nenhuma janela no display do operador — capturas só sob Xvfb próprio (display dedicado verificado) ou headless; se a venue virtual falhar, o passo visual fica [NV] registrado, sem insistir.
- Custo/frame: sync de widgets por frame sobre poucos nós; sem reconstrução de texto além do painel debug existente.
- Corpos de UI do Bevy 0.20 (Node/Style/Val::Percent, Sprite3d) — API conferida no analyze antes de codar.
- R6 N/A (BF-007).
