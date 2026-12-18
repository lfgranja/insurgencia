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
