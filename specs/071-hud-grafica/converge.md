# Convergência — 071-hud-grafica

**Data**: 2026-12-12T00:21Z · **Modo**: READ-ONLY, append-only (1ª entrada deste ciclo).

## Evidências (lidas/auditadas nesta sessão)

- `2026-12-12T00:21Z`: abertura drenada — 0 PRs abertos (PR #99 mergeado e revertido pelo SWE via PR #100; nada a drenar); paths desconhecidos do checkout compartilhado preservados intocados. Seleção: HUD gráfica de verdade (widgets) após feedback do operador de que o ciclo 070 entregou texto, não HUD.
- `2026-12-12T00:3xZ`: implementação (12) só no cliente: helpers puros na lib (`fracao`, `contar_presentes`) com testes; widgets Bevy UI (painel de recursos com barras/flash de gasto, medidor central de sincronia com pips/barra/contador, presença na ilha), barra de canalização sobre o avatar (filhos do avatar, flash vermelho ao interromper), mapa de rotas com M (4 ilhas schematic + arestas, preenchimento por controle, borda dupla na Central) e debug recolhível com F1. Sementes de PNJ/súdito reescaladas para metros (correção de escala, sem mudança de regra).
- `2026-12-12T00:4xZ`: runtime expôs três B0001 de queries conflitantes (ParamSet aplicado em marcadores estáticos, medidor/mapa e barra de canalização) e a captura pós-implementação mostrou o painel de recursos sob o texto — movido para o canto inferior direito. `./verify.sh` verde no head de código.
- `2026-12-12T00:5xZ`: capturas antes/depois sem nenhuma janela no display do operador: antes via readback headless (Winit desabilitado, `DISPLAY` removido — log sem criação de janela); depois via screenshot API sob Xvfb próprio dedicado. Medidor/barra/mapa abertos seguem **[NV]** visuais (ocultos por desenho em idle), registrados na evidence.
- Governança: constituição v1.2.2; R6 N/A/bloqueado (BF-007); R4 antes de R7; `converge` append-only; nenhum merge em `main`/deploy por este agente.
