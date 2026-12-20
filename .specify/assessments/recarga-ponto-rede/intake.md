# Intake: recarga do ponto de coleta na rede (110)

**Desvios:** nenhum.

## Vozes

- **Fonte (GDD §16.4)**: "o ponto esgota após 3 ciclos e recarrega em 20 s".
- **Operador**: continuar o item 1.
- **Captura (código atual)**: `CICLOS_ESTOQUE_PONTO = 3`, `TICKS_CICLO_PONTO_COLETA = 90`, `MATERIAIS_POR_CICLO_PONTO = 5`, `TICKS_RECARGA_PONTO_COLETA = 600`; coleta recusada com `PontoDeColetaEsgotado` enquanto esgotado/em recarga.

## Restate neutro

Falta prova, na rede, de que o ponto esgota após 3 ciclos, recarrega em 20 s e volta a creditar - o teste atual (106) só observa 2 ciclos.

## NEEDS CLARIFICATION

Nenhuma.
