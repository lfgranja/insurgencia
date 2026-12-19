# Shape — boicote-geral

- **Slug**: boicote-geral
- **Data**: 2026-12-19

## Opção A (recomendada) — janela global de boicote

`Mundo.boicote_ticks` + `Mundo.boicote_equipe`; guards de renda em monopólio, travessia e coleta; revela o conjurador.

- Prós: reusa estado global existente, expira sozinho, cobre os três critérios do GDD com testes diretos.
- Contras: "renda inimiga" é modelada pela fonte (equipe do dono), não por saldo por equipe (`[HIPÓTESE]`).

## Opção B — remover rotas inimigas e bloquear pontos

Remove `Rota` inimiga no cast e marca pontos bloqueados por 10 s.

- Prós: efeito imediato e visível.
- Contras: não restaura ao fim da janela (falha o critério de "durante o boicote"), e mexer em `Rota` destrói estado do dono.

## Opção C (do-nothing)

Não implementar.

- Contras: mantém 22/24 habilidades base e o backlog da Fase 5 aberto.

## Recomendação

A.
