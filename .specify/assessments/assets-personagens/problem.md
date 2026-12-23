# Problem - os assets não chegam ao jogo

- O jogador vê primitivas geométricas para si, para os PNJs e para os Súditos, embora existam modelos GLB versionados e licenciados no pacote de assets.
- Consumidor: jogador do cliente Bevy e quem grava evidência visual.
- Sucesso observável: a cena do cliente mostra os humanoides dos assets nesses marcadores, sem erro de asset ausente, mantendo posição/visibilidade sincronizadas e a semântica de elite/convertido por cor de base.
- Não sucesso: modelos invisíveis, escala errada grosseira, asset ausente no runtime ou regressão de testes/gate.
