# Decisão enxuta — rotas-comerciais (feature)

- **Slug**: rotas-comerciais
- **Decided**: 2026-12-18
- Veredito: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica (GDD §10.7) com consumidor nomeado (jogador da Aliança no `sim`/CLI). Ciclo anterior: 098 GOVERNANÇA (repaginação do CI); último de código: 097 IMPLEMENTAÇÃO (Monopólio Local). Placar impacto × confiança × fechamento × (6−esforço) × (6−risco), escala 1–5:

| Candidato | I×C×F×(6−E)×(6−R) | Nota |
|---|---|---|
| **Rotas Comerciais (Aliança W)** | 5×3×1×2×2 = **60** | reusa segmentos e canalização; fecha 1 item da Fase 5 |
| Boicote Geral (Aliança R) | 4×2×1×2×2 = 32 | renda passiva e rotas inimigas dependem do W |
| Oficina de Campo (Artesão W) | 3×2×1×1×2 = 12 | exige sistema de itens inexistente |
| Elites semeadas | filtrado | GDD não define semeadura |
| Rede real | filtrado | assess `rede-real` em `needs-clarification` |

**Escopo**: token `rotas_comerciais` (32ª ação), destino a ≤12 m, 35 Fôlego, canalização de 60 ticks, recarga de 750 ticks, rota de 600 ticks, 10 de Ouro por travessia aliada (máx. 8), cancelamento por dano/movimento; hash cobre os campos do jogador e as rotas.

**Ramos**: specify/go. R6 N/A (BF-007). Cliente: sem tecla/HUD neste ciclo (declarado, como 096/097); o servidor herda a validação da lista.
