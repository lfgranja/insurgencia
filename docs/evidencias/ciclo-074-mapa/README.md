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
| `depois-mapa.png` | Mapa `M` corrigido: nós com fill por controle + rótulos legíveis (Topo/Meio/Central/Inferior), arestas e anel dourado da Central | `ef1bb4ead1f5e1c4405c93342e4980dde3c652fa662f2af1bde850e17578560b` |
| `depois-inicial-800.png` | Viewport 800×600: sobreposições residuais entre painel principal/minimapa/feed/slots — limitação conhecida (clamps mitigam, não eliminam) | `b649f69501f3a1f3e0b4176995a03e0cb57431cb174f35e6ff63ab64eca812c8` |
| `depois-canal.png` | Cenário de canalização: comando legítimo com materiais+nível liberados, mas `Construindo: nao` — a barra não engajou (ver limitações) | `56f34e220293cf27527f2b701b5808777bdd42da8dcd36402e9b0e26d8ae275c` |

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

- **Canalização ativa/interrompida**: três tentativas legítimas —
  (1) destino no tile do jogador: recusado; (2) +3m: fora da ilha;
  (3) +1m com nível liberado: comando aceito (sem recusa) mas
  `construcao_ponto` segue `None` e `Construindo: nao` (log do cenário:
  `mat=Some(50) construcao=None recusa=None` após o destravamento de
  nível que removeu o `AcaoBloqueada` inicial). A barra sobre o avatar
  segue `[NV]` visual; o rótulo de interrupção segue coberto por teste puro.
- **800×600**: sobreposições visíveis na captura — limitação conhecida,
  fora do aceite (viewport default 1280×720 sem colisões, ver `antes.png`
  do 073 e o estado inicial do 074 no PR).
- Originais em `~/.cache/cap074/out/` (descartáveis); esta pasta é a
  cópia versionada. O método headless (render target + `Screenshot::image`)
  é reproduzível a partir do código do PR com o patch de captura local —
  nenhum gancho de captura foi versionado.
