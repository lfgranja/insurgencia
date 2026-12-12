# Ciclo 070 — screenshots antes/depois (HUD e indicadores)

Capturas do cliente Bevy demonstrando a entrega do ciclo 070 (PR #98), exigidas para PRs que alteram UI/UX/design de interface.

| Arquivo | O que mostra | Método (venue) |
|---|---|---|
| `antes.png` | Cena na base `fa7d06b` (pré-070): terreno, 4 ilhas, avatar e cone do alvo — **sem marcadores** de nós/alavancas/PNJs/ponto e sem painel de indicadores | Renderização **headless** (Winit desabilitado em cópia descartável): câmera para textura 1280×800 + readback GPU → PPM → PNG. Nenhuma janela criada. sha256 `5b9ee6add123d42c00c42cc6f9f3d9f72e42c41defff264a72e721754e38a7b6` |
| `depois.png` | Head do ciclo 070 (pré-correção de ordenação): marcadores visíveis (cones de nós, alavancas), HUD com objetivo/prompt/barras | Screenshot API do Bevy (`Screenshot::primary_window`) sob Xvfb próprio `:99` (display virtual isolado). sha256 `e2d5952ef0fd95328bf7e89de016ac6eac984de1cae3e4e21ca8df42e2b563a5` |
| `depois-ordenado.png` | Pós-correção de ordenação dos blocos ([Estado]/[Progresso]/[Debug]): marcadores, objetivo, prompt e barras corretos; terreno fora do enquadramento neste frame | Screenshot API sob Xvfb próprio `:100`. sha256 `64beea539a5e47a2eb5534a1b1f3ac021133f0ef662e936826d13f842265d7d1` |

Notas de método e honestidade:

- O `antes.png` headless captura só a câmera 3D (render target), sem a UI de texto — assimetria declarada: ele prova a ausência de marcadores na cena pré-070, não o painel textual antigo (coberto por inventário de código no assess).
- Em `depois.png` o cabeçalho `[Debug]` aparece no meio do bloco de estado — defeito corrigido no commit `4955cd6` e visível corrigido em `depois-ordenado.png`.
- Nenhuma captura foi feita no display do operador (`:0`): regra de venue registrada no `AGENTS.md` (capturas apenas virtuais/headless).
- Os PNGs de origem ficam em `/tmp/opencode/capturas-070/` na máquina do operador (descartáveis); esta pasta é a cópia versionada.
