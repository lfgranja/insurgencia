# Intake — discurso-inspirador

- **Demanda**: habilidade Q do Intelectual no GDD §10.2 — Discurso
  Inspirador: aura de 8 m que concede moral (+velocidade de ataque e de
  movimento) aos aliados e Súditos próximos por 4 s; Súditos sob a aura
  passam a panfletar, iniciando a conversão passiva da defesa da ilha.
- **Consumidor**: jogador solo no cliente Bevy (tecla, slot de HUD com
  recarga) e replay determinístico via CLI do servidor pelo novo token.
- **Evidência**: o `sim` já tem limite de `mover` por comando (fator
  responsivo da Familiaridade, ciclo 088/091), Súditos com
  `propaganda_ticks`, equipe no jogador e o molde de token+recarga+hash
  dos ciclos 087–090. Critérios de aceitação no GDD §10.2 (marcados
  `[HIPÓTESE]`).
- **Fora do escopo**: velocidade de ataque (não existe no protótipo;
  adaptação declarada), itens/Ouro, visão, rede real (assess
  `rede-real` segue `needs-clarification`).
