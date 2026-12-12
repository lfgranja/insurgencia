# Intake enxuto — medidor-estreito (correção)

- **Slug**: medidor-estreito
- **Created**: 2026-12-12
- **Source**: limitação conhecida do ciclo 075 (medidor calibrado para 800px; overlap retorna <786px) + diagnóstico do ciclo 078
- **Type**: fix

## Idea (as captured)

Abaixo de ~786px de largura, o medidor de sincronia (300px, deslocado
−60px no compacto) sobrepõe o painel principal e as molduras de peers —
geometricalmente inevitável sem encolher algo (diagnóstico 077). Encolher
o medidor ao vão livre entre painel e molduras, com piso de aceite em
640px, fecha o defeito sem tocar o layout de 800px+.

## Restated

Correção de geometria do medidor em janelas estreitas (640–899px),
preservando 800×600 e 1280×720 byte-a-byte em layout.

## Origin & Context

- **Raised by**: diagnóstico 80/20 do ciclo 078 (ranking nº1, placar 576)
- **Trigger**: aceite formal do 075 limitou zero-interseção a 800px;
  STATE 077 registrou a impossibilidade geométrica <786,24px sem shrink

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-M1 — Qual piso de largura garante o conteúdo do medidor legível (texto+pips+barra) com folga? (respondida no desenho: 640px dá vão físico de 146px ≥ mínimo de 140,4px)]
- [NEEDS CLARIFICATION: NC-M2 — Abaixo do piso, ocultar as molduras ou documentar a limitação? (decisão do concept: acceptance ≥640px; abaixo, limitação documentada — molduras são scaffold, mas escondê-las muda comportamento em janelas que hoje funcionam)]
