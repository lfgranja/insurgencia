# Ciclo 079 — screenshots antes/depois (geometria vertical)

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** — cópia descartável com Winit desabilitado, `ScheduleRunnerPlugin`,
câmera 2D para render target e `Screenshot::image`; `DISPLAY`/`WAYLAND_DISPLAY`
removidos. A cena 3D não entra no alvo (só UI) — capturas de layout,
declaradamente. “Antes” = binário do ciclo 078 (mesma cópia, antes deste
ciclo); “depois” = binário deste ciclo. Parâmetros pareados: cenário
`sincronia` aberta (exceto 720p inicial), frame 120, mesmas dimensões.

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes-720.png` | 720×540 pré-mudança: slots elevados cruzam painel e topo do minimapa | `2ddc29ca14411861b20265d6eb4111cb490dffbe3314d0de43b57075b67405e8` |
| `depois-720.png` | 720×540 pós-mudança: minimapa mais baixo (132px layout), slots contidos entre painel e minimapa, sem cruzamentos | `a218f51f29768e1441b9396860f620ea10846542b26c2080d668c0521e61a988` |
| `antes-640.png` | 640×480 pré-mudança: slots sobre o painel e o minimapa cobre a fileira | `47a0485f7ee685bb841687da0ddd668c1bc1b388ef07e38e9cf8d4b4bc6a1830` |
| `depois-640.png` | 640×480 pós-mudança (piso de aceite): caixas separadas — painel, slots e minimapa sem interseção | `6157c683b0ad4db522b8fb25608492ffe044fa0866e6ed8982227b2d03763298` |
| `depois-800.png` | 800×600 sincronia (regressão): geometria vertical idêntica à do 078 | `5ba0b5e38fd094cea53b3b235c429b7163702ad4c470a5294ce40e4843a0b01e` |
| `depois-720p.png` | 1280×720 inicial (regressão): byte-idêntico ao `depois-720.png` do ciclo 075 | `4130c3f9a1f6a6b3880f123941282349bb364b3939ec7e5aa2684d9a4f7245e8` |

## Notas honestas

- Na cópia de captura, `responsivo_escala` lê `CAPTURE_W`/`CAPTURE_H` como
  fallback de dimensões na ausência de janela primária (hack só da cópia,
  não versionado); no app real a fonte é `Window::width()/height()`.
- A 640×480 o texto do painel continua cortado no teto (conteúdo maior
  que a caixa) — pré-existente, fora do aceite (que cobre caixas, não o
  conteúdo clipado); a dica completa segue no debug. Folga medida por
  pixel: a borda da caixa do painel termina em y276 e a fileira começa em y285 (gap ≈9px).
- Abaixo de 480px de altura as caixas podem voltar a se cruzar —
  limitação documentada na spec, nunca alegada como corrigida.
- Originais descartáveis em `~/.cache/cap074/out/hl079-*.png`; esta pasta é
  a cópia versionada.
