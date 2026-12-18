# Decisão enxuta — plano-mestre (feature)

- **Slug**: plano-mestre
- **Decided**: 2026-12-17
- Veredito: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica
(GDD §10.2, Intelectual R) com consumidor nomeado (jogador no cliente
solo + CLI pelo token). Ciclo anterior IMPLEMENTAÇÃO (093). Placar
impacto × confiança × fechamento × (6−esforço) × (6−risco), escala 1–5:

| Candidato | I×C×F×(6−E)×(6−R) | Nota |
|---|---|---|
| **Plano Mestre (Intelectual R)** | 4×2×3×4×3 = **288** | confiança rebaixada: revelação sem névoa e debuff por ilha sem associação PNJ↔ilha; mas canalização e estado por Nó existem |
| Intelectual W (Propaganda) | 3×2×2×2×3 = 72 | sistema de visão inexistente |
| Artesão W (Oficina) | 3×2×2×2×3 = 72 | sem Ouro/itens |
| Aliança Mercantil (4 habilidades) | 3×2×2×2×3 = 72 cada | sem Ouro |

**Filtrados (eliminatório)**: rede real (assess `needs-clarification`),
elites de fábrica (GDD sem semeadura).

**Escopo**: token `plano_mestre` (27→28), destino = Nó a ≤25 m, 40 de
Fôlego em duas metades (interromper consome só a primeira), recarga 2700t,
nível 6, silêncio bloqueia, `PlanoEmRecarga`. Canalização de 90 ticks;
completion soma `enfraquecimento` do Nó (máx. 3) e emite sinal; o dano de
PNJ cai 10% por acúmulo (máximo entre Nós). Hash cobre jogador e Nó.
Cliente: `Digit5`, 15º slot, `TOTAL_SLOTS_HUD` como fonte única de
contagem, fileira 48/4/792 no compacto (617,8px ≤ 640) e 76/8/1268 no
normal, fonte 11px, rótulo do feed.
**Adaptações declaradas**: sem revelação (sem névoa); redução de PNJ
global pelo maior acúmulo; sem associação PNJ↔ilha.

**Sucesso**: testes no `sim` (teto de 3, interrupção com meia-carga,
redução de dano de PNJ, guardas, hash) + contagens do servidor (28/21);
captura headless (14→15 slots); `./verify.sh` e CI verdes; ACR ≤2 rodadas.
R6 não executável (BF-007). Spec em `specs/094-plano-mestre/spec.md`.
