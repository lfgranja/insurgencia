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
