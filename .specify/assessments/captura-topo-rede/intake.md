# Intake: captura legitima da Ilha Topo na rede (107)

**Desvios:** nenhum.

## Vozes

- **Fonte (GDD §16.4)**: "A sequência correta das três alavancas em até 45 s captura a ilha e emite o evento ao servidor"; "Uma alavanca fora de ordem reinicia a sequência em 2 s, com aviso visual, sem captura".
- **Operador**: continuar o item 1; o roteiro do cliente de teste (106) agora permite percorrer as alavancas.
- **Captura (código atual)**: `ALCANCE_ALAVANCA_M = 2.0`; alavancas em `POSICOES_ALAVANCAS_LOCAIS` (Ilha 1); janela por ativação `TICKS_JANELA_ALAVANCA = 240`; reinício `TICKS_REINICIO_ALAVANCA = 60`; orçamento `TICKS_LIMITE_ALAVANCA = 1350`; captura quando `progresso >= ordem.len()`.

## Restate neutro

Falta prova, na fatia de rede, de que a sequência correta das três alavancas captura a Ilha Topo pelo servidor autoritativo.

## NEEDS CLARIFICATION

Nenhuma.
