# Intake enxuto — penalidade-topo (feature)

- **Slug**: penalidade-topo
- **Created**: 2026-12-12
- **Source**: GDD §8.2 critério da Rota Superior + §19 (revisitar quando captura solo estável); mineração do ciclo 081
- **Type**: feature

## Idea (as captured)

Implementar a penalidade de grupo da Ilha do Topo: com um segundo aliado
presente na ilha, o efetivo de guardas dobra de 4 para 8 (nunca ×5, latch
único), reaproveitando os PNJs existentes.

## Restated

Fatia Fase 5 (GDD §1652/§1597) de menor risco: nenhuma ação nova; um
latch determinístico no desafio das alavancas que ativa 4 PNJs extras
reservados enquanto houver ≥2 jogadores vivos da mesma equipe na
vizinhança das alavancas.

## Origin & Context

- **Raised by**: diagnóstico do ciclo 081 (mineração do backlog formal)
- **Trigger**: captura solo do desafio das alavancas estável desde o ciclo 063 (condição de revisão do §1654 satisfeita)

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-T1 — Definição de presença/equipe no protótipo (raio e agrupamento) — decisão local [HIPÓTESE]: ≥2 vivos da mesma equipe a ≤4m de qualquer alavanca do desafio]
- [NEEDS CLARIFICATION: NC-T2 — Desativação ao capturar a ilha (extras inativos, latch liberado) — desenho: extras `ativo=false` na captura]
