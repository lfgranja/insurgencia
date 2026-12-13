# Analyze — Agitador R: Greve Geral (086) [read-only]

- Cobertura: FR-086-1→T002 · FR-086-2→T002/T003 · FR-086-3→T003 ·
  FR-086-4→T003/T005 · FR-086-5→T002/T005. Sem FR órfã.
- Constituição I (determinismo): atribuição/decay/freeze são funções
  puras do estado do tick, iteração em `BTreeMap`; campos novos ao fim
  dos registros no hash — mundos sem a ação mudam de hash só pelo formato.
- Risco principal: freeze tocar cadência de jogador por engano — o skip
  é só em `fase_ataque_pnjs`/`avancar_armadilhas` (subsistemas de defesa);
  decays de jogador em `avancar_armadilhas` permanecem fora do ramo.
- Ordem intra-tick: cast em `fase_skills` atribui 180 **depois** dos
  decays pré-skills do mesmo tick; no tick seguinte o decay volta a agir.
  `fase_ataque_pnjs` roda após o cast no mesmo tick — defesa já nasce
  congelada nesse tick (consistente com rumores×fuga no 084, molde).
- Sem `ilha_id`: efeito global declarado; a restrição da Central vale
  porque nós/desafios/sincronia/alavancas nunca são tocados.
- Silêncio bloqueia (molde vandalismo, distinto do molde rumores/Análise
  — decisão declarada no assess).
- R6 não executável (BF-007): registrar, nunca simular.
- Sem inconsistência bloqueante; seguir para implement.
