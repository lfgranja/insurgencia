# Evidence — hud-base-sem-debug (072)

Head local da implementação: `feature/072-hud-base-sem-debug` (base
`origin/dev` @ `1bb578f`). Selos: `[EV]` comando+saída observados;
`[NV]` não verificado ao vivo.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| P1 | `cargo test -p insurgencia-cliente --lib` | `20 passed` (inclui `linha_sincronia_hud_cobre_os_quatro_estados_sem_contradizer_o_medidor` e `forma_convertido_difere_alem_da_cor_e_rotulo_marca_interrupcao`) | PASS `[EV]` | — |
| P2 | Screenshot API sob `xvfb-run -a`, frame 90, cópia descartável da feature | Debug recolhido ao abrir; painel delimitado com fundo; sem linhas de recursos no texto; widget com Vida/Fôlego/Materiais/Suprimentos | PASS `[EV]` | `docs/evidencias/ciclo-072-hud/depois.png` (antes: `antes.png`, debug ligado + duplicação) |
| P3 | Preset temporário de sincronia aberta (2 sinais) | Medidor `SINCRONIA 2/3` + texto `sinais 2/3 · 119 ticks` | PASS `[EV]` | `depois-sincronia.png` |
| P4 | Preset temporário de entrada escalonada | Medidor vermelho `SINCRONIA FALHOU` + texto `FALHOU — entrada escalonada (118 ticks); sinalizar agora atrai gás` | PASS `[EV]` | `depois-escalonada.png` |
| P5 | Latch de falha aplicada | Helper puro cobre o estado (teste P1); visual **não** capturado (frame preto descartado) | `[NV]` visual | — |
| P6 | Canalização ativa/interrompida | Rótulo puro testado (P1); preset de canal foi cancelado pelo sim (materiais) e o frame saiu idêntico ao inicial — descartado | `[NV]` visual | — |
| P7 | Preset de mapa aberto | Schematic de ilhas/arestas sobre a tela primária | PASS `[EV]` | `depois-mapa.png` |
| P8 | Viewport 800×600 | Frame preto descartado; nenhuma recaptura após a ordem do operador | `[NV]` | — |
| P9 | `./verify.sh` no head `23160b9` | `ALL STAGES OK` — 233 tests run, 233 passed; clippy pedantic limpo; fmt por último | PASS `[EV]` | — |
| P10 | CI remoto + ACR no PR | `[NV]` até observação ao vivo no head exato do PR | `[NV]` | URL do PR no relatório |

## §venue (ordem do operador)

As capturas do lote inicial foram feitas via Screenshot API sob
`xvfb-run -a` (display virtual). Em seguida o operador ordenou expressamente
não abrir janelas enquanto usa o computador; o loop de recapturas em
background foi **encerrado e verificado sem processos** (`pgrep` limpo) e
nenhuma captura nova foi tentada. Estados P5/P6/P8 ficam `[NV]` por essa
ordem, não por limitação técnica — oportunidade de automação futura:
captura headless por render target (readback sem janela, como o `antes.png`
do ciclo 071), que dispensa display por completo. Tentativas posteriores
estritamente virtuais (Xvfb X11 explícito, `WAYLAND_DISPLAY` removido,
backend Vulkan e GL/software) falham no bug de present-mode do
Bevy 0.20.1 sem DRI3 (`Fallback system failed to choose present mode`,
logs das cópias descartáveis) — nenhuma janela fora do display virtual;
por isso P5/P6/P8 permanecem `[NV]` visuais.

## §gate

- `cargo check -p insurgencia-cliente` → verde `[EV]` (411 crates).
- `cargo clippy -p insurgencia-cliente --all-targets -- -D warnings` →
  `No issues found` `[EV]` (após agrupar flags em `ApresentacaoHud` com
  `#[expect]` justificado e extrair `inserir_estado_hud`).
- `cargo fmt --all` aplicado antes do gate; `./verify.sh` completo no head
  `23160b9` → `ALL STAGES OK`, 233/233 testes `[EV]` (2026-12-12).
