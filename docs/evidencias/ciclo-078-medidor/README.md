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
| `depois-720.png` | 720×540 pós-mudança: medidor encolhido no vão painel→molduras (caixa ≈326–517), sem interseção | `da7fbdad36119b5c147ffd5bdd001b85337d611e289485169fea434e4e16958e` |
| `antes-640.png` | 640×480 pré-mudança: medidor cobre título do painel e invade as molduras | `db08f47d9ffd2ae4a183b53c900e4bb08bc6e081e05461a5b1939183f2692cc0` |
| `depois-640.png` | 640×480 pós-mudança (piso de aceite): caixa ≈291–437, fora do painel (termina ≈285) e das molduras (começam ≈443) | `5e6f72cc6c070ad6d8f6430b551f404f2872590d431a31e1dc506e0710eb44f4` |
| `depois-800.png` | 800×600 sincronia (regressão): geometria idêntica à do 075 (≈353–587) | `4813f41762e369ecc43a0b3a4c2e6a1f5b81156c8e3a554ac15f9cc945d70c18` |
| `depois-720p.png` | 1280×720 inicial (regressão): byte-idêntico ao `depois-720.png` do 075 | `4130c3f9a1f6a6b3880f123941282349bb364b3939ec7e5aa2684d9a4f7245e8` |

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
