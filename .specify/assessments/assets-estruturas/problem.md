# Problem - estruturas sem expressão visual de estado

- O jogador vê cilindros iguais para barreira e ponte em qualquer PV, embora os GLB de cada estado existam.
- Consumidor: jogador do cliente Bevy e quem grava evidência visual.
- Sucesso observável: barreira danificada e ponte em construção mudam de modelo conforme o PV, mantendo posição, visibilidade e o despawn quando removidas do `sim`.
- Não sucesso: modelo preso no primeiro estado, asset ausente, regressão de hash/testes/gate.
