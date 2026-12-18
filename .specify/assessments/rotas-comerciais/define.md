# Define — rotas-comerciais

- **Slug**: rotas-comerciais
- **Data**: 2026-12-18

## Problema

Hoje a Aliança Mercantil só consegue trocar recursos (Q, 096) e comprar um ponto de coleta (E, 097). Não existe forma de abrir caminho nem de gerar Ouro pela circulação entre pontos, que é o papel de logística da função (GDD §10.7).

## Critérios observáveis

1. Após 2 s de canalização, existe uma rota de 20 s entre a origem (posição do conjurador na conclusão) e o destino (≤12 m).
2. Cada travessia aliada (segmento de `mover` que cruza a rota) credita 10 de Ouro ao time, no máximo 8 por rota.
3. Dano durante a canalização cancela a rota sem devolver o Fôlego.
4. Recusas determinísticas: sem Fôlego, em recarga, fora de alcance, sem destino, silenciado.
5. O hash canônico muda quando uma rota nasce, expira ou é atravessada.

## Fora do espaço do problema

- Itens, loja e Oficina de Campo.
- Boicote Geral (R) e fechamento de rotas inimigas.
- Rede real e cliente gráfico.
