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

## Errata registrada pela ACR rodada 2 (2026-12-12, append-only)

- Onde a 1ª entrada diz “destino fora de tile válido sem início” /
  sugere cancelamento por tile, leia-se: a canalização **engaja** com
  destino = posição do jogador (guarda do sim) + nível ≥2 + materiais
  ≥20 e **conclui em 45 ticks** (`TICKS_CONSTRUCAO_BARREIRA`), reiniciando
  com o re-feed do cenário — o `construcao=None` observado é a janela
  pós-conclusão, não cancelamento (o auto-cancel do sim exige
  ponto≠posição ou materiais<20). A barra mesh 3D segue `[NV]` visual.
- Os nós do mapa foram de 72px para 88px (rótulos completos) no commit
  `c33f8c6`, após a captura inicial do mapa neste ciclo.
