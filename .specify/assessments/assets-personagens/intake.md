# Intake - aplicação dos assets de personagem

- **Slug**: assets-personagens
- **Data**: 2026-12-22
- **Origem**: pedido explícito do operador (P0 do ciclo): "aplicar os assets ao que já está implementado do jogo atualmente".

**Desvios**: rota curta declarada - pedido explícito do operador, escopo único (modelos GLB de personagem), autor único, sem fan-out de pesquisa externa (as fontes são o inventário local de `assets/` e o GDD).

## Problema

O repositório já versiona 7 modelos GLB de personagem em `assets/modulos/insurgencia-vanilla/personagens/`, mas o cliente carrega apenas a fonte da HUD (`fonts/NotoSans-Regular.ttf`). Avatar, PNJs e Súditos continuam primitivas (cone/esfera): o asset existe mas não chega ao jogo.

## Escopo desta fatia

- Avatar do jogador (modelo pela `Funcao`).
- PNJ defensor (comum e elite, escala distinta).
- Súdito trabalhador.

Fora desta fatia (fatias seguintes do mesmo programa): prédios/barreiras/pontes, texturas, áudio e UI.
