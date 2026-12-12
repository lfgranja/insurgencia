# Test roadmap — 081-penalidade-topo

Escopo: FR-081-1..4. Superfícies: `sim` (integração) + lib do cliente
(rótulo) + captura HUD headless. Rollback: reverter os commits do ciclo
(o campo some do estado/hash; nenhum dado persistido).

| Passo | Ação | Esperado | Automatizável? | Prova |
|---|---|---|---|---|
| P1 | `cargo nextest run -p insurgencia-sim -E 'test(penalidade)'` | 3 testes: dobra com 2º aliado; solo/equipe/latch; captura desativa | sim | saída nextest |
| P2 | Regressão das alavancas: `-E 'test(alavanca) or test(sequencia)'` | Sequência solo e captura inalteradas | sim | saída nextest |
| P3 | Rótulo no feed: `cargo nextest run -p insurgencia-cliente --lib -E 'test(rotulo_evento)'` | `penalidade_topo:1` → texto nomeado | sim | teste |
| P4 | Captura headless debug aberto `--bots` frame 120: antes (080) × depois | Depois `PNJs: 8`/`Sinais: 1`; antes `PNJs: 4` | sim (cópia descartável) | PNGs em `docs/evidencias/ciclo-081-penalidade/` |
| P5 | `./verify.sh` + 5 gates Python | `ALL STAGES OK` | sim | saída do gate |

Fora do roteiro (declarado): malhas 3D dos guardas extras (só contagem/ataques
no `sim`), despawn ao sair da ilha, rede.
