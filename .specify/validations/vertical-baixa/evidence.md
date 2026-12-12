# Evidence — vertical-baixa (079)

Head: `feature/079-vertical-baixa` (base `origin/dev` @ `96ecf7d`). Selos:
`[EV]` comando+saída; `[NV]` não verificado ao vivo.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| P1 | `cargo nextest run -p insurgencia-cliente --lib -E 'test(geometria)'` | 4 passed: regressões exatas (1280×720, 800×600, 900×720) + faixa 480≤H<600 sem interseções (folga ≥8px ao obstáculo) | PASS `[EV]` | — |
| P2 | Aritmética das caixas físicas (nos próprios testes) | slots acima do topo do minimapa quando cruzam em x; painel com ≥8px ao obstáculo mais alto (minimapa/slots) para W∈{640,720,900,1280}×H∈{480,540,599} | PASS `[EV]` cálculo | — |
| P3 | Headless sincronia aberta: antes (078) × depois a 720×540 e 640×480 | Antes: slots cruzam painel/minimapa. Depois: minimapa reduzido (132px), slots contidos entre painel e minimapa, sem cruzamentos de caixa | PASS `[EV]` | `docs/evidencias/ciclo-079-vertical/{antes-720,depois-720,antes-640,depois-640}.png` |
| P4 | Regressão headless 800×600 sincronia + 1280×720 inicial | 800×600: geometria vertical do 078 preservada; 720p: PNG byte-idêntico ao do 075 (`4130c3f9…`) | PASS `[EV]` | `depois-800.png`, `depois-720p.png` |
| P5 | `./verify.sh` + 5 gates Python + ACR | Local: `ALL STAGES OK` `[EV]`; 5/5 gates PASS `[EV]`; ACR: ver relatório do PR | PASS local `[EV]` | PR (URL no relatório) |

## §venue

Todas as capturas são headless sem janela (Winit desabilitado, render
target + `Screenshot::image`, `DISPLAY`/`WAYLAND_DISPLAY` removidos).
Na cópia descartável, o sistema responsivo lê `CAPTURE_W`/`CAPTURE_H`
como fallback de dimensões na ausência de janela primária (hack só da
cópia, não versionado); no app real a fonte é `Window::width()/height()`.
Nenhuma janela foi aberta no display do operador neste ciclo.
