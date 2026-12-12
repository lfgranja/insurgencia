# Test roadmap — 078-medidor-estreito

Escopo: FR-078-1..4. Superfícies: lib pura (geometria) + captura HUD
headless sem janela (sincronia aberta). Rollback: reverter os commits do
ciclo (geometria volta a ser constante do spawn).

| Passo | Ação | Esperado | Automatizável? | Prova |
|---|---|---|---|---|
| P1 | `cargo nextest run -p insurgencia-cliente --lib -E 'test(geometria_medidor)'` | 800px exato {300,−60}; 640/720/786/899 dentro do vão com folga ≥6px; 600 no piso 180 | sim | saída nextest |
| P2 | Aritmética das caixas (mesmos testes) | esquerda ≥ painel+6 e direita ≤ molduras−6 para 640≤W<900 | sim | cálculo nos testes |
| P3 | Capturas headless sincronia aberta: antes (pré-mudança) × depois a 720×540 e 640×480 | Depois: medidor sem tocar painel nem molduras; antes: sobreposição visível | sim (cópia descartável) | PNGs em `docs/evidencias/ciclo-078-medidor/` |
| P4 | Regressão: captura 800×600 sincronia + 1280×720 inicial | Geometria equivalente ao 075/077 | sim | PNGs versionados |
| P5 | `./verify.sh` + 5 gates Python | `ALL STAGES OK` | sim | saída do gate |

Fora do roteiro (declarado): larguras <640px (limitação documentada),
colisões verticais a <540px de altura (pré-existentes), resizing em GUI real.
