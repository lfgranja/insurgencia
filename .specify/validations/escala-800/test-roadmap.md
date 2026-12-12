# Test roadmap — escala-800 (075)

Pré-condições: worktree da feature em `origin/dev` fresca; capturas só
headless (render target, sem janela).

| Passo | Ação | Resultado esperado | Automatizável? | Superfície |
|---|---|---|---|---|
| P1 | `cargo test -p insurgencia-cliente --lib` | `fator_escala_responsiva` verde nas fronteiras 899/900/1280 | sim | lib |
| P2 | Janela 800×600 (captura headless) | Modo compacto: feed oculto, slots elevados, painel com teto 58%, zero interseção entre caixas primárias | sim | UI |
| P3 | Janela 1280×720 (captura headless) | Layout do 074 inalterado (feed visível, slots embaixo, painel sem teto aplicado) | sim | UI |
| P4 | Aritmética das caixas a 800px com fator 0,78 | Painel ≤444px fundo; minimapa topo ≥439px-equivalentes sem interseção | sim | cálculo |
| P5 | `./verify.sh` + CI no head + ACR | `ALL STAGES OK`; checks verificados; ACR sem blockers | sim | gate |

Rollback: reverter os commits do ciclo. Comportamento preservado:
layout a ≥900px idêntico ao 074. R6 não executável (BF-007).
