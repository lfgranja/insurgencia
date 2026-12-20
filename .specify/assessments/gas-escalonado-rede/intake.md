# Intake: entrada pingada e gás na rede (109)

**Desvios:** nenhum.

## Vozes

- **Fonte (GDD §16.4)**: "Entrada pingada (acima de 5 s) aplica gás lacrimogêneo — 8 pontos de dano por segundo e expulsão após 3 s de exposição contínua — e não captura."
- **Operador**: continuar o item 1.
- **Captura (código atual)**: `TICKS_JANELA_SINCRONIA = 150`; ao expirar com sinalizadores, a tentativa vira escalonada por `TICKS_MEMORIA_ESCALONADA = 150`; a próxima sinalização aplica gás aos escalonados; `DANO_GAS_LACRIMOGENEO = 8` por segundo e `TICKS_GAS_LACRIMOGENEO = 90` de exposição contínua.

## Restate neutro

Falta prova, na rede, de que uma entrada fora da janela não captura e de que a próxima sinalização dentro da memória escalonada aplica gás (dano) aos sinalizadores da tentativa expirada.

## NEEDS CLARIFICATION

Nenhuma.
