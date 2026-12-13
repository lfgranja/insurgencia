# Test roadmap — 086-greve-geral

Escopo: FR-086-1..5. Superfícies: integração do `sim` + lib do cliente +
captura headless da HUD. Rollback: reverter os commits do ciclo (token
sai da whitelist; campos somem do hash; fileira volta a 7 slots).

| Passo | Ação | Esperado | Automatizável? | Prova |
|---|---|---|---|---|
| P1 | `cargo test -p insurgencia-sim --test simulacao greve` | Cast atribui 180/240+sinal; guardas (25m/Fôlego/recarga/nível/silêncio); freeze PNJ com retomada; freeze armadilha com retomada; forjado não aplica; hash | sim | saída do teste |
| P2 | `cargo test -p insurgencia-sim -p insurgencia-servidor`; `cargo nextest run -p insurgencia-cliente --lib` | Regressões (rumores, alavancas, bots) + rótulo/feed, helper de visibilidade e geometria 680px verdes; contagens 21/17 | sim | saída dos testes |
| P3 | Headless `--bots` frame 90 1280×720: antes (base) × depois (cast no cenário) | Depois: 8º slot `U Greve <n>t`; antes: 7 slots | sim (cópia descartável) | PNGs em `docs/evidencias/ciclo-086-greve/` |
| P4 | `./verify.sh` + 5 gates Python | `ALL STAGES OK` | sim | saída do gate |

Fora do roteiro (declarado): texto do feed no frame (sinal consumido
antes), cena 3D composta, resize em GUI real, torres (inexistentes).
