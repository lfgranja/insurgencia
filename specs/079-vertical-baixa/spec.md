# Spec — Geometria vertical em janelas baixas (079)

- **Feature**: 079-vertical-baixa
- **Tipo**: CORREÇÃO (resíduo fora do aceite do 078)
- **Base**: `origin/dev` @ `96ecf7d` (076+077+078 mergeados; #116 mergeado pelo SWE em `main`)
- **Preservado**: H≥600px idêntico ao 078 em todas as superfícies; sim/hash intocados; nenhuma superfície oculta.

## Requisitos

- **FR-079-1 — Geometria vertical pura**: `geometria_vertical_janela(largura, altura)`
  na lib devolve `{bottom_slots_px, altura_minimapa_px, teto_altura_painel_percent}`
  em px de layout (exceto o percentual): minimapa com 188px de layout se
  `H ≥ 600`, 132px se `H < 600`; `bottom` dos slots = `14 + altura_minimapa + 8`
  quando a fileira (512px de layout) cruza horizontalmente o minimapa
  (`14px/min(264·f,30%·W)`), senão 14px (preserva 210px a 800×600 no
  compacto e 14px a 1280px); teto do painel com os valores atuais
  (58% compacto / 92% não-compacto) para `H ≥ 600`, e para `H < 600` o
  maior valor que deixa ≥8px físicos de folga ao obstáculo mais alto
  (topo do minimapa ou dos slots, conforme sobreposição horizontal),
  com clamp inferior de 28%. Testes em 1280×720, 800×600, 720×540,
  640×480 e 1280×540.
- **FR-079-2 — Aplicação contínua por (W,H)**: o sistema responsivo lê
  também `Window::height` e reaplica a geometria vertical a cada mudança
  de dimensão (>0,5px) ou de fator, via `Node.height` do minimapa
  (marcador novo `RaizMinimapa`), `Node.bottom` dos slots e
  `Node.max_height` do painel. Valores em px de layout, sem
  pré-multiplicação pelo fator; percentuais no modelo físico do 078
  (`min(layout·f, pct·dimensão)`).
- **FR-079-3 — Aceite 480≤H<600**: zero interseção entre as caixas do
  painel principal, do minimapa e da fileira de slots para
  `480 ≤ H < 600` e `W ≥ 640` (aritmética dos testes + capturas headless
  a 720×540 e 640×480). Abaixo de 480px de altura: limitação documentada.
- **FR-079-4 — Regressão zero a H≥600**: 1280×720 e 800×600 com geometria
  idêntica à do 078 (minimapa 188, slots 210 no compacto/14 no amplo,
  tetos 58%/92%), travada por testes e captura.

## Fora de escopo

Ocultar qualquer superfície; alturas <480px; mapa de rotas (560×400),
molduras, feed, painel de recursos e câmera; redesenho do conteúdo
clipado do painel; `UiScale` vertical/fonte; rede; sim/hash; dependências.

## Aceite

1. Testes da geometria verdes (regressões exatas + folga ≥8px na faixa).
2. Capturas headless sem janela antes/depois a 720×540 e 640×480
   (sincronia aberta): depois sem cruzamento slots×minimapa/painel;
   regressões 800×600 sincronia e 1280×720 inicial equivalentes.
3. `./verify.sh` verde local e CI verde no head exato; ACR ≤2 rodadas.
