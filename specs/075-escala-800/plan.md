# Plan — Escala responsiva 800px (075)

Correção direta (80/20 §4), sem assess completo: decisão enxuta em
`.specify/assessments/escala-800/decision.md`.

1. **Lib**: `fator_escala_responsiva(largura: f32) -> f32` puro
   (`< 900 → 0.78`, senão `1.0`) + testes de fronteira (899/900/1280).
2. **Sistema**: `responsivo_escala` lê `Query<&Window, With<PrimaryWindow>>`,
   ajusta `ResMut<UiScale>` e as translações Px de centragem do medidor
   (`-150 × fator`) e do mapa de rotas (`-280 × fator`) quando o fator
   muda. Registrado no início da segunda cadeia `Update`.
3. **Prova**: aritmética das caixas a 800px com fator 0,78 (painel
   430px→335; minimapa 264px→206; slots 512px→400; feed 420px→328;
   molduras 238px→186; recursos ~238px→186; medidor 300px→234) +
   capturas headless a 800×600 e 1280×720.
4. **Docs**: tasks do 074 marcadas; converge/validate/release/STATE do 075.
