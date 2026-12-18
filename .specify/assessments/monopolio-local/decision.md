# Decisão enxuta — monopolio-local (feature)

- **Slug**: monopolio-local
- **Decided**: 2026-12-18
- Veredito: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica (GDD §10.7 + §11) com consumidor nomeado (jogador no `sim`/CLI pelo token e ponto de coleta observável). Ciclo anterior IMPLEMENTAÇÃO (095, Módulos em runtime). Placar impacto × confiança × fechamento × (6−esforço) × (6−risco), escala 1–5:

| Candidato | I×C×F×(6−E)×(6−R) | Nota |
|---|---|---|
| **Monopólio Local (Aliança E)** | 3×5×1×4×4 = **240** | reusa Ouro e ponto de coleta; fecha 1 item da Fase 5 |
| Rotas Comerciais (Aliança W) | 5×3×1×2×2 = 60 | passagem entre ilhas: mais estado e movimento novo |
| Artesão W (Oficina de Campo) | 3×2×1×1×2 = 12 | exige sistema de itens inexistente |
| Elites semeadas | filtrado | GDD não define semeadura |
| Rede real | filtrado | assess `rede-real` em `needs-clarification` |

**Escopo**: token `monopolio_local` (31ª ação), destino em ponto de coleta a ≤10 m, 30 Fôlego + 30 Ouro do time, 8 s de monopólio (5 Ouro/s ao time), recarga de 18 s, ponto monopolizado não recompra, coleta restrita ao conjurador; hash cobre os dois campos novos do ponto e a recarga.

**Ramos**: specify/go. R6 N/A (BF-007). Cliente: sem tecla/HUD neste ciclo (declarado); o servidor herda a validação da lista.
