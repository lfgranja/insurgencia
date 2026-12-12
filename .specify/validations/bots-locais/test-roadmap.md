# Test roadmap — 077-bots-locais

Escopo: FR-077-1..5. Superfície: lib pura (sem janela) + captura HUD
headless sem janela. Rollback: reverter os commits do ciclo (sem flag =
comportamento anterior intacto).

| Passo | Ação | Esperado | Automatizável? | Prova |
|---|---|---|---|---|
| P1 | `cargo nextest run -p insurgencia-cliente --lib` (testes `comandos_bots_*`/`bots_*`) | Policy: silêncio antes do nível 3/fora do Nó/já-agiu; 1 comando válido nas fronteiras | sim | saída nextest |
| P2 | Harness tick-a-tick da lib até desfecho | `Vitoria` em <4000 ticks; 2ª execução com mesmo `hash_estado()` e tick | sim | teste `bots_vencem_*` |
| P3 | Diff auditado | Zero toque em `crates/sim`, `crates/servidor`, `crates/contratos`; sem dependência nova | sim | `git diff --stat` |
| P4 | Captura headless 1280×720 sem `--bots` × com `--bots` (render target, cópia descartável, frame 120) | Sem flag: layout do 075. Com flag: linha `Bots locais: 7 (espelho, sem rede)` visível, sem quebra de layout | sim (script da cópia) | PNGs em `docs/evidencias/ciclo-077-bots/` |
| P5 | `./verify.sh` + 5 gates Python | `ALL STAGES OK` | sim | saída do gate |

Fora do roteiro (declarado): paridade de hash com CLI (lote pré-validado),
prova de rede, custo de frame em GUI real `[NV]`.
