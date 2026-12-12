# Intake enxuto — pnj-dinamicos (feature)

- **Slug**: pnj-dinamicos
- **Created**: 2026-12-12
- **Source**: resíduo nomeado do ciclo 081 (extras 101–104 existem no sim, sem malha no cliente)
- **Type**: feature

## Idea (as captured)

Renderizar os guardas extras da penalidade (101–104) como malhas 3D no
cliente, reconciliando existência por id contra o espelho a cada frame —
hoje eles atacam e contam no debug sem existir visualmente.

## Restated

Acrescentar um quarto mapa ao reconciliador dinâmico de marcadores
(barreiras/pontes/armadilhas) para PNJs não-estáticos, com a decisão de
spawn/despawn pura e testável na lib.

## Origin & Context

- **Raised by**: diagnóstico do ciclo 082 (ranking nº1, 2000)
- **Trigger**: ciclo 081 entregou os extras no `sim`; a superfície ficou incompleta (validate do 081 nomeou o trabalho futuro)

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-D1 — A captura headless atual (alvo só de UI 2D) consegue mostrar as malhas 3D? (a provar na cópia descartável redirecionando a câmera 3D ao mesmo render target; se falhar, evidência visual fica [NV] declarado e a prova é decisão pura + debug)]
- [NEEDS CLARIFICATION: NC-D2 — Separação estático/dinâmico: ids 1–4 seguem no spawn de boot; dinâmicos são só os ausentes no boot com `ativo=true`]
