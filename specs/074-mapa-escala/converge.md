# Converge — 074-mapa-escala (append-only)

## 2026-12-12 — 1ª entrada (mapa M + escala + canal demonstrado)

- Diagnóstico por bisect em cópia headless descartável (contagem de pixels
  da cor esperada): fill/rótulos dos nós do mapa de rotas ausentes por
  visibilidade herdada de filhos nascidos sob raiz `Hidden` — ao abrir,
  só a raiz e os segmentos (Visible explícito do sync) renderizavam.
- Fix: `alternar_paineis` alterna a visibilidade de nós, arestas,
  segmentos e anel central junto com a raiz; `Visible` explícito
  permanente foi rejeitado por vazar filhos no estado fechado
  (verificado por captura em bisect).
- Escala: painel principal `px(430)`/`max 55%`, minimapa `max 30%`, slots
  76px. A 1280×720 sem colisões (capturas); a 800×600 sobreposições
  persistem como limitação conhecida documentada.
- Canalização: três tentativas legítimas — recusa por nível
  (`AcaoBloqueada`, log do cenário) e destino fora de tile válido sem
  início de construção; barra sobre o avatar segue `[NV]` com causa
  demonstrada na evidence.
- Capturas headless sem janela (render target + `Screenshot::image`,
  método no README de evidências do ciclo) substituem o caminho Xvfb,
  que falha no present-mode do Bevy 0.20.1 sem DRI3.
- R6 (`taskstoissues`) não executável neste alvo (BF-007): registrado no
  `analyze.md`, sem simulação de issue.
- Baseline append-only: entrada de `specs/074-mapa-escala/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).
