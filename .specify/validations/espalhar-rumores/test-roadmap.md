# Test roadmap — 084-espalhar-rumores

Escopo: FR-084-1..5. Superfícies: integração do `sim` (molde análise) +
captura headless da HUD. Rollback: reverter os commits do ciclo (a ação
some do token/validade; PNJs voltam a mirar só jogadores).

| Passo | Ação | Esperado | Automatizável? | Prova |
|---|---|---|---|---|
| P1 | `cargo test -p insurgencia-sim --test simulacao espalhar_rumores` + `hash_estado_cobre_espalhar` | Área 120 (elite 60), raio inclusivo, recarga 480, guardas, fase de ataque sem jogador ferido, expiração, hash | sim | saída do teste |
| P2 | Regressões: `cargo test -p insurgencia-sim -p insurgencia-servidor` + lib do cliente | Alavancas (081), bots (077/080) e contagens de whitelist (20 tokens/16 com destino) verdes | sim | saída dos testes |
| P3 | Headless `--bots` frame 90 1280×720: antes (base) × depois (cast no cenário) | Depois: 7º slot `Z Rumores <n>t` com barra; antes: 6 slots | sim (cópia descartável) | PNGs em `docs/evidencias/ciclo-084-rumores/` |
| P4 | `./verify.sh` + 5 gates Python | `ALL STAGES OK` | sim | saída do gate |

Fora do roteiro (declarado): cena 3D composta (confusão sem marca visual
própria nos cones), resize em GUI real, elite semeada de fábrica (só campo),
silêncio bloqueando a ação (molde da análise).
