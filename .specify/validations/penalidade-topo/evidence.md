# Evidence — penalidade-topo (081)

Head: `feature/081-penalidade-topo` (base `origin/dev` @ `70df576`). Selos:
`[EV]` comando+saída; `[NV]` não verificado ao vivo.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| P1 | `cargo nextest run -p insurgencia-sim -E 'test(penalidade)'` | 3 passed: dobra com 2º aliado (sinal + hash muda), solo/equipe/latch, captura desativa | PASS `[EV]` | — |
| P2 | `cargo nextest run -p insurgencia-sim -E 'test(alavanca) or test(sequencia)'` | 4 passed (incl. sequência correta e captura solo do 063) | PASS `[EV]` | — |
| P3 | `cargo nextest run -p insurgencia-cliente --lib -E 'test(rotulo_evento)'` | 1 passed (rótulo `penalidade_topo:1` nomeado) | PASS `[EV]` | — |
| P4 | Headless debug aberto `--bots` frame 120: antes (080) × depois | Antes `PNJs: 4`; depois `PNJs: 8` + `Sinais: 1`; sem flag depois também 8 (local+dummy já são 2 aliados) | PASS `[EV]` | `docs/evidencias/ciclo-081-penalidade/{antes-4,depois-8,depois-sem-bots}.png` |
| P5 | `./verify.sh` + 5 gates Python + ACR | Local: `ALL STAGES OK` `[EV]`; 5/5 gates PASS `[EV]`; ACR: ver relatório do PR | PASS local `[EV]` | PR (URL no relatório) |

## §venue

Capturas headless sem janela (Winit desabilitado, render target +
`Screenshot::image`, `DISPLAY`/`WAYLAND_DISPLAY` removidos), cópia
descartável com cenário de captura que abre o debug (não versionado).
Nenhuma janela foi aberta no display do operador neste ciclo.
