# Plan — Escala responsiva 800px (075)

Correção direta (80/20 §4), sem assess completo: decisão enxuta em
`.specify/assessments/escala-800/decision.md`.

1. **Lib**: `fator_escala_responsiva(largura: f32) -> f32` puro
   (`< 900 → 0.78`, senão `1.0`) + testes de fronteira (899/900/1280).
2. **Sistema**: `responsivo_escala` lê `Query<&Window, With<PrimaryWindow>>`,
   ajusta `ResMut<UiScale>` quando o fator muda. Translações Px de
   centragem ficam **constantes** (`Val::Px` já é escalado pelo `UiScale`
   na resolução — multiplicar pelo fator aplicaria duas vezes, ACR
   rodada 1); no compacto o medidor só desloca para a direita do painel
   (`-60px` → borda em 353px a 800px). Registrado no início da segunda
   cadeia `Update`.
3. **Prova**: aritmética das caixas a 800px com fator 0,78 (painel
   430px→335; minimapa 264px→206; slots 512px→400; feed 420px→328;
   molduras 238px→186; recursos ~238px→186; medidor 300px→234) +
   capturas headless a 800×600 e 1280×720.
4. **Docs**: tasks do 074 marcadas; converge/validate/release/STATE do 075.
