# Plan — Geometria vertical em janelas baixas (079)

Correção direta: decisão enxuta em
`.specify/assessments/vertical-baixa/decision.md` (`Verdict: go`),
desenho do diagnóstico 079 com emenda de escopo (teto calculado só para
H<600; H≥600 preserva os tetos atuais de 58%/92%).

1. **Lib**: `GeometriaVerticalJanela` + `geometria_vertical_janela(largura, altura)`
   + constantes `ALTURA_MINIMAPA_LAYOUT_PX = 188`, `ALTURA_MINIMAPA_BAIXA_LAYOUT_PX = 132`,
   `ALTURA_SLOTS_LAYOUT_PX = 56`. Modelo físico: tamanhos/offsets =
   layout·fator; percentuais como `min(layout·fator, pct·dimensão)`.
   Obstáculo do painel (só H<600): topo do minimapa sempre; topo dos
   slots só se houver sobreposição horizontal painel×slots.
   Testes: regressões exatas (1280×720, 800×600) + intervalos físicos
   sem interseção e folga ≥8px para W∈{640,720,900,1280}×H∈{480,540,599}.
2. **Spawn**: marcador `RaizMinimapa` na raiz do minimapa.
3. **Sistema**: `responsivo_escala` lê `Window::height`, guarda
   `Local<(f32,f32)>` (W,H), reaplica em Δ>0,5px ou troca de fator:
   `height` do minimapa, `bottom` dos slots, `max_height` do painel a
   partir do helper. Os demais toggles do fator permanecem.
4. **Prova**: capturas headless sem janela antes/depois 720×540 e 640×480
   (sincronia aberta) + regressões 800×600 sincronia e 1280×720 inicial.
5. **Docs**: roadmap/evidence/validate/release/converge + baseline; STATE 079.
