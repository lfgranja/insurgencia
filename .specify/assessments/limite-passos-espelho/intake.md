# Intake: limite de passos do espelho (112)

**Desvios:** nenhum.

## Vozes

- **Fonte (GDD §16.4)**: o aceite completo exige partidas longas (canalização de Nó, vitória) com o espelho replicando todos os ticks.
- **Operador**: destravar o item 1 removendo o bloqueio do espelho em partidas longas.
- **Captura (código atual)**: `EstadoCliente.limite_passos = 20_000` fixo; `passo()` retorna quando `passos >= limite_passos`, com `completo: false`. A 30 Hz com updates de ~1 ms, ~20.000 updates ≈ 20 s de partida.

## Restate neutro

O cliente de teste encerra partidas acima de ~20 s sem divergência nem erro, deixando ticks pendentes; o limite fixo de passos não acompanha o tamanho da partida.

## NEEDS CLARIFICATION

Nenhuma.
