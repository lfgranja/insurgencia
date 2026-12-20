# Intake: roteiro no cliente de teste (106)

**Desvios:** nenhum.

## Vozes

- **Fonte (GDD §16.4)**: os critérios restantes exigem ações em posições e momentos específicos (placas da Ilha Meio, alavancas em ordem, coleta legítima no ponto, vitória).
- **Operador**: continuar o item 1 com o próximo critério: a coleta legítima credita Materiais ao coletor.
- **Captura (código atual)**: o `ClienteRede` só sabe oscilar em x com `mover` a cada 10 ticks; não há como posicionar o jogador nem agendar ações. `LIMITE_MOVIMENTO_M = 1.0` por comando; o ponto fica em `(-4, 4)`.

## Restate neutro

Falta ao cliente de teste a capacidade de seguir um roteiro determinístico (posição e tempo) para exercitar critérios que exigem chegar a um lugar e agir; sem isso, o aceite fica limitado a forjas.

## NEEDS CLARIFICATION

Nenhuma.
