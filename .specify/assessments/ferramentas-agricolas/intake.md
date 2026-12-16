# Intake — ferramentas-agricolas

- **Demanda**: habilidade W do Camponês no GDD §10.5 — Ferramentas
  Agrícolas: alterna entre duas posturas, "Enxada" (ataques básicos
  aplicam lentidão) e "Familiaridade com o Terreno" (velocidade de
  movimento e resistência à lentidão no Delta). É um dos slots vazios
  restantes do elenco após os ciclos 084/086 (Agitador completo), 087
  (Guerreiro E) e os predecessores de escopo local.
- **Consumidor**: jogador solo no cliente Bevy (tecla dedicada, slot de
  HUD com recarga e postura atual) e replay determinístico via CLI do
  servidor pelo novo token — consumidor executável fora dos artefatos
  do ciclo.
- **Evidência**: critérios de aceitação completos no GDD §10.5
  (marcados `[HIPÓTESE]`); precedentes diretos no código entregues
  pelos ciclos 084–087 — lentidão de jogador com fator de `mover`
  ×0,85 (087), cadência de PNJ por ticks em `fase_ataque_pnjs`,
  proximidade a PontoDeColeta como geografia de recurso (Resiliência,
  069), molde token+recarga+hash das últimas três habilidades.
  Reavaliação registrada: o diagnóstico do ciclo 086 listava
  "posturas" como sistema inexistente; o ciclo 087 entregou a
  lentidão, e a postura passa a ser um campo de estado pequeno sobre
  sistemas existentes — nova evidência, não re-litigação.
- **Fora do escopo**: Ouro/itens (não existem no `sim`), visão,
  súditos panfletando, ciclo de vida de PNJs seguidores, rede real
  (assess `rede-real` segue `needs-clarification`, NC-3 do SWE).
