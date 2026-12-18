# Shape — rotas-comerciais

- **Slug**: rotas-comerciais
- **Data**: 2026-12-18
- **Insumo**: research (NC-1..NC-3) + precedentes 089/090/097.

## Opção A (recomendada) — rota como segmento geométrico

`Rota { id, dono, equipe, inicio, fim, ticks_restantes, travessias }` em `Mundo::rotas`; canalização com `rota_ticks`/`rota_destino`/`rota_recarga_ticks` no `Jogador`; crédito de Ouro no `mover` por `segmentos_se_cruzam`.

- Prós: reusa geometria e o padrão de canalização; cada critério do GDD vira teste direto; hash por estrutura.
- Contras: "entre ilhas" vira "entre a origem e o destino" (`[HIPÓTESE]` de protótipo).

## Opção B — rota como `Ponte` temporária sem crédito

Reusar `Ponte` com duração de 600 ticks e dono.

- Prós: menos estado novo.
- Contras: não modela travessia nem Ouro por travessia; falha 2 dos 3 critérios canônicos.

## Opção C (do-nothing)

Não implementar.

- Contras: mantém 21/24 habilidades base e o backlog da Fase 5 aberto.

## Recomendação

A.
