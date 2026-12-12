# Intake enxuto — escala-800 (fluxo de correção)

- **Slug**: escala-800
- **Created**: 2026-12-12
- **Source**: limitação conhecida da evidence do ciclo 074 (`depois-inicial-800.png`)
- **Type**: fix

## Idea (as captured)

A 800×600 as superfícies da HUD consolidada se sobrepõem (painel ×
minimapa/feed/slots/recursos). Escalar proporcionalmente a UI abaixo de
900px de largura resolve sem redesenho de layout.

## Restated

Correção de escala responsiva para janelas estreitas, preservando o
layout de 1280×720.

## Origin & Context

- **Raised by**: evidência do ciclo 074 (captura 800×600 com sobreposições)
- **Trigger**: aceite formal do 074 rebaixou 800×600 a limitação conhecida

## First-Glance Unknowns

- [NEEDS CLARIFICATION: `UiScale` em runtime cobre todas as superfícies Px sem quebrar as translações de centragem? (respondida na implementação: sistema dedicado corrige medidor/mapa)]
