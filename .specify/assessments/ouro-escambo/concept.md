# Shape (concept) — ouro-escambo

- **Slug**: ouro-escambo
- **Created**: 2026-12-18
- **Recommended option**: B
- **Options**:
  - **A — dois tokens `escambo_materiais`/`escambo_suprimentos`** (Espelho de `propaganda`/`propaganda_no`), Ouro em `Mundo`, abate credita Ouro. *Appetite*: M. *Trade-off*: dois tokens a mais no registro; sem estado novo além de Ouro e recarga.
  - **B — A + validação de posto neutro no destino (ponto de coleta a ≤3 m) e recarga compartilhada**. *Appetite*: M. *Trade-off*: exige o mapa de pontos de coleta no validador; reaproveita `ponto_coleta_id_em_ponto` e `dentro_do_alcance`.
  - **C — Ouro por coleta em vez de abate**. *Trade-off*: o GDD não dá número base por ciclo; adiado.
- **Recommendation**: B — duas variantes explícitas (nunca as duas na mesma troca, como manda o GDD), posto neutro verificado no destino, um cooldown único da skill.
- **Out of Scope**: itens, loja, renda passiva,multiplas equipes econômicas, Ouro por coleta.
- **Assumptions**: abate de PNJ ~ Súdito inimigo (12) `[HIPÓTESE]`; 10 Fôlego / 8 s de recarga do GDD §10.7.
