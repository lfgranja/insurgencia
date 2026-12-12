# Analyze — Penalidade de grupo ×2 da Ilha do Topo (081) [read-only]

- Cobertura: FR-081-1→T002 · FR-081-2→T002 · FR-081-3→T002 · FR-081-4→T003.
  Sem FR órfã.
- Constituição I (determinismo): ativação é função pura de posições/equipes
  do tick; ids/posições reservados fixos; latch serializado no hash.
  Adicionar o campo muda hashes de mundos com desafio — esperado (precedente:
  campos novos por ciclo) e travado pelos testes novos; mundos sem desafio
  (CLI) têm serialização vazia inalterada.
- Ordem de fases: a ativação roda dentro de `avancar_desafios_alavanca`
  (antes de `fase_skills`, como hoje) — guardas extras podem atacar no
  mesmo tick em que nascem se um jogador estiver a ≤2m; determinístico.
- Risco local: bots líderes do `--bots` estão a ≤4m das alavancas (nós em
  (0.5..2.5, 0) vs alavancas a 1,5–2,9m) — no espelho com flag a penalidade
  dispara no primeiro tick; é o comportamento desenhado (demonstração),
  não vazamento: líderes não são alvos dos extras por posição (extras a
  >2m dos nós, fora do alcance de ataque PNJ), e o teste de lote do 080
  não é afetado (patrulha ≥7).
- R6 não executável (BF-007): registrar, nunca simular.
- Sem inconsistência bloqueante; seguir para implement.
