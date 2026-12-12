# Converge — 078-medidor-estreito (append-only)

## 2026-12-12 — 1ª entrada (medidor encolhe ao vão)

- Helper puro `geometria_medidor_sincronia` na lib do cliente: ≥900px
  devolve {300, −150} (atual); no compacto, a caixa física do medidor é
  limitada ao vão entre painel (direita + 6px) e molduras (esquerda − 6px),
  com piso de 180px de layout — a 800px o retorno é exatamente {300, −60},
  regressão zero travada por teste.
- `responsivo_escala` aplica a geometria a cada mudança de largura
  (guarda `Local<f32>`), via `Node.width` + `UiTransform.translation.x`,
  sem pré-multiplicar pelo fator (`Val::Px` já escala na resolução).
  Spawn perde o teto `max_width 72%`; trilho da barra vira `Percent(100)`.
- Aceite formal ≥640px: capturas headless sem janela a 720×540 e 640×480
  com sincronia aberta (antes sobrepunha painel+molduras; depois contido
  no vão); 800×600 sincronia e 1280×720 de regressão (720p byte-idêntico
  ao do 075).
- Abaixo de 640px o piso de largura pode sobrepor as molduras: limitação
  documentada na spec/evidence, nunca alegada como corrigida. Colisões
  verticais a <540px de altura são pré-existentes e fora do aceite.
- `sim`/`servidor`/`contratos` intocados; nenhuma dependência nova.
- R6 (`taskstoissues`) não executável neste alvo (BF-007): registrado no
  `analyze.md`, sem simulação de issue.
- Baseline append-only: entrada de `specs/078-medidor-estreito/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).

## Errata registrada pela ACR rodada 1 (2026-12-12, append-only)

- Onde a 1ª entrada diz “contida entre painel (direita + 6px)”, leia-se o
  modelo físico corrigido: percentuais resolvem no espaço de UI já
  escalado, logo a largura física é `min(layout·fator, percentual·W)` —
  a fórmula inicial tratava o percentual como px de layout e subestimava
  o painel em ~60px a 640px (medido por pixel nas capturas). Correção:
  painel compacto com teto de 43% (a 800px os 430px de layout ainda
  vencem; regressão zero travada por teste) e a mesma correção no termo
  das molduras. A caixa do medidor a 640px (≈292–437) não mudou; quem
  abriu o vão foi o painel, que termina em ≈286px (medido: 285).
- A guarda de aplicação contínua ganhou a troca de fator como gatilho,
  fechando a descontinuidade de 900px (Δlargura ≤ 0,5px ao cruzar).
- A cláusula “720p byte-idêntico ao do 075” da 1ª entrada está superada:
  a recaptura atual difere em bytes do PNG do 075 (`4700497a…` vs
  `4130c3f9…`, estado de frame); vale “layout visualmente equivalente”
  (README/evidence/validate/STATE já corrigidos).
