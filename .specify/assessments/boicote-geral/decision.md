# Decisão enxuta — boicote-geral (feature)

- **Slug**: boicote-geral
- **Decided**: 2026-12-19
- Veredito: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica (GDD §10.7) com consumidor nomeado (jogador da Aliança no `sim`/CLI). Ciclo anterior: IMPLEMENTAÇÃO (resync da rede). Placar impacto × confiança × fechamento × (6−esforço) × (6−risco), escala 1–5:

| Candidato | I×C×F×(6−E)×(6−R) | Nota |
|---|---|---|
| **Boicote Geral (Aliança R)** | 4×3×1×3×3 = **108** | reusa Rota, monopólio, Delta e revelado; fecha 1 item da Fase 5 |
| Oficina de Campo (Artesão W) | 3×2×1×1×2 = 12 | exige sistema de itens inexistente |
| Elites semeadas | filtrado | GDD não define semeadura |
| Rede real (LAN/público) | filtrado | só loopback autorizado |

**Escopo**: token `boicote_geral` (33ª ação), destino dentro do Delta, 45 Fôlego, canalização de 45 ticks, recarga de 3600 ticks, nível 6 (slot R), bloqueada por silêncio; janela de 300 ticks que suspende crédito de monopólio inimigo, travessia de rota inimiga e ciclo de coleta de coletor inimigo, revela o conjurador por 150 ticks e entra no hash.

**Ramos**: specify/go. R6 N/A (BF-007). Cliente: sem tecla/HUD neste ciclo (declarado); o servidor herda a validação da lista.
