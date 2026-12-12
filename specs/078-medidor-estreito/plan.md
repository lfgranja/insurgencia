# Plan — Medidor em janelas estreitas (078)

Correção direta: decisão enxuta em
`.specify/assessments/medidor-estreito/decision.md` (`Verdict: go`),
desenho do diagnóstico 078 conferido por aritmética.

1. **Lib**: `GeometriaMedidorSincronia { largura_px, translacao_x_px }` +
   `geometria_medidor_sincronia(largura) -> GeometriaMedidorSincronia` +
   constantes `FOLGA_LATERAL_MEDIDOR_PX = 6.0` e
   `LARGURA_MINIMA_MEDIDOR_PX = 180.0`. Cálculo em px físicos, retorno em
   px de layout (divide pelo fator): painel_direita =
   `f·(14+min(430, 0,55W))`, molduras_esquerda = `W − f·(14+min(238, 0,42W))`,
   esquerda = `max(W/2 − f·60, painel_direita + 6)`, largura física =
   `clamp(molduras_esquerda − 6 − esquerda, 180·f, 300·f)`. Testes:
   1280/900 → {300,−150}; 800 → {300,−60} exato; 720/640 caixa dentro do
   vão; 600 → piso 180.
2. **Spawn**: medidor perde `max_width: Percent(72)`; trilho da barra
   `px(280)` → `Val::Percent(100)`.
3. **Sistema**: `responsivo_escala` ganha `Local<f32>` de última largura e
   `Query<&mut Node, With<MedidorSincroniaRaiz>>`; a cada mudança >0,5px
   aplica `node.width = px(largura_px)` e `translation.x = px(translacao)`
   do helper. Os toggles de fator (feed/slots/painel) seguem como estão.
   Sem pré-multiplicação pelo fator (dupla-escala do 075).
4. **Prova**: capturas headless sem janela — antes (binário pré-mudança)
   e depois a 720×540 e 640×480 com sincronia aberta; regressão 800×600
   sincronia e 1280×720 inicial.
5. **Docs**: roadmap/evidence/validate/release/converge + baseline; STATE 078.
