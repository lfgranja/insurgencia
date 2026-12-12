# Ciclo 073 — screenshots antes/depois (HUD consolidada dos gêneros)

Par obrigatório de PR de UI/UX (regra em `AGENTS.md`). Venue: Screenshot
API do Bevy (`Screenshot::primary_window`) em cópia descartável do código
(sistemas temporários de captura/cenário **não versionados**; o código do
PR não contém gancho de captura). Capturas feitas em **primeiro plano com
consentimento expresso do operador** (computador sem uso, registrado em
2026-12-12) — tentativas anteriores sob Xvfb falham no bug de present-mode
do Bevy 0.20.1 sem DRI3 (ver evidence §venue). Janela 1280×720, exceto 800×600.

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes.png` | Base `cd7d06d` (HUD do 072, frame inicial): painel de texto sem minimapa/feed/slots/molduras; debug recolhido | `d080c0eb9d565cf1c808066cef7f3db49e81e99d931d7485f72f300e727b6088` |
| `depois.png` | Head do 073 inicial: minimapa persistente (To/Me/In + marcadores), faixa de vitória no Estado, molduras dos peers rotuladas, feed `Evento: —`, fileira de slots, recursos sem duplicação | `0a5cea529b7dfbb37fe6f19a7abbf127c05e9f9b22c9d53077088371de6f772f` |
| `depois-sincronia.png` | Janela aberta: medidor `SINCRONIA 2/3` + linha textual coerente | `7b3a1e8cf38d9319a5f4e3e64e6e880a7dbcb8c39b916e037f9c29196f79f179` |
| `depois-escalonada.png` | Entrada escalonada: medidor vermelho `SINCRONIA FALHOU` + texto concordante | `95f6fd518bb273fbf7f7ed99ba57f814f1ab96017ed5c6e402c98e00ef4f4021` |
| `depois-falha.png` | Falha aplicada (latch): `SINCRONIA FALHOU` + `gás aplicado na entrada escalonada` + moldura P1 com gás 87 — texto e medidor concordando no gatilho | `3574323965ed9191d7d3fa1114c41b608894ad89a24b1688b39eb62fcc24911d` |
| `depois-feed.png` | Evento do sim no feed: `Evento: Ilha convertida` | `b726566581afd35cd94d75aa4226456d9888f05cd6917c2999dd1fd84fc410cf` |
| `depois-mapa.png` | Mapa de rotas (`M`) aberto sobre a tela consolidada (ver limitação abaixo) | `a6c9bc7e2b6dbd25c59fc95de6c62696e22122fecb4b5e5279ecd4b74d10f9f5` |
| `depois-canal.png` | Estado inicial com materiais do preset (50): slots/molduras/minimapa visíveis; a barra de canalização **não** engajou (`Construindo: nao`) — ver limitações | `89fe092b309e7adbaa5bf2d4edd4ac6f986aeee197db57446a57a6443ad9e1fb` |
| `depois-inicial-800.png` | Viewport 800×600: sobreposições entre painel/minimapa/feed/slots — limitação conhecida documentada | `93eb45c16485e457c62205786b7b829b9164f04aad66e77221ec7ba41974dc68` |

## Limitações honestas (`[NV]`)

- **Barra de canalização ativa/interrompida**: o comando presetado foi
  recusado pelo sim (tile ocupado pelo jogador) e a captura mostra
  `Construindo: nao` — a barra sobre o avatar segue `[NV]` visual; o
  rótulo de interrupção roteado por tipo está coberto por teste puro.
- **Mapa `M`**: nesta captura foreground, o fill e os rótulos dos nós de
  ilha do mapa de rotas não renderizam (só os segmentos tracejados e o
  contorno aparecem); o minimapa persistente — superfície nova — renderiza
  nós, rótulos e marcadores corretamente (ver `depois.png`). Causa não
  isolada neste ciclo; registrada como defeito residual do mapa `M`.
- **800×600**: sobreposições reais entre painel principal, minimapa, feed
  e slots (ver imagem) — limitação conhecida, fora do aceite (viewport
  default é 1280×720); clamps por Percent apenas mitigam.
- Cena 3D escura/plana em alguns frames frios (compilação de shaders sob
  llvmpipe/Vulkan no frame da captura) — a legibilidade provada é a da UI.
- Originais em `~/.cache/cap073/out/` e `~/.cache/cap072/out/` (descartáveis);
  esta pasta é a cópia versionada.
