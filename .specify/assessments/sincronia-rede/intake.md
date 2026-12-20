# Intake: sincronia da Ilha Meio na rede (108)

**Desvios:** nenhum.

## Vozes

- **Fonte (GDD §16.4)**: "dois jogadores distintos nas duas placas em janela de até 5 s travam as placas e capturam a ilha"; "um único jogador ocupando as duas placas não captura".
- **Operador**: continuar o item 1.
- **Captura (código atual)**: `registrar_sinalizacao_sincronia` conta peers distintos em `BTreeSet` (sem checagem posicional de placas); `TICKS_JANELA_SINCRONIA = 150`; ao atingir 3 distintos, `sincronias_iniciadas += 1`; ao expirar com sinalizadores, a tentativa vira escalonada e a próxima sinalização aplica gás.

## Restate neutro

Falta prova, na rede, de que a sincronia só inicia com peers distintos e de que um único peer repetindo não a inicia.

## NEEDS CLARIFICATION

Nenhuma.
