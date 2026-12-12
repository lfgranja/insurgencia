# Test roadmap — 082-pnj-dinamicos

Escopo: FR-082-1..4. Superfícies: lib pura (decisão) + captura 3D+UI
headless sem janela. Rollback: reverter os commits do ciclo (extras voltam
a existir só no `sim`/debug, como no 081).

| Passo | Ação | Esperado | Automatizável? | Prova |
|---|---|---|---|---|
| P1 | `cargo nextest run -p insurgencia-cliente --lib -E 'test(marcadores_pnj)'` | Spawn/despawn/vazios corretos e ordenados | sim | saída nextest |
| P2 | Headless `--bots` debug aberto frame 120 com câmera 3D no alvo: antes (081) × depois | Depois: cones extras junto às alavancas; antes: ausentes | sim (cópia descartável) | PNGs em `docs/evidencias/ciclo-082-pnj/` |
| P3 | Diff auditado | Só `crates/cliente` (+docs); `sim` intocado | sim | `git diff --stat` |
| P4 | `./verify.sh` + 5 gates Python | `ALL STAGES OK` | sim | saída do gate |

Fora do roteiro (declarado): pose/animação dos cones (sync estático já
cuida), molduras de bots, resize em GUI real.
