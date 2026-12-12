# Evidence — medidor-estreito (078)

Head: `feature/078-medidor-estreito` (base `origin/dev` @ `0e100d1`). Selos:
`[EV]` comando+saída; `[NV]` não verificado ao vivo.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| P1 | `cargo nextest run -p insurgencia-cliente --lib -E 'test(geometria_medidor)'` | 2 passed: regressão exata a 800px `{300,−60}` + ≥900 `{300,−150}`; caixa dentro do vão (folga ≥6px) a 640/720/786/800/899; piso 180px a 600 | PASS `[EV]` | — |
| P2 | Aritmética das caixas (nos próprios testes) | esquerda ≥ painel+6 e direita ≤ molduras−6 para 640≤W<900; 720: ≈326–517; 640: ≈291–437 | PASS `[EV]` cálculo | — |
| P3 | Headless sincronia aberta: antes (pré-mudança) × depois a 720×540 e 640×480 | Antes: medidor sobre painel+molduras. Depois: medidor contido no vão, sem interseção com painel nem molduras | PASS `[EV]` | `docs/evidencias/ciclo-078-medidor/{antes-720,depois-720,antes-640,depois-640}.png` |
| P4 | Regressão headless 800×600 sincronia + 1280×720 inicial | 800: geometria do 075 preservada; 720p: PNG byte-idêntico ao do 075 (`4130c3f9…`) | PASS `[EV]` | `depois-800.png`, `depois-720p.png` |
| P5 | `./verify.sh` + 5 gates Python + ACR | Local: `ALL STAGES OK` `[EV]`; 5/5 gates PASS `[EV]`; ACR: ver relatório do PR | PASS local `[EV]` | PR (URL no relatório) |

## §venue

Todas as capturas são headless sem janela (Winit desabilitado, render
target + `Screenshot::image`, `DISPLAY`/`WAYLAND_DISPLAY` removidos).
Na cópia descartável, o sistema responsivo lê `CAPTURE_W` como fallback
de largura na ausência de janela primária (hack só da cópia, não
versionado); no app real a fonte é `Window::width()`. Nenhuma janela foi
aberta no display do operador neste ciclo.
