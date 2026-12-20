# Concept: mundo semeado na rede (104)

## Opções

- **A (recomendada)**: semear servidor e espelho com `sim::semear_espelho_local` no início da fatia; nenhum campo novo de protocolo; os testes existentes provam ou refutam a convergência.
- **B**: semear só o servidor e estender o snapshot para transportar o estado de ilha/Nós/súditos (protocolo v3); maior custo e risco, benefício só quando o espelho não puder derivar localmente.
- **C**: não fazer; manter o mundo vazio e a limitação registrada.

## Recomendação

A: menor superfície, reusa função pública determinística, e a decisão é refutável pelos testes no mesmo ciclo.
