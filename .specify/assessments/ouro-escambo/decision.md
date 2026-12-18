# Decisão enxuta — ouro-escambo (feature)

- **Slug**: ouro-escambo
- **Decided**: 2026-12-18
- Veredito: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica (GDD §10.7 + §11) com consumidor nomeado (jogador no cliente solo + CLI pelo token). Ciclo anterior IMPLEMENTAÇÃO (094). Placar impacto × confiança × fechamento × (6−esforço) × (6−risco), escala 1–5:

| Candidato | I×C×F×(6−E)×(6−R) | Nota |
|---|---|---|
| **Ouro + Escambo (Aliança Q)** | 3×4×2×3×3 = **216** | Ouro e troca canônicos; destrava as outras 3 habilidades da Aliança |
| Elites semeadas | filtrado | GDD não define semeadura |
| Rede real | filtrado | assess `rede-real` em `needs-clarification` |
| Runtime de Módulos | filtrado | sob posse ativa do ciclo 095 |

**Escopo**: Ouro em `Mundo` (reserva do time) + 2 tokens (`escambo_materiais`, `escambo_suprimentos`), destino em ponto de coleta a ≤3 m, 10 Fôlego, 20 Ouro → 15 Materiais ou 15 Suprimentos, recarga 240 ticks; abate de PNJ via `atacar_pnj` credita 12 de Ouro. Hash cobre Ouro e recarga.

**Ramos**: specify/go. R6 N/A (BF-007). Cliente: teclas e HUD só se couberem no ciclo; o servidor herda a validação da lista.
