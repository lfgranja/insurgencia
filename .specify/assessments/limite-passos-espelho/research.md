# Research: limite de passos do espelho (112)

**Pergunta decisória**: o truncamento em partidas longas vem do limite de passos? Evidência: a mesma partida de 1400 ticks falha com o limite atual e passa com ele elevado.

## Achados (sonda descartável, 2026-12-20)

- Limite atual: `limite_passos: 20_000` (`crates/servidor/src/rede.rs`). `[EV]`
- Partida de 1400 ticks com 2 clientes, sem rota: cada cliente aplicou **1170** ticks, `divergiu: None`, `replay_pedidos: 0`, `completo: false`. `[EV]`
- Mesma partida com `limite_passos: 400_000`: **1400/1400** ticks nos dois clientes, `completo: true`, PASS em 47,9 s. `[EV]`
- O servidor replica 1400 ticks a ~29/s; o cliente precisa de ~33 updates por tick a 30 Hz. `[INF]` a partir do tempo medido.

## Síntese

Causa confirmada: teto fixo de updates, não backlog de rede. Correção: derivar o limite do alvo de ticks (com folga) e cobrir com um teste de partida longa que falharia com o limite antigo.
