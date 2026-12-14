# Test roadmap — 087-carga-piquete

Escopo: FR-087-1..5. Superfícies: integração do `sim` + lib do cliente +
servidor CLI + captura headless da HUD. Rollback: reverter os commits do
ciclo (token sai da whitelist; campos somem do hash; fileira volta a 8
slots/680px).

| Passo | Ação | Esperado | Automatizável? | Prova |
|---|---|---|---|---|
| P1 | `cargo test -p insurgencia-sim --test simulacao carga` (e `lentidao`/hash) | Cast desloca+empurra no corredor ≤1,5 m; guardas (alcance/origem/Fôlego/recarga/nível/silêncio/NaN); lentidão limita `mover` ×0,85 e expira; hash cobre recarga/lentidão | sim | saída do teste |
| P2 | `cargo test -p insurgencia-sim -p insurgencia-servidor -p insurgencia-contratos -p insurgencia-exportacao -p insurgencia-metricas`; `cargo test -p insurgencia-cliente --lib` | Regressões verdes; contagens 22/18 no servidor; destino puro, rótulo do feed e geometria 764px verdes na lib | sim | saída dos testes |
| P3 | Headless `--bots` frame 90 1280×720: antes (base `d96d17d`) × depois (cast no cenário descartável) | Depois: 9º slot `X Carga <n>t` + evento no feed; antes: 8 slots `pronta` | sim (cópia descartável) | PNGs em `docs/evidencias/ciclo-087-carga/` |
| P4 | `./verify.sh` + 5 gates Python | `ALL STAGES OK` | sim | saída do gate |

Fora do roteiro (declarado): cena 3D composta, resize/HiDPI em GUI real,
uso pelos bots locais, empurrão em PNJs (limitação da spec FR-087-2).
