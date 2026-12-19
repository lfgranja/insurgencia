# Decisão enxuta — oficina-de-campo (feature)

- **Slug**: oficina-de-campo
- **Decided**: 2026-12-19
- Veredito: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica (GDD §10.3 + §11.5) com consumidor nomeado (jogador do Artesão e aliados no `sim`/CLI). Ciclo anterior: IMPLEMENTAÇÃO (Boicote). Placar impacto × confiança × fechamento × (6−esforço) × (6−risco), escala 1–5:

| Candidato | I×C×F×(6−E)×(6−R) | Nota |
|---|---|---|
| **Oficina de Campo (Artesão W)** | 3×4×1×2×3 = **72** | regra e catálogo completos no GDD; fecha a 24ª habilidade |
| Elites semeadas | filtrado | GDD não define semeadura |
| Rede real (LAN/público) | filtrado | só loopback autorizado |
| Editor/governança | filtrado | sem consumidor executável hoje |

**Escopo**: ação `oficina_de_campo` (34ª), 35 Fôlego + 20 Materiais, canalização de 60 ticks, alcance 3 m, recarga de 600 ticks; estrutura de 1350 ticks; ações `comprar_bandagem` (50 Ouro + 10 Materiais, +150 vida), `comprar_alavanca` (60 Ouro + 15 Materiais, buff 1800 ticks, +10% dano a Nó) e `comprar_racao` (40 Ouro + 10 Suprimentos, buff 1800 ticks, +20% regeneração); compras a ≤5 m de banca aliada; hash cobre bancas e buffs.

**Ramos**: specify/go. R6 N/A (BF-007). Cliente: sem tecla/HUD neste ciclo (declarado).
