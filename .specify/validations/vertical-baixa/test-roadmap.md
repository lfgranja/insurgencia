# Test roadmap — 079-vertical-baixa

Escopo: FR-079-1..4. Superfícies: lib pura (geometria vertical) + captura
HUD headless sem janela. Rollback: reverter os commits do ciclo (geometria
vertical volta aos valores constantes atuais).

| Passo | Ação | Esperado | Automatizável? | Prova |
|---|---|---|---|---|
| P1 | `cargo nextest run -p insurgencia-cliente --lib -E 'test(geometria_vertical)'` | Regressões exatas (1280×720, 800×600, 900×720); faixa 480≤H<600 sem interseção painel/minimapa/slots com folga ≥8px | sim | saída nextest |
| P2 | Aritmética das caixas físicas (nos próprios testes) | slots_top ≤ minimapa_top quando cruzam em x; painel com ≥8px ao obstáculo | sim | cálculo nos testes |
| P3 | Capturas headless sincronia aberta: antes (pré-mudança) × depois a 720×540 e 640×480 | Depois: slots entre minimapa e painel sem cruzar nenhum dos dois; minimapa mais baixo | sim (cópia descartável) | PNGs em `docs/evidencias/ciclo-079-vertical/` |
| P4 | Regressão: capturas 800×600 sincronia + 1280×720 inicial | Geometria idêntica à do 078 | sim | PNGs versionados |
| P5 | `./verify.sh` + 5 gates Python | `ALL STAGES OK` | sim | saída do gate |

Fora do roteiro (declarado): alturas <480px, mapa de rotas, resize em GUI real.
