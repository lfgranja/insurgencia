# Ciclo 078 — screenshots antes/depois (medidor em janelas estreitas)

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** — cópia descartável com Winit desabilitado, `ScheduleRunnerPlugin`,
câmera 2D para render target e `Screenshot::image`; `DISPLAY`/`WAYLAND_DISPLAY`
removidos. A cena 3D não entra no alvo (só UI) — capturas de layout,
declaradamente. “Antes” = binário pré-mudança (layout do 077/075) na mesma
cópia; “depois” = binário deste ciclo. Parâmetros pareados: cenário
`sincronia` aberta, frame 120, mesmas dimensões.

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes-720.png` | 720×540 pré-mudança: medidor sobrepõe painel (esq.) e molduras (dir.) | `15c18c77a47d54d4ce91eb5db6c468de85d804475a4ae5d636616d4ca756dfc6` |
| `depois-720.png` | 720×540 pós-mudança: medidor encolhido no vão painel→molduras (caixa ≈326–517; painel termina ≈320, medido por pixel), sem interseção | `12bd7ecb25c68a584334cf1d6290b22c17463d6b1cb78559e12f5964ebfef545` |
| `antes-640.png` | 640×480 pré-mudança: medidor cobre título do painel e invade as molduras | `db08f47d9ffd2ae4a183b53c900e4bb08bc6e081e05461a5b1939183f2692cc0` |
| `depois-640.png` | 640×480 pós-mudança (piso de aceite): caixa ≈292–437, fora do painel (termina ≈286, medido por pixel) e das molduras (começam ≈443) | `0ed4a92592b520e11820578a8e92f5f2f852737175b6737798cf434df427ccdc` |
| `depois-800.png` | 800×600 sincronia (regressão): geometria idêntica à do 075 (≈353–587) | `28b0d9a2714af525fb344c2c6b16694f5e9b51b30bafb8c92e07b9775c011569` |
| `depois-720p.png` | 1280×720 inicial (regressão): layout visualmente equivalente ao `depois-720.png` do 075 | `4700497a2c378789cc7509dadf90bb51bf56cef53fc646ac3a4c5fd6d680726e` |

## Notas honestas

- Na cópia de captura, `responsivo_escala` lê `CAPTURE_W` como fallback de
  largura na ausência de janela primária (hack só da cópia, não versionado);
  no app real a fonte é `Window::width()`.
- A 720×540 e 640×480 persistem colisões **verticais** pré-existentes
  (slots×minimapa/painel em alturas <540px) — fora do aceite deste ciclo,
  que cobre apenas a caixa do medidor contra painel e molduras.
- Abaixo de 640px de largura o piso de 180px de layout vence e a
  sobreposição com as molduras pode retornar — limitação documentada na
  spec, nunca alegada como corrigida.
- Originais descartáveis em `~/.cache/cap074/out/hl078-*.png`; esta pasta é
  a cópia versionada.
