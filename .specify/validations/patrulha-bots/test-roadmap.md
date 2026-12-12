# Test roadmap — 080-patrulha-bots

Escopo: FR-080-1..4. Superfícies: lib pura (policy) + captura HUD
headless sem janela. Rollback: reverter os commits do ciclo (bots 7–10
voltam a ficar parados e sem marcadores).

| Passo | Ação | Esperado | Automatizável? | Prova |
|---|---|---|---|---|
| P1 | `cargo nextest run -p insurgencia-cliente --lib -E 'test(patrulha) or test(bots) or test(comandos_bots)'` | Patrulha emite `mover` de ≤0,91m pré-validado; guardas silenciosas; lote sem vazamento p/ líderes; harness de vitória do 077 intacto | sim | saída nextest |
| P2 | Harness de 20 ticks (teste `patrulha_fica_no_quadrado...`) | Bots 7–10 contidos em `|x|≤120,|y|≤90` com posição mudando | sim | teste |
| P3 | Captura headless `--bots` 1280×720 frame 180 × antes (079) | Marcadores 7–10 visíveis no minimapa em deslocamento (64px de cor cada, medido); antes: 0px | sim (cópia descartável) | PNGs em `docs/evidencias/ciclo-080-patrulha/` |
| P4 | Captura sem flag 1280×720 frame 120 | Byte-idêntica ao 720p do 075 (`4130c3f9…`) — nenhum marcador novo | sim | PNG versionado |
| P5 | `./verify.sh` + 5 gates Python | `ALL STAGES OK` | sim | saída do gate |

Fora do roteiro (declarado): patrulha em GUI real (1 decisão/frame ≠ harness
1/tick), avatares 3D dos bots, molduras 4–10.
