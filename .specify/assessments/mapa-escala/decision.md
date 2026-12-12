# Decisão enxuta — mapa-escala (fluxo de correção direta)

- **Slug**: mapa-escala
- **Decided**: 2026-12-12
- Verdict: go

**Roteamento (80/20 §4)**: fix de defeitos nomeados com escopo óbvio —
sem assess completo. Evidência de entrada: capturas do PR #107 (mapa `M`
com nós vazios; sobreposições a 800×600) + ressalvas da validation do 073.

**Escopo**: (1) diagnosticar por bisect e corrigir a renderização dos nós
do mapa de rotas; (2) clamps de escala para 800×600 (aceite rebaixado a
limitação documentada se persistirem sobreposições); (3) provar a
canalização por comando legítimo ou demonstrar a causa da recusa no sim.
Fora: customização persistente, pausa/velocidade, lentes, rede, HUD nova.

**Sucesso**: mapa `M` com fill/rótulos provados por captura headless;
sem regressão a 1280×720 no `verify.sh`; ACR independente; screenshots
before/after no PR. R6 não executável (BF-007) — sem simulação.
Espec completa em `specs/074-mapa-escala/spec.md` (FR-074-1..4).
