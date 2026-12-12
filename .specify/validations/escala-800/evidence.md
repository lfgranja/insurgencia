# Evidence — escala-800 (075)

Head: `feature/075-escala-800` (base `origin/dev` @ `c603a3b`). Selos:
`[EV]` comando+saída; `[NV]` não verificado ao vivo.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| P1 | `cargo test -p insurgencia-cliente --lib` | 25 passed, incl. `fator_escala_responsiva_reduz_abaixo_de_900px` (899→0,78; 900/1280→1,0) | PASS `[EV]` | — |
| P2 | Headless 800×600 (render target, cópia descartável) | Modo compacto: feed oculto, slots elevados ao centro, painel com teto — zero interseção entre caixas primárias na captura | PASS `[EV]` | `docs/evidencias/ciclo-075-escala/depois-800.png` (antes: `antes-800.png` do 074) |
| P2b | Headless 800×600 com sincronia aberta (preset) | Medidor deslocado à direita no compacto: barra verde medida por pixels x361–587 (caixa ≈353–587), painel termina em ≈346 (14×0,78 + 430×0,78) — sem interseção medidor×painel | PASS `[EV]` | `depois-800-sincronia.png` |
| P3 | Headless 1280×720 | Layout do 074 inalterado (feed visível, slots embaixo, minimapa/recursos nas posições de sempre) | PASS `[EV]` | `depois-720.png` |
| P4 | Aritmética a 800px (fator 0,78) | Painel 430px→335px de largura, altura limitada a 58% (348px); minimapa 264px→206px; slots 512px→400px elevados (bottom 210px→164px); feed oculto; molduras 238px→186px; recursos ~238px→186px — nenhuma interseção entre caixas primárias | PASS `[EV]` cálculo + P2 | — |
| P5 | `./verify.sh` + CI + ACR | Local: `ALL STAGES OK` (237 testes no head pré-docs; revalidado no head final) `[EV]`; CI/ACR: ver relatório do PR | PASS local `[EV]` | PR (URL no relatório) |

## §venue

Todas as capturas são headless sem janela (Winit desabilitado, render
target + `Screenshot::image`, `DISPLAY`/`WAYLAND_DISPLAY` removidos).
Na cópia descartável, o sistema responsivo lê `CAPTURE_W` como fallback
de largura na ausência de janela primária (hack só da cópia, não
versionado); no app real a fonte é `Window::width()`. Nenhuma janela foi
aberta no display do operador neste ciclo.
