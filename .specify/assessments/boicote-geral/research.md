# Research — boicote-geral

- **Pergunta decisória**: que evidência separa `go` de `kill` para o R da Aliança no protótipo atual?
- **Selos**: `[EV]` GDD e código lidos; `[INF]` interpretação de protótipo onde o GDD não desce ao detalhe.

## Regra canônica (GDD §10.7)

- `[EV]` Custo 45 Fôlego; execução 1,5 s de canalização; alcance: rotas do Delta do Comércio; recarga 120 s.
- `[EV]` Congela a renda passiva inimiga no Delta por 10 s, inclusive a gerada por Camponeses.
- `[EV]` Rotas inimigas abertas por Rotas Comerciais são fechadas durante o boicote.
- `[EV]` A Aliança que executa fica visível no mapa inimigo por 5 s.

## O que o protótipo tem (código)

- `[EV]` `Mundo::ouro` é a reserva do time (única); renda hoje vem de `monopolio_local` (5 Ouro/s), travessia de `Rota` (10 por cruzamento) e abate de PNJ.
- `[EV]` `Mundo::dentro_do_delta(posicao)` delimita a região do Delta por posição.
- `[EV]` `Jogador.revelado_ticks` já modela "visível no mapa" (greve_geral).
- `[EV]` `PontoDeColeta.coletor` identifica quem coleta; `Rota.equipe` identifica o dono.

## Respostas às NCs

- **NC-1** `[INF]`: "renda passiva inimiga" = crédito de Ouro de monopólios cujo dono é de equipe inimiga, travessia de rotas inimigas e ciclos de coleta de pontos por coletores inimigos durante a janela. Adaptação declarada: a reserva única do protótipo não separa Ouro por equipe; o boicote suspende a *fonte* inimiga, não um saldo.
- **NC-2** `[INF]`: "fechadas" = suspensas durante o boicote (não creditam e não avançam), sem apagar a rota; ao fim da janela voltam a valer.
- **NC-3** `[INF]`: exige destino dentro do Delta (`dentro_do_delta`), preservando `acao_exige_destino` default e o alcance canônico por região.

## Fontes

- `docs/GDD - Insurgência.md` §10.7, §11.
- `crates/sim/src/lib.rs` (`Rota`, `avancar_monopolios`, `creditar_travessias`, `dentro_do_delta`, `revelado_ticks`).
