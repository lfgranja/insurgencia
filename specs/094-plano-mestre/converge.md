# Converge — 094-plano-mestre (append-only)

## 2026-12-17 — 1ª entrada (Intelectual R: Plano Mestre)

- Token `plano_mestre` no `sim` (27→28): destino no Nó a ≤25 m, 40 de
  Fôlego em duas metades (20 no início, 20 no completion), recarga 2700t,
  nível 6, bloqueada por silêncio, recusa `PlanoEmRecarga` (nova); razões
  `#[expect]` atualizadas para 28 ações.
- `Jogador.plano_recarga_ticks`/`plano_ticks`/`plano_no_alvo` e
  `NoControle.enfraquecimento` (0..=3) no hash; canalização de 90 ticks com
  cancelamentos (mover/dano/silêncio/morte/alvo convertido/alcance/fim) na
  fase `avancar_planos`; satisfatório débito da segunda metade no
  completion, saturação em 3 acúmulos e sinal `plano_mestre:<peer>:<id>`.
- `dano_ataque_pnj_efetivo` aplica −10% por acúmulo (máximo entre Nós) nas
  duas rotas de ataque de PNJ em `fase_ataque_pnjs`.
- Adaptações declaradas: sem revelação de layout (sem névoa de guerra);
  redução de PNJ global (sem associação PNJ↔ilha).
- Cliente: `solicitar_plano_mestre` (Digit5, Nó mais próximo), 15º slot,
  `TOTAL_SLOTS_HUD` como fonte única de contagem para arrays, geometria e
  testes (corrige a deriva apontada nas ACRs anteriores), fileira
  recalibrada (48/4/792 compacto; 76/8/1268 normal), fonte compacta 11px,
  rótulo do feed. Servidor diff zero em produção (28 ações / 21 com
  destino).
- Prova: 5 testes novos no `sim` + suíte 218; lib 39; servidor 20;
  `./verify.sh` ALL STAGES OK (305 testes); 5 gates Python PASS.
- R6 (`taskstoissues`) não executável neste alvo (BF-007).
- Baseline append-only: entrada adicionada ao
  `converge-append-only-baseline.json` (+1).

## 2026-12-17 — 2ª entrada (rodada ACR)

- ACR independente (contexto limpo, sem autoavaliação): sem bloqueadores;
  5 lows e advisories tratados.
- [low] Doc de `acao_exige_destino` corrigido (21 ações com destino, não 20).
- [low] `TOTAL_SLOTS_HUD` agora é fonte única de fato no cliente: array
  `dados` tipado pela constante e chamada de geometria com ela (antes um
  literal 15 e um 12 inócuo contradiziam a afirmação da spec).
- [low] Débito da segunda metade provado por teste: Fôlego forçado à
  metade restante antes do tick de completion; após ele, Fôlego ≤1.
- [low] Saturação da segunda metade documentada: `saturating_sub` no
  completion (a canalização não trava outras ações) pode consumir menos
  que a metade se o Fôlego foi gasto em 3 s; a regeneração não compensa.
- [low] Truncamento inteiro do dano de PNJ (8 → 7 → 6 por acúmulo, não
  −30% literal) registrado; o teste passou a usar as constantes
  (`REDUCAO_PNJ_POR_ENFRAQUECIMENTO × MAX_ENFRAQUECIMENTO_NO`).
- [advisory] Registrados: cancelamentos além de `mover` sem teste
  dedicado; `posicao_no_mais_proximo` pode escolher Nó convertido
  (herdado); T006 marcada após as capturas; revelação do GDD fora de
  escopo (validada no R4).
