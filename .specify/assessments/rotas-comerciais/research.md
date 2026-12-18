# Research — rotas-comerciais

- **Pergunta decisória**: qual interpretação de "passagem entre ilhas" é implementável no protótipo atual sem inventar regra canônica?
- **Selos**: `[EV]` GDD e código lidos nesta data; `[INF]` interpretação de protótipo onde o GDD não desce ao detalhe.

## Regra canônica (GDD §10.7)

- `[EV]` Custo 35 Fôlego; execução 2 s de canalização; alcance ilha neutra a 12 m; recarga 25 s.
- `[EV]` Passagem de 20 s entre duas ilhas, com travessia nas duas direções.
- `[EV]` 10 de Ouro por travessia aliada, até o limite de 8 travessias.
- `[EV]` Dano durante a canalização cancela a rota e não devolve o custo.

## O que o protótipo tem (código)

- `[EV]` `Ilha` não tem posição (só `id`, `controlada`, `controle_ticks`) — não existe mapa posicional de ilhas.
- `[EV]` `Ponte` é estrutura puntual com PV e duração; `LinhaDefesa` já guarda um segmento `inicio`/`fim` e usa `segmentos_se_cruzam` na validação de `mover`.
- `[EV]` `Mundo::ouro` é a reserva do time; `monopolio_local` credita Ouro e `PontoDeColeta` credita materiais.
- `[EV]` Canalizações são canceladas por dano (`aplicar_dano_a_jogador`) e por `mover` (limpeza dos campos).

## Respostas às NCs

- **NC-1** `[INF]`: sem mapa posicional, a rota é o segmento entre a posição do conjurador na conclusão e o destino do comando, exigindo distância ≤12 m. É a menor interpretação que preserva alcance e travessia; ilhas seguem abstratas.
- **NC-2** `[INF]`: uma travessia é um comando `mover` cujo segmento cruza o segmento da rota (mesma geometria da Linha de Defesa), no máximo uma vez por rota por movimento; só aliados (mesma `equipe` do dono) creditam; o limite de 8 é por rota.
- **NC-3** `[INF]`: recarga de 750 ticks fixada no início da canalização, como `sabotagem_estrutural`; cancelar perde Fôlego e recarga, nunca devolve o custo.

## Fontes

- `docs/GDD - Insurgência.md` §10.7, §11.
- `crates/sim/src/lib.rs` (`Ponte`, `LinhaDefesa`, `monopolio_local`, `iniciar_sabotagem`).
