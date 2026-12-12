# Intake enxuto — patrulha-bots (feature)

- **Slug**: patrulha-bots
- **Created**: 2026-12-12
- **Source**: opção C do ciclo 077 (bots locais) — resíduo: bots 7–10 idle e invisíveis; diagnóstico 079 nº2 (432)
- **Type**: feature

## Idea (as captured)

Dar patrulha determinística aos bots não-líderes (7–10) do `--bots` e
marcá-los no minimapa, para que a partida local em escala seja visível
em movimento — sem tocar o `sim`.

## Restated

Acrescentar ao ramo de patrulha da policy pura um `mover` stateless por
tick (cantos distantes ±120/±90m, passo de 0,9m pré-validado) e
marcadores 7–10 no minimapa que somem sem a flag.

## Origin & Context

- **Raised by**: diagnóstico 80/20 do ciclo 079 (patrulha nº2, 432)
- **Trigger**: pós-079, bots 7–10 semeados parados e sem representação visual

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-P1 — O passo de 1,0m exato entre waypoints do perímetro passa na validação de `mover` (limite >1,0m recusa)? (confirmado na reverificação: `hypot > 1.0` recusa; desenho final usa clamp de 0,9m rumo a cantos distantes)]
- [NEEDS CLARIFICATION: NC-P2 — `mover` pode vazar p/ líderes e cancelar o canal de Propaganda? (não: ramo estrito `peer>=7`; `mover` zera só canais do próprio peer)]
