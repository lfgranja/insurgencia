# Intake enxuto — espalhar-rumores (feature)

- **Slug**: espalhar-rumores
- **Created**: 2026-12-12
- **Source**: GDD §10.4 Agitador E — Espalhar Rumores (Fase 5); diagnóstico do ciclo 082 nº2 (576)
- **Type**: feature

## Idea (as captured)

Implementar Espalhar Rumores: o Agitador confunde os PNJs de uma área
(raio de 5m a até 10m) por 4s (elite 2s), fazendo-os atacar uns aos
outros; jogadores são imunes.

## Restated

Nova ação instantânea no molde de `analise_materialista`: marca PNJs
ativos na área com `confuso_ticks` (120 comum / 60 elite) e, na fase de
ataque dos PNJs, confuso ataca o PNJ vizinho mais próximo em vez do
jogador.

## Origin & Context

- **Raised by**: diagnóstico 080/082 (Fase 5 econômica: sem entidade nova, sem `mover` novo)
- **Trigger**: penalidade do Topo (081) e meshes dos extras (082) entregues — a área de PNJs agora é povoada e visível

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-R1 — Elite não existe no modelo: campo novo `elite` (default false) ou confusão uniforme? (decisão: campo novo com default false; seeds atuais são comuns)]
- [NEEDS CLARIFICATION: NC-R2 — Tecla no cliente: `E` está ocupado (armadilha/análise contextual) — usar tecla livre dedicada + 7º slot de HUD]
