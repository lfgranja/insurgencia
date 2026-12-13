# Intake enxuto — greve-geral (feature)

- **Slug**: greve-geral
- **Created**: 2026-12-13
- **Source**: GDD §10.4 Agitador R — Greve Geral (Fase 5); fecha o kit do Agitador (Q vandalismo, W fuga, E rumores 084, R greve)
- **Type**: feature

## Idea (as captured)

Implementar Greve Geral: ultimate que deixa todas as defesas inoperantes
por 6s e revela o Agitador no mapa por 8s; nunca afeta a Ilha Central.

## Restated

Nova ação instantânea: marca todos os PNJs/armadilhas do protótipo com
`inoperante_ticks=180` (cadência e gatilhos congelam) e o conjurador com
`revelado_ticks=240`. PNJs/armadilhas não têm `ilha_id` no protótipo —
efeito global declarado; a restrição da Ilha Central vale por construção
(a ação nunca toca nós/desafios).

## Origin & Context

- **Raised by**: backlog da Fase 5 (ROADMAP vigente pós-084); anti-loop do
  Anexo F — após o ciclo-docs 085, a fatia tem de ser IMPLEMENTAÇÃO
- **Trigger**: kit do Agitador completo após o E do ciclo 084

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-G1 — Alcance "ilha alvo" sem geografia de ilha p/ PNJs: efeito global (declarado) vs raio inventado (decisão: global)]
- [NEEDS CLARIFICATION: NC-G2 — Revelado no minimapa: hoje P2/P3 sempre visíveis; helper puro `visivel se revelado>0 || invisivel==0` p/ remotos]
