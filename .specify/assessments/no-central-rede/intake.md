# Intake: conversão de Nó na rede (113)

**Desvios:** nenhum.

## Vozes

- **Fonte (GDD §6.2/§16.4)**: só Propaganda canalizada de 20 s converte um Nó; cada Nó convertido remove 30 de Resistência Ideológica.
- **Operador**: revisitar o `defer` do assess `propaganda-no-rede` (111) pelo caminho que ele nomeou: resolver primeiro o limite do espelho, que foi corrigido no ciclo 112.
- **Captura (código atual)**: `propaganda_no` exige nível ≥ 3 (`nivel_minimo_para_acao`); nível sobe a cada `TICKS_POR_NIVEL = 900`; `TICKS_PROPAGANDA_NO = 600`; Nó 1 em `(0.5, 0)`; `limite_passos` agora derivado do alvo (112), viabilizando partidas longas.

## Restate neutro

Falta prova, na rede, de que a Propaganda canalizada converte um Nó e reduz a Resistência Ideológica; o bloqueio anterior (limite do espelho) foi removido, restando a partida longa para subir de nível.

## NEEDS CLARIFICATION

Nenhuma.
