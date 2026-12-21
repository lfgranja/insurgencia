# Concept: toda a entrada na rede (122)

## Opções

- **A (recomendada)**: `drenar_entrada(&mut VecDeque<Comando>, &FilaComandos) -> usize` na lib (pura e testada) + sistema `encaminhar_entrada` em `PostUpdate` que a chama quando conectado. Todos os `solicitar_*` passam a chegar ao servidor sem tocar em cada um.
- **B**: editar cada sistema `solicitar_*` para enfileirar direto; 20 mudanças repetidas.
- **C**: não fazer.

## Recomendação

A: um ponto único de encaminhamento, testável sem janela.
