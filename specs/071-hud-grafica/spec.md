# Especificação 071 — HUD gráfica (widgets GDD §12)

**ID do feature:** `071-hud-grafica`
**Origem:** feedback do operador (“ciclo 070 entregou texto, ZERO HUD”) + desenho-alvo GDD §12; decisão enxuta em `.specify/assessments/hud-grafica/decision.md` (`Veredito: go`, Option A).
**Âncora SDD:** `071-hud-grafica` em `.specify/feature.json`.
**Clarify (R3):** 0 esclarecimentos; defaults: medidor de sincronia por pips+barra (anel circular literal fora de escopo, desvio registrado), mapa de rotas schematic das 4 ilhas do espelho, debug recolhível visível por padrão.

## 1. Intentos (FR/T)

- **FR-071-1 (T001):** painel de recursos inferior-direito em widgets (livre do painel de texto à esquerda) (fundo/borda): barras gráficas de Vida e Fôlego com número junto, linhas Materiais/Suprimentos (quadrado de cor + rótulo + valor), atualizadas do espelho a cada frame.
- **FR-071-2 (T002):** medidor central de sincronia: visível durante a janela, com pips por sinalizador (0–3), barra decrescente do tempo restante, contador numérico; verde ao completar, vermelho na entrada escalonada/falha.
- **FR-071-3 (T003):** barra de canalização sobre o avatar (fundo + preenchimento proporcionais a construção/coleta/ponto/propaganda_no), vermelha por ~0,8 s ao interromper; some ao terminar.
- **FR-071-4 (T004):** mapa de rotas com `M` (sem pausar): painel com as 4 ilhas em layout schematic e arestas das rotas; ilha controlada preenchida, não capturada tracejada (borda), Central com borda dupla; presença do jogador via contador na ilha corrente no painel de recursos.
- **FR-071-5 (T005):** painel de debug textual existente recolhível com `F1` (padrão visível); lógica de frações/contagem na lib pura com testes.

## 2. Regras

- Tudo é leitura do espelho `Simulacao(Mundo)`; nenhum estado novo no núcleo, nenhum asset externo (widgets procedurais Bevy UI + fonte já embarcada).
- Acessibilidade: cor nunca sozinha — barras acompanham número; medidor com contador; mapa com preenchimento **e** texto da ilha.
- Sincronia/presença contam jogadores do espelho (protótipo local), sem prometer rede.

## 3. Critérios de aceitação

- Capturas antes/depois (venue virtual/headless declarada; assimetria aceita e registrada: antes só câmera 3D via readback headless, depois screenshot API com UI) mostram os widgets novos distinguíveis da base 070.
- Testes unitários da lib: frações de canalização/sincronia (0, parcial, cheio, clamp), contagem de presença por ilha.
- Suíte existente verde; nenhuma expectativa do núcleo alterada.

## 4. Fronteiras

- Anel circular literal (shader/sprite dedicado), ícones externos, câmera que segue avatar, minimapa top-down, gamepad/toque, ocultar avatar na Fuga.
- Debug continua disponível (F1), não removido.

## 5. Verificação

- `./verify.sh` verde; roteiro com capturas antes/depois em `validations/hud-grafica/` (venue virtual/headless; nenhuma janela no display do operador); 5 gates Python PASS.
