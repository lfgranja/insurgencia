# Intake: mundo semeado na rede (104)

**Desvios:** nenhum.

## Vozes

- **Fonte (GDD §16.4)**: o aceite exige captura de ilha validada no servidor e ilha neutra; o mundo da fatia de rede precisa conter ilhas para isso ser observável.
- **Operador**: continuar o item 1 do backlog (aceite §16.4) com um incremento real por ciclo.
- **Captura (código atual)**: `Mundo::new()` é vazio; o servidor de rede (`rede.rs:530`) e o espelho do cliente de teste (`rede.rs:920`) usam o mundo vazio; `sim::semear_espelho_local(&mut Mundo)` existe, é público e determinístico (4 ilhas, 1 súdito, 3 Nós, 3 alavancas da Ilha Topo, 1 ponto de coleta), usado pelo cliente solo.

## Restate neutro

A fatia de rede autoritativa roda sobre um mundo sem ilhas, então critérios de aceite ligados a ilhas não têm como ser exercitados de forma não vazia; falta semear nas duas pontas o mesmo mundo-semente determinístico.

## NEEDS CLARIFICATION

Nenhuma.
