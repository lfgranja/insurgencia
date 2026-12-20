# Concept: limite de passos do espelho (112)

## Opções

- **A (recomendada)**: derivar `limite_passos` de `ticks_alvo` (base 20.000 + 100 por tick, saturando), mantendo-o como trava anti-loop proporcional.
- **B**: constante maior fixa (ex.: 400.000); simples, mas não escala com partidas futuras.
- **C**: expor o limite como parâmetro de construtor; flexível, porém mais superfície sem consumidor.

## Recomendação

A: proporcional ao trabalho esperado, sem API nova, e o teste longo prova.
