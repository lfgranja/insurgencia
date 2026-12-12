# Ciclo 071 — screenshots antes/depois (HUD gráfica)

Par obrigatório de PR de UI/UX (regra em `AGENTS.md`), produzido sem nenhuma janela no display do operador:

| Arquivo | O que mostra | Método (venue) |
|---|---|---|
| `antes.png` | Base `29b5b6b` (pós-070): terreno/ilhas/avatar/alvo, **sem marcadores** novos e sem widgets (câmera 3D apenas) | Headless readback: cópia descartável com Winit desabilitado, `DISPLAY` removido do ambiente, render target 1280×800 + warmup de 600 frames → PPM → PNG. Nenhuma janela criada (log sem “Creating new window”). sha256 `7284b76fc1c5dbc76c01a3bf2b431241e8bb60bcc513353bfb62dae01ef6dc83` |
| `depois.png` | Head do ciclo 071: marcadores (cones de nós, alavancas), painel [Estado]/[Progresso]/[Debug] ordenado, objetivo/prompt, painel de recursos no canto inferior direito com barras Vida/Fôlego e linhas Materiais/Suprimentos | Screenshot API do Bevy (`Screenshot::primary_window`) sob Xvfb próprio dedicado (`:101`, display virtual isolado do operador), frame 90. sha256 `a9ad9380eacfb977f91132dc747d7b44c41402bebd287cbb0c10f22c5880ba12` |

Notas honestas:

- O `antes.png` headless captura só a câmera 3D (render target), sem a UI de texto — assimetria declarada: prova a ausência de marcadores/widgets na base, não o painel textual antigo (coberto pelo inventário do assess do ciclo 070).
- Medidor de sincronia, barra de canalização e mapa M abertos não aparecem no frame idle (ocultos por desenho) — estados interativos seguem [NV] visuais, registrados na evidence do ciclo.
- Originais em `/tmp/opencode/capturas-071/` na máquina do operador (descartáveis); esta pasta é a cópia versionada.
