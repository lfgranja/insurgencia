# Research: vitória na rede (117)

**Pergunta decisória**: que evidência separa `go` de `kill`? Um teste de rede em que os 3 Nós são canalizados em sequência e o servidor declara vitória.

## Achados

- Nós em (0.5,0), (1.5,0), (2.5,0); movers de 0.5 m bastam. `[EV]`.
- Cada canal exige 600 ticks no ponto exato; o pulso final zera a Resistência e marca `ResultadoPartida::Vitoria` (`fase_vitoria`). `[EV]`.
- O servidor encerra na vitória: o cliente não completa `ticks_alvo`, então a asserção de cliente deve ser `divergiu.is_none()`.
- Duração: ~3900 ticks ≈ 130 s de teste. `[INF]` a partir de 30 Hz - o teste confirma.
- O gate do ALVO roda a suíte inteira; o custo sobe (~130 s). Aceitável para um marco único.

## Síntese

Viável; teste longo. Cobertura: código no head.
