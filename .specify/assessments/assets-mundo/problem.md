# Problem - props do mundo não chegam ao cliente

- O jogador vê cilindros, cones e esferas para Nó de Controle, alavanca e ponto de coleta, embora os GLB desses objetos existam em `assets/modulos/insurgencia-vanilla/mapas/`.
- Consumidor: jogador do cliente Bevy e quem grava evidência visual.
- Sucesso observável: a cena mostra os props dos assets nesses marcadores, mantendo posição, visibilidade e a rotação/cor semântica do Nó.
- Não sucesso: modelos invisíveis, escala grosseiramente errada, asset ausente em runtime ou regressão de testes/gate.
