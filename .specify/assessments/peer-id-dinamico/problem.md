# Problem — segunda janela gráfica e sincronia em rede

Com `PEER_ID` fixo em 1, um segundo cliente conectado (id 2 no link) continua lendo/movendo o jogador 1 do espelho: câmera, HUD e `mover` apontam para o peer errado; a tecla `Espaço` (`sinalizar_sincronia`) valida contra o peer errado e a sincronia de 2 peers não fecha. O consumidor é o jogador do cliente Bevy conectado (`--servidor`) e o aceite de duas partidas em rede.
