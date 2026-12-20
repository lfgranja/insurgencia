# Intake: ponto de coleta forjado (105)

**Desvios:** nenhum.

## Vozes

- **Fonte (GDD §16.4)**: "A cada 3 s o servidor credita 5 Materiais ao coletor; o ponto esgota após 3 ciclos e recarrega em 20 s. Um cliente que inventa Materiais sem passar pelo ponto tem o crédito recusado."
- **Operador**: continuar o item 1 (aceite §16.4) com um critério por ciclo.
- **Captura (código atual)**: `coletar_ponto` é validado na fronteira por alcance (`ALCANCE_PONTO_COLETA_M = 1.0`) e existência do ponto; o ponto semeado fica em `(-4, 4)`, a 5,66 m do spawn. Os Materiais do jogador começam em 0. O mundo da rede já pode ser semeado (spec 104).

## Restate neutro

Falta prova, na fatia de rede, de que um cliente que pede coleta no ponto sem estar próximo não recebe crédito de Materiais.

## NEEDS CLARIFICATION

Nenhuma.
