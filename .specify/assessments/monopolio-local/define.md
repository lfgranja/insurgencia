# Define — monopolio-local

## Problema
O E da Aliança Mercantil (estrangulamento econômico de um ponto de coleta) não existe no `sim`: o registro tem 30 ações e nenhuma delas compra ou bloqueia um ponto de coleta.

## Necessidade
Um jogador deve poder pagar 30 Ouro + 30 Fôlego junto a um ponto de coleta a ≤10 m para monopolizá-lo por 8 s: o ponto fica restrito ao conjurador e a reserva do time rende 5 Ouro/s. A compra entra em recarga de 18 s e um ponto já monopolizado não pode ser comprado de novo.

## Resultado observável
- Reserva do time debitada em 30 Ouro e rendendo 40 Ouro ao longo dos 8 s.
- Coleta no ponto bloqueada para outros jogadores durante o monopólio.
- Estado no hash canônico (ponto e recarga) e recusas determinísticas na validação.

## Não-objetivos
- Regras novas de GDD (o número do GDD é canônico; valores de protótipo são `[HIPÓTESE]`).
- W/R da Aliança, itens, loja, classes por jogador, rede real.
