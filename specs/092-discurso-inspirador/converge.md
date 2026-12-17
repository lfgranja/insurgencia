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

## 2026-12-17 — 2ª entrada (rodada ACR)

- ACR independente (contexto limpo, sem autoavaliação): sem bloqueadores;
  1 médio, 3 lows e 3 advisories tratados.
- [medium] `geometria_vertical_janela` e o cliente ainda passavam 12 slots
  a `dimensoes_fileira_slots`: corrigido para 13 (lib, main e o teste que
  replicava a fórmula).
- [low] Evidência a 640px corrigida para o medido: texto 20–635 (cabe com
  ~5px de margem), não 20–570.
- [low] Comentário da fonte compacta corrigido: o slot físico (~44px) é
  menor que rótulos compostos ("Z Rumores" ~55px a 13px), que quebram em
  linhas — condição herdada do 091, registrada honestamente.
- [low] Assimetria de 1 tick entre a moral de jogador (do cast até +119)
  e os +1 de propaganda de Súdito (120 ticks seguintes) documentada na spec.
- [advisory] Teto efetivo de 96% a 640px (614,4px) registrado: o encaixe
  depende do flex-shrink (~0,26px por slot).
- [advisory] Testes ampliados: fronteira de 8 m inclusiva, reaplicação sem
  acúmulo e composição Familiaridade × moral (1,25 × 1,2).
- [advisory] Spec/plan corrigidos: o método implementado é `avancar_discurso`.
