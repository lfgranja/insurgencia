# Ciclo 074 — screenshots antes/depois (mapa M + escala)

Par obrigatório de PR de UI/UX (regra em `AGENTS.md`). Venue: **headless
sem janela alguma** — cópia descartável com Winit desabilitado,
`ScheduleRunnerPlugin`, câmera 2D para render target 1280×720 (800×600 no
caso escala) e `Screenshot::image`; `DISPLAY`/`WAYLAND_DISPLAY` removidos
do ambiente (nenhuma janela aberta em display algum). A cena 3D não entra
no render target (só a UI) — capturas de UI, declaradamente.

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes.png` | HUD do 073 em `aa4f929` (frame inicial, foreground do ciclo anterior): mapa `M` fechado; o defeito do mapa aberto está documentado na evidência do 073 (`depois-mapa.png` daquele ciclo: nós vazios) | `0a5cea529b7dfbb37fe6f19a7abbf127c05e9f9b22c9d53077088371de6f772f` |
| `depois-mapa.png` | Mapa `M` corrigido (nós de 88px): fill por controle + rótulos legíveis (Topo/Meio/Central/Inferior), arestas e anel dourado da Central | `3becf0dc2b44cdf360652a24bd18aecb94fe71587467822565a60d9789727db5` |
| `depois-inicial-800.png` | Viewport 800×600: sobreposições residuais entre painel principal/minimapa/feed/slots — limitação conhecida (clamps mitigam, não eliminam) | `b649f69501f3a1f3e0b4176995a03e0cb57431cb174f35e6ff63ab64eca812c8` |
| `depois-canal.png` | Canalização engajada por comando legítimo (destino = posição, nível 5, materiais 50): texto `Construindo: ---------- 2/45` (ver limitações) | `2513dab242f12e546b7c400c2e2be8d305ee524f1b4aff9e976691ab31a91a6f` |

## Causa-raiz do defeito do mapa `M` (diagnóstico)

Os nós/arestas/anel do mapa de rotas nascem como filhos de uma raiz com
`Visibility::Hidden`; ao abrir (`M`), só a raiz recebia `Visible` — a
visibilidade herdada dos filhos não se recuperava neste Bevy 0.20.1
(fill e rótulos invisíveis; só os segmentos de borda, com `Visible`
explícito do sync, renderizavam). Prova por bisect em cópia descartável:
cores escritas corretas (amostragem no sync), tamanho computado 72×72,
mas fill ausente; com `Visibility::Visible` explícito nos nós, o fill
apareceu (contagem de pixels da cor esperada 0 → 1003). O fix versionado
alterna a visibilidade de nós/arestas/segmentos/anel **junto com a raiz**
no `alternar_paineis` (Visible explícito permanente vazaria os filhos
para o estado fechado — verificado em captura).

## Limitações honestas (`[NV]`)

- **Canalização sustentada/barra 3D**: a canalização **engaja** com
  comando legítimo (destino = posição do jogador, nível ≥2, materiais
  ≥20 — guardas do sim em `sim:373,3706-3713`): log do cenário
  `construcao=Some((0.0,-2.36))` nos marcos 15/30 e texto
  `Construindo: ---------- 2/45` na captura. Ela **conclui** em 45 ticks
  (`TICKS_CONSTRUCAO_BARREIRA`, auto-avanço em `sim:2426-2447`) e o
  re-feed do cenário a reinicia — o `None` no marco 60 do log é a janela
  pós-conclusão, não cancelamento (o auto-cancel do sim exige
  ponto≠posição ou materiais<20, ausentes aqui). A barra mesh sobre o
  avatar segue `[NV]`
  visual (o alvo headless aqui é só a UI); o rótulo de interrupção
  roteado por tipo está coberto por teste puro.
- **800×600**: sobreposições visíveis na captura — limitação conhecida,
  fora do aceite (viewport default 1280×720 sem colisões, ver `antes.png`
  do 073 e o estado inicial do 074 no PR).
- Originais em `~/.cache/cap074/out/` (descartáveis); esta pasta é a
  cópia versionada. O método headless (render target + `Screenshot::image`)
  é reproduzível a partir do código do PR com o patch de captura local —
  nenhum gancho de captura foi versionado.
