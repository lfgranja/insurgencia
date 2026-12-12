# Analyze — Medidor em janelas estreitas (078) [read-only]

- Cobertura: FR-078-1→T002 · FR-078-2→T003 · FR-078-3→T002/T004 ·
  FR-078-4→T002/T004. Sem FR órfã.
- Constituição I (determinismo): helper puro sobre constantes de layout
  já existentes; nenhuma aleatoriedade/relógio; sim intocado.
- Dupla-escala (incidente do 075): o retorno do helper é em px de layout
  e o sistema **não** pré-multiplica pelo fator — `Val::resolve` já escala.
  Teste de 800px exato ({300,−60}) trava a regressão.
- Risco: aplicar geometria a cada frame de resize — mitigado por guarda
  de mudança >0,5px em `Local<f32>` (idempotente, sem churn de layout).
- Abaixo de 640px a sobreposição pode retornar pelo piso de 180px:
  limitação declarada na spec/validate, nunca verde fabricado.
- Colisões verticais a <540px de altura são pré-existentes (077/075) e
  ficam fora do aceite deste ciclo, nomeadas no evidence.
- R6 não executável (BF-007): registrar, nunca simular.
- Sem inconsistência bloqueante; seguir para implement.
