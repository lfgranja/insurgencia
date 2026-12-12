# Test roadmap — mapa-escala (074)

Pré-condições: worktree da feature em `origin/dev` fresca; capturas só
headless (render target, sem janela) ou com consentimento expresso
registrado; nenhum mock.

| Passo | Ação | Resultado esperado | Automatizável? | Superfície |
|---|---|---|---|---|
| P1 | Bisect/variantes na cópia descartável (borda, UiTransform, NoMapa, rótulo, segmentos, Visible explícito) | Causa isolada com contagem de pixels da cor esperada | sim | diagnóstico |
| P2 | Abrir o mapa (`M`) após o fix | Nós com fill por controle + rótulos legíveis + arestas + anel dourado | sim (captura headless) | UI |
| P3 | Estado inicial (mapa fechado) | Nenhum conteúdo do mapa vaza para a tela | sim (captura) | UI |
| P4 | Viewport 800×600 | Sobreposições residuais documentadas (limitação) ou ausência delas | sim (captura) | UI |
| P5 | Canalização por comando legítimo | Barra ativa **ou** recusa demonstrada com causa (`ultima_recusa`/estado) | parcial | UI/sim |
| P6 | `./verify.sh` + CI no head + ACR | `ALL STAGES OK`; checks verdes observados; ACR sem blockers | sim | gate |

Rollback: reverter os commits do ciclo (nenhum estado persistido).
Comportamento preservado: semântica do mapa `M`, layout a 720p, sim/hash.
R6 (`taskstoissues`): não executável (BF-007) — sem issues simuladas.
