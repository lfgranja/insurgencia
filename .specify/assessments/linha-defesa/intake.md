# Intake — linha-defesa

- **Demanda**: ultimate R do Guerreiro no GDD §10.6 — Linha de Defesa:
  barreira de 8 m por 8 s, sem dano, que concede +20% de resistência a
  aliados atrás dela; não pode ser instalada sobre um Desafio de Ilha
  ativo.
- **Consumidor**: jogador solo no cliente Bevy (tecla, slot de HUD com
  recarga, marcador da linha) e replay determinístico via CLI do
  servidor pelo novo token.
- **Evidência**: `Barreira` (pv/ticks/dono) já existe como molde de
  estrutura temporária; `aplicar_dano_a_jogador` é a rota única de dano
  a jogador (onde a resistência incide); `equipe` já está no jogador;
  geometria de segmento já é helper puro (087). Critérios de aceitação
  no GDD §10.6 (marcados `[HIPÓTESE]`).
- **Fora do escopo**: colisão 3D real, projéteis (não existem no
  protótipo), rede real (assess `rede-real` segue `needs-clarification`).
