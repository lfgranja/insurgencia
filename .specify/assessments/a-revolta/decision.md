# Decisão enxuta — a-revolta (feature)

- **Slug**: a-revolta
- **Decided**: 2026-12-17
- Veredito: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica
(GDD §10.5, Camponês R) com consumidor nomeado (jogador no cliente solo
+ CLI pelo token). Ciclo anterior IMPLEMENTAÇÃO (092). Placar impacto ×
confiança × fechamento × (6−esforço) × (6−risco), escala 1–5:

| Candidato | I×C×F×(6−E)×(6−R) | Nota |
|---|---|---|
| **A Revolta (Camponês R)** | 4×3×3×3×3 = **324** | entidades aliadas temporárias mapeiam em `equipe`, cadência de PNJ e rota de dano existentes |
| Plano Mestre (Intelectual R) | 4×3×3×2×3 = 216 | "revelar layout" sem névoa e debuff permanente por ilha sem associação PNJ↔ilha |
| Intelectual W (Propaganda) | 3×2×2×2×3 = 72 | sistema de visão inexistente |
| Artesão W (Oficina) | 3×2×2×2×3 = 72 | sem Ouro/itens |

**Filtrados (eliminatório)**: Aliança Mercantil (sem Ouro), elites de
fábrica (GDD sem semeadura), rede real (`needs-clarification`).

**Escopo**: token `a_revolta` (26→27), sem destino (7ª exceção), 45 de
Fôlego + 20 Suprimentos, recarga 3300t (110 s), nível 6, silêncio
bloqueia, 1/tick, recusa `RevoltaEmRecarga`. `Paramilitar` em
`mundo.paramilitares` (id monotônico): 3 por cast em offsets fixos de 2 m,
`pv=200`, equipe do dono, 360 ticks; `avancar_paramilitares` ataca o
jogador de equipe diferente mais próximo a ≤2 m com `DANO_ATAQUE_PNJ`
na cadência `TICKS_ATAQUE_PNJ` e remove expirados. Hash cobre recarga e
paramilitares. Cliente: `Digit4`, 14º slot, fileira recalibrada (compacto
52/4/796 → 620,9px; normal 1184), fonte compacta 12px. Servidor diff
zero (27 ações / 20 com destino).

**Adaptações declaradas**: paramilitares estáticos (sem seguir; PNJ do
protótipo não se move); não são alvo de ataque neste ciclo; sem
velocidade de ataque; sem itens.

**Sucesso**: testes no `sim` (invocação/expiração/ataque/guardas/hash) +
lib do cliente + contagens do servidor; captura headless antes/depois
(13→14 slots); `./verify.sh` e CI verdes; ACR ≤2 rodadas. R6 não
executável (BF-007). Spec em `specs/093-a-revolta/spec.md`.
