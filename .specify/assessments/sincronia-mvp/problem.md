# Problem — núcleo exige 3 sinalizadores, mas o MVP normativo é 2

O núcleo Rust (`crates/sim/src/lib.rs:2108`) só inicia o desafio de sincronia com 3 peers distintos; o GDD §16.3/§16.4 (`:1494,1524-1527`) exige 2 jogadores distintos no MVP/protótipo, mantendo 3 apenas no Módulo de produção (não executado pelo motor). O cliente acompanha o limiar antigo: mostra `3/3`, 3 pips e usa um terceiro scaffold local (`P3`) no rodízio solo. Consumidores: jogador do cliente Bevy (solo e conectado), servidor autoritativo via comandos de rede, HUD/medidor de sincronia e testes de aceitação do MVP.
