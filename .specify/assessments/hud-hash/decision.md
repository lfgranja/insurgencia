# Decisão R1 — hud-hash (ciclo 066)

**Data:** 2026-12-08
**Candidato:** BF-014 — hash canônico na HUD do cliente.
**Tipo:** IMPLEMENTAÇÃO (comportamento observável novo na HUD; consumidor = jogador/dev que compara com a CLI).

## Ranking 80/20 (escala 1–5, denominador 3125)

| Fator | Valor | Justificativa |
|---|---:|---|
| impacto | 3 | Diagnóstico de determinismo visível sem ferramenta externa. |
| confiança | 5 | `hash_estado` já existe e é estável; escopo trivial. |
| fechamento | 3 | Fecha BF-014 (ferramenta de diagnóstico), não capacidade de jogo. |
| esforço⁻¹ | 5 | < 50 LOC de código. |
| risco⁻¹ | 5 | Leitura pura; sem mudança de hash nem de simulação. |

Pontuação: 3×5×3×5×5 = **1125 / 3125**.

## DoD

- HUD exibe `Hash: <12 hex>` derivado de `Mundo::hash_estado`.
- `cargo test -p insurgencia-cliente --lib` verde com o teste de `hash_curto`.
- Item `BF-014` do backlog passa a `fechado`.

## Veredito

**go** — implementar no ciclo 066.
