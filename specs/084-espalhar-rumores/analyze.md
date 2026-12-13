# Analyze — Agitador E: Espalhar Rumores (084) [read-only]

- Cobertura: FR-084-1→T002 · FR-084-2→T002/T003 · FR-084-3→T003 ·
  FR-084-4→T002 · FR-084-5→T005. Sem FR órfã.
- Constituição I (determinismo): marcação/decay/dano são funções puras do
  estado do tick, iteração em `BTreeMap` (ids crescentes); os campos novos
  entram no hash ao fim de cada registro — mundos sem a ação mudam de hash
  apenas pelo formato (esperado, precedente dos ciclos de habilidade).
- Risco principal: o ramo confuso em `fase_ataque_pnjs` tocar um jogador
  (violação direta do critério do GDD) — mitigado por construção (alvo só
  dentre PNJs) e travado por teste com jogador em alcance.
- Elite sem representação prévia: campo novo default false — nenhum seed
  atual é elite; a duração reduzida só é exercitável por injeção em teste.
- Silêncio: molde da análise (não bloqueia) preservado por consistência;
  se o GDD exigir bloqueio verbal futuro, é 1 linha nas duas listas.
- R6 não executável (BF-007): registrar, nunca simular.
- Sem inconsistência bloqueante; seguir para implement.
