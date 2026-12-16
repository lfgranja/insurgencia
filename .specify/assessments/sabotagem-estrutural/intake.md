# Intake — sabotagem-estrutural

- **Demanda**: ultimate R do Artesão no GDD §10.3 — Sabotagem Estrutural:
  4 s de canalização interrompível contra estrutura a 5 m em contato,
  600 de dano e 8 s de inatividade da máquina; +25% se marcada por
  Análise Materialista.
- **Consumidor**: jogador solo no cliente Bevy (tecla, slot de HUD com
  recarga e rótulo de canalização) e replay determinístico via CLI do
  servidor pelo novo token.
- **Evidência**: o `sim` já tem `NoControle.inativo_ticks` (usado por
  `atacar_no`), o molde de canalização acumulada (barreira/ponte/
  propaganda no Nó), `materiais` por jogador e a marca da Análise (hoje
  só em PNJ). Critérios de aceitação no GDD §10.3 (marcados
  `[HIPÓTESE]`).
- **Fora do escopo**: bônus de +25% da marca em Nó (a Análise do
  protótipo marca apenas PNJ), Ouro/itens, rede real (assess
  `rede-real` segue `needs-clarification`).
