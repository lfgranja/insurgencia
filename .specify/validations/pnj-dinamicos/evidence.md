# Evidence — pnj-dinamicos (082)

Head: `feature/082-pnj-dinamicos` (base `origin/dev` @ `f0b6b04`). Selos:
`[EV]` comando+saída; `[NV]` não verificado ao vivo.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| P1 | `cargo nextest run -p insurgencia-cliente --lib -E 'test(marcadores_pnj)'` | 1 passed: spawn/despawn/vazios da decisão pura | PASS `[EV]` | — |
| P2 | `cargo clippy -p insurgencia-cliente --all-targets -- -D warnings` | No issues found | PASS `[EV]` | — |
| P3 | Headless 3D+UI `--bots` debug aberto frame 120: antes (081) × depois | Depois: cones extras visíveis junto às alavancas (recorte); antes: ausentes com `PNJs: 8` no debug | PASS `[EV]` | `docs/evidencias/ciclo-082-pnj/{antes-3d,depois-3d,antes-recorte,depois-recorte}.png` |
| P4 | Diff do ciclo | Só `crates/cliente` (+docs/evidence); `sim`/`servidor`/`contratos` intocados | PASS `[EV]` | — |
| P5 | `./verify.sh` + 5 gates Python + ACR | Local: `ALL STAGES OK` `[EV]`; 5/5 gates PASS `[EV]`; ACR: ver relatório do PR | PASS local `[EV]` | PR (URL no relatório) |

## §venue

Capturas headless sem janela (Winit desabilitado, `Screenshot::image`
do render target, `DISPLAY`/`WAYLAND_DISPLAY` removidos), cópia
descartável com a câmera 3D redirecionada ao mesmo alvo (ordem −1, UI
por cima sem limpar) e cenário que abre o debug — truques só da cópia,
não versionados. Nenhuma janela aberta no display do operador neste ciclo.
