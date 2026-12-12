# Plan — Mapa M legível + escala (074)

Fluxo de correção direta (80/20 §4: fix com escopo óbvio e comportamento
preservado declarado na spec; sem assess completo — decisão enxuta em
`.specify/assessments/mapa-escala/decision.md`).

1. **Diagnóstico primeiro** (T001): bisect em cópia descartável headless
   variando um fator por vez (borda, UiTransform, componente de sync,
   rótulo, segmentos, visibilidade explícita), medindo pixels da cor
   esperada no painel. Resultado: visibilidade herdada de filhos nascidos
   sob raiz `Hidden` não se recuperava ao abrir.
2. **Fix mínimo**: `alternar_paineis` alterna nós/arestas/segmentos/anel
   junto com a raiz (ParamSet), sem `Visible` explícito permanente
   (vazaria no estado fechado — verificado).
3. **Clamps 800px**: larguras fluidas por Percent com teto px no painel
   principal, minimapa e slots; aceite a 800×600 rebaixado a limitação
   documentada (sobreposições residuais).
4. **Prova**: capturas headless sem janela (render target +
   `Screenshot::image`) nos estados do roadmap; canalização com comando
   legítimo ou recusa demonstrada em log.
