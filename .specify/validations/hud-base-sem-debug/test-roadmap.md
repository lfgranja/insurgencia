# Test roadmap — hud-base-sem-debug (072)

Pré-condições: worktree da feature em `origin/dev` fresca; nenhuma janela
no display do operador (capturas só via Screenshot API em display virtual
ou readback headless; após a ordem expressa do operador neste ciclo,
nenhuma captura nova — estados faltantes ficam `[NV]`).

| Passo | Ação | Resultado esperado | Automatizável? | Superfície |
|---|---|---|---|---|
| P1 | `cargo test -p insurgencia-cliente --lib` | Helpers puros novos verdes (linha de sincronia 4 estados, forma do convertido, rótulo de interrupção) | sim | lib |
| P2 | Abrir o cliente (captura inicial) | Debug recolhido; painel delimitado com fundo; recursos só no widget; fontes ≥18px | sim (captura) | UI |
| P3 | Sinalizar sincronia (2 pares) e capturar | Medidor `2/3` + linha textual coerente com ticks restantes | sim (captura c/ preset) | UI |
| P4 | Provocar entrada escalonada e capturar | Medidor vermelho `FALHOU` + texto `FALHOU — entrada escalonada…atrai gás` concordando | sim (captura c/ preset) | UI |
| P5 | Aplicar a falha (sinalizar no escalonado) | Latch de falha visível 45 ticks no instante do gás (texto = medidor) | sim (teste puro do helper; visual `[NV]`) | UI/lib |
| P6 | Iniciar canalização e interromper | Barra sobre o avatar + rótulo `INTERROMPIDA` no progresso ao cancelar | parcial (teste puro do rótulo; visual `[NV]`) | UI/lib |
| P7 | Abrir mapa (`M`) | Schematic de ilhas/arestas sobre a tela primária | sim (captura) | UI |
| P8 | Viewport 800×600 | Sem overflow cortando conteúdo primário | sim (captura) — `[NV]` neste ciclo | UI |
| P9 | `./verify.sh` | `ALL STAGES OK` (check → clippy pedantic → testes → fmt por último) | sim | gate |
| P10 | CI remoto no head do PR + ACR independente | checks `gates`/`rust` verdes observados; ACR sem blockers | sim | remoto |

Rollback: reverter os commits do ciclo (nenhum estado persistido, nenhuma
migração). R6 (`taskstoissues`): não executável (BF-007) — sem issues
simuladas; rastreabilidade por `T###` nas tasks/commits/PR.
