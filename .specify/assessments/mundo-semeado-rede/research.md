# Research: mundo semeado na rede (104)

**Pergunta decisória**: semear o mesmo mundo-semente nas duas pontas mantém a convergência de hash que a fatia já exige?

## Achados

- O espelho do cliente de teste é um `Mundo` completo que aplica os comandos validados replicados e avança o tick; a convergência é asserida por tick contra `snapshot.hash` (`crates/servidor/src/rede.rs`). `[EV]` (código no head `879ba46`).
- `semear_espelho_local` é pública, determinística e usa apenas `BTreeMap` (sem RNG, relógio ou rede): `crates/sim/src/lib.rs:1530`. `[EV]`.
- Servidor e espelho partem do mesmo `Mundo::new()` e evoluem com os mesmos comandos; semear ambos com a mesma função preserva a igualdade de estado, desde que nenhuma entidade semeada dependa de entrada não replicada. `[INF]` declarada - a prova é o teste.
- Posições: as alavancas ficam em `POSICOES_ALAVANCAS_LOCAIS`; o spawn `(0,0)` está a 1,5 m da alavanca 2 (dentro de `ALCANCE_ALAVANCA_M = 2.0`). `[EV]` (constantes).
- O snapshot não transporta estado de ilha; por isso a semeadura local nas duas pontas é o caminho mínimo (sem protocolo v3). `[EV]`.

## Síntese

A hipótese é testável com baixo custo: semear nas duas pontas e rodar os 12 testes de rede existentes. Se a convergência se mantiver, a fatia passa a rodar o mundo do protótipo; se não, o desvio aparece no hash e a opção B (snapshot de estado de ilha) vira necessária. Cobertura: evidência de código; sem números de desempenho.
