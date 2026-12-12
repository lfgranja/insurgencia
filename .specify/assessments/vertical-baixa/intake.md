# Intake enxuto — vertical-baixa (correção)

- **Slug**: vertical-baixa
- **Created**: 2026-12-12
- **Source**: colisões verticais visíveis nas capturas do ciclo 078 (720×540, 640×480), fora do aceite daquele ciclo
- **Type**: fix

## Idea (as captured)

Em janelas com menos de 600px de altura, a fileira de slots elevada do
modo compacto cruza o minimapa e o painel principal. Um segundo eixo de
geometria responsiva (por altura) — minimapa mais baixo, slots com
`bottom` derivado e teto do painel calculado — fecha as interseções
verticais entre 480–600px de altura sem mudar nada a ≥600px.

## Restated

Correção de layout vertical para janelas baixas (480≤H<600, larguras
≥640 já aceitas no 078), preservando H≥600 e o `sim`.

## Origin & Context

- **Raised by**: evidência do ciclo 078 (`depois-720.png`/`depois-640.png`:
  slots sobre minimapa/painel) + diagnóstico 80/20 do ciclo 079
- **Trigger**: aceite formal do 078 cobriu só a caixa do medidor; as
  colisões verticais foram nomeadas fora de escopo

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-V1 — Qual é o piso de altura do aceite e o que muda nele (minimapa, slots, painel)? (respondida no desenho: aceite 480≤H<600; minimapa 132px layout, slots bottom derivado, teto do painel calculado com folga de 8px)]
- [NEEDS CLARIFICATION: NC-V2 — O teto calculado do painel pode cortar conteúdo a 720p? (respondida por desenho: o cálculo só reduz o teto para H<600; a ≥600px valem os tetos atuais de 58%/92%)]
