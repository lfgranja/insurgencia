# Shape — oficina-de-campo

- **Slug**: oficina-de-campo
- **Data**: 2026-12-19

## Opção A (recomendada) — banca como estrutura + efeitos imediatos

`Oficina { id, dono, equipe, posicao, ticks_restantes }` em `Mundo::oficinas`; `alavanca_ticks`/`racao_ticks` no `Jogador`; três ações de compra.

- Prós: reusa o padrão de estruturas e de buffs existentes; cada item do GDD vira teste; sem inventário novo.
- Contras: sem itens equipáveis; efeitos são `[HIPÓTESE]` onde o GDD não desce ao detalhe.

## Opção B — inventário com itens equipáveis

Adiciona `Inventario` e efeitos passivos por item.

- Prós: mais próximo de um MOBA real.
- Contras: sistema inteiro novo sem regra canônica de slots; muito além da habilidade.

## Opção C (do-nothing)

Não implementar.

- Contras: mantém 23/24 habilidades base.

## Recomendação

A.
