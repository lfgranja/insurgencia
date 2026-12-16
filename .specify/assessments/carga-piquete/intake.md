# Intake — carga-piquete

- **Demanda**: habilidade E do Guerreiro (Milícia) no GDD §10.6 —
  Carga de Piquete: avança 6 m empurrando inimigos 2 m e reduzindo a
  velocidade deles em 15% por 2 s. É uma das habilidades restantes do
  elenco após os ciclos 055/057 (Escudo/Armadilha) e 084/086
  (Agitador completo); o Guerreiro fecha Q/W neste ciclo ao ganhar o E.
- **Consumidor**: jogador solo no cliente Bevy (tecla dedicada, slot de
  HUD com recarga) e replay determinístico via CLI do servidor pelo
  novo token — consumidor executável fora dos artefatos do ciclo.
- **Evidência**: critérios de aceitação completos no GDD §10.6
  (marcados `[HIPÓTESE]`); precedentes diretos no código — instantânea
  com destino ≤ alcance + cota 1/tick da Greve Geral (086), limite de
  movimento por comando em `mover`, direção cardinal pura no cliente.
- **Fora do escopo**: velocidade contínua/attack speed (não existem no
  protótipo), colisão com terreno/barreiras (o `mover` atual já é
  teleporte validado por limite — mesma semântica), empurrão em PNJs,
  dano de impacto, equipes (o protótipo é FFA entre jogadores).
