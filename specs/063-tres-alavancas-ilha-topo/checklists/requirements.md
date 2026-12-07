# Checklist de requisitos — 063-tres-alavancas-ilha-topo

**Data**: 2026-12-07 · Revisão de qualidade dos requisitos (não é prova de implementação).

## Completude

- [x] Cada FR tem critério verificável (teste ou comando) associado.
- [x] Cada SC é observável por comando local (`cargo test`, `clippy`, `fmt`, gates Python).
- [x] Consumidor nomeado fora dos artefatos do ciclo: cliente Bevy (tecla `L`, HUD) e suíte da sim.
- [x] Fora de escopo explícito: guardas no erro, permutação visual, mapa 12 ilhas, rede, Cargo, CI.
- [x] Números marcados `[HIPÓTESE]` e ligados a GDD:917/1502, sem promover a cânone.
- [x] R6/`taskstoissues` declarado N/A pela constituição v1.2.2 (sem issue simulada).
- [x] Rollback definido (`git revert` do commit da feature).

## Clareza e consistência

- [x] `sinalizar_alavanca` continua sem destino; nenhum parser novo.
- [x] Ordem crescente de `id` documentada como decisão de protótipo.
- [x] Sinais emitidos têm formato estável e entram no hash via `sinais`.
- [x] Vocabulário em pt-BR, identificadores em snake_case.

## Lacunas conhecidas

- [ ] Apresentação visual das alavancas no greybox (sem render nesta sessão).
- [ ] Guardas adicionais no erro (GDD:381) — sem primitiva de spawn por ilha.
- [ ] Permutação da ordem por `match_id` — depende de pista visual.
