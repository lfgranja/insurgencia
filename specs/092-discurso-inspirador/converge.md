# Converge — 092-discurso-inspirador (append-only)

## 2026-12-17 — 1ª entrada (Intelectual Q: Discurso Inspirador)

- Token `discurso_inspirador` no `sim` (25→26): sem destino (6ª exceção
  de `acao_exige_destino`), custo 25 de Fôlego, recarga 240t, nível 1,
  bloqueada por silêncio, recusa `DiscursoEmRecarga` (nova); razões
  `#[expect]` atualizadas para 26 ações.
- Moral (`TICKS_MORAL=120`) atribuído ao conjurador, aliados da mesma
  equipe e Súditos a ≤8 m no tick do cast; decay em `avancar_discurso`
  (após `avancar_linhas_defesa`), sem reordenar fases. Moral de jogador
  multiplica o limite de `mover` por 1,2 (após lentidão/Familiaridade);
  moral de Súdito avança `propaganda_ticks` +1/tick (conversão no limiar
  existente).
- Adaptações declaradas: sem velocidade de ataque (inexistente);
  panfletar = propaganda acelerada (sem ataque de Súdito a estruturas);
  aura decidida no tick do cast.
- Cliente: `Digit3`, sistema separado `solicitar_discurso_inspirador`,
  13º slot `3 Discurso`, fileira recalibrada (compacto 56/4/792 → 617,8px
  físicos ≤ 640; normal 76/8/1100), fonte compacta 13px, rótulo do feed.
  Servidor diff zero em produção (26 ações / 20 com destino).
- Prova: 5 testes novos no `sim` (moral/alcance/equipe/Súditos;
  movimento e expiração; Súdito panfletando; guardas/recarga/silêncio;
  hash) + lib 39; `./verify.sh` ALL STAGES OK (296 testes); 5/5 gates
  Python PASS; capturas headless 1280×720 (12→13 slots; 1ª barra
  140→98) e 640×480 (cabe).
- R6 (`taskstoissues`) não executável neste alvo (BF-007).
- Baseline append-only: entrada adicionada ao
  `converge-append-only-baseline.json` (+1).
