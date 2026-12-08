# Define — Gás lacrimogêneo na entrada escalonada da Ilha Meio

## Comportamento alvo

1. Uma tentativa de sincronia que expira com **1 ou 2** peers distintos fica
   memorizada por `TICKS_MEMORIA_ESCALONADA` (150 ticks = 5 s).
2. Uma nova `sinalizar_sincronia` dentro dessa memória é **entrada escalonada**:
   os peers da tentativa e o retardatário recebem gás; nenhuma janela abre;
   `sincronias_iniciadas` não avança.
3. O gás dura 90 ticks (3 s) e causa 8 pontos por segundo (24 no total),
   debitados pela rota única `aplicar_dano_a_jogador`.
4. Com escudo ativo, cada segundo causa 68 décimos (20 no total): a resistência
   contínua de 15% deixa de ser constante reservada.
5. Durante o gás, a regeneração de Fôlego fica suspensa.
6. Ao fim dos 3 s, o jogador é expulso para `POSICAO_EXPULSAO_SINCRONIA`
   (`(0,0, -6,0)`) e o sinal `expulsao:<peer>:<tick>` é emitido.
7. Sem tentativa memorizada (memória zerada), o sinal abre janela normalmente;
   após um desafio concluído os sinais são limpos, então o próximo sinal também
   abre janela.

## Fora de escopo

Nuvem de gás persistente, gás na Ilha Central, morte por gás, empurrão
direcional, topologia de rotas e rede real.

## Critérios de aceitação

- `entrada_escalonada_aplica_gas_e_nao_inicia`
- `gas_causa_24_de_dano_e_expulsa_apos_tres_segundos`
- `escudo_reduz_gas_em_15_por_cento`
- `gas_suspende_regeneracao_de_folego`
- `tentativa_esquecida_nao_pune_sinal_tardio`
- `hash_reflete_gas`
- `sinal_apos_janela_expirada_nao_inicia` (atualizado para o novo contrato)
