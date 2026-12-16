# Converge — 088-ferramentas-agricolas (append-only)

## 2026-12-16 — 1ª entrada (Camponês W: Ferramentas Agrícolas)

- Token `ferramentas_agricolas` no `sim` (22→23): custo 10 de Fôlego,
  sem destino (5ª exceção de `acao_exige_destino`, molde Fuga),
  recarga 90t, nível 2 (slot W), **não** bloqueada por silêncio
  (adaptação declarada: troca física; as razões `#[expect]` foram
  atualizadas para 23 ações). Recusas: `FerramentasEmRecarga` (nova)
  e `FolegoInsuficiente`.
- Postura `PosturaAgricola { Enxada, Familiaridade }` em
  `Jogador.postura: Option<PosturaAgricola>` (None no seed),
  alternando None→Enxada→Familiaridade→Enxada; sinal
  `ferramentas_agricolas:<peer>:<enxada|familiaridade>`; recarga
  decai em `avancar_ferramentas_agricolas` (após
  `avancar_carga_piquete`), sem reordenar fases existentes.
- Enxada: gancho em `aplicar_ataque` (lentidão de 60 ticks na vítima
  jogadora) e em `aplicar_ataque_pnj` (`Pnj.lentidao_ticks=60`); PNJ
  lento avança a cadência em 4 de cada 5 ticks por salto
  determinístico `(tick+id) % 5 != 4` (**adaptação declarada**:
  PNJ do protótipo não se desloca; "velocidade" = cadência).
- Familiaridade no Delta (≤15 m de Ponto de Coleta, adaptação
  declarada molde Resiliência/069): limite de `mover` ×1,25 e, sob
  lentidão, fator 0,865 (+10% de resistência) na validação.
- Hash cobre `postura`/`ferramentas_recarga_ticks` ao fim do registro
  do jogador e `lentidao_ticks` do PNJ.
- Cliente: tecla `O` (única letra livre; `C` é a coleta), sistema
  separado `solicitar_ferramentas_agricolas` (sem destino),
  10º slot `O Ferram.` com nome dinâmico da postura via
  `nome_postura_agricola` (puro na lib) e fileira 848px (era
  764px/9 slots) com âncoras de geometria recalculadas; rótulo do
  feed com sufixo de postura. Servidor diff zero em produção
  (contagens 23 ações / 18 com destino nos testes).
- Prova: 6 testes novos no `sim` (alternância/custo/recarga/sinal,
  guardas+silêncio, Enxada em jogador via `atacar_forte`, Enxada em
  PNJ + cadência 4/5, Familiaridade dentro/fora do Delta com
  fronteira e resistência, hash por campo) + lib 37 (rótulos de
  postura/sinal, geometria 848px); `./verify.sh` ALL STAGES OK
  (281 testes); 5/5 gates Python PASS.
- R6 (`taskstoissues`) não executável neste alvo (BF-007):
  registrado no `analyze.md`, sem simulação de issue.
- Baseline append-only: entrada de `specs/088-ferramentas-agricolas/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).

## 2026-12-16 — 2ª entrada (rodada ACR)

- ACR independente (contexto limpo, sem autoavaliação) apontou 1
  blocker de governança e 2 médios: baseline de converge não
  atualizado (corrigido nesta entrada), captura visual pendente
  (produzida: headless 1280×720 antes/depois e 640×480 de
  limitação) e risco de overflow da fileira a 640px.
- Limitação medida, **não corrigida** (precedente do 074 para
  800×600): a fileira de 10 slots tem 848px de layout → 661px
  físicos a fator 0,78, acima dos 640px da janela mínima de aceite;
  na captura de 640×480 a fileira aparece cortada. Em 1280×720 não
  há corte (848px < 1280px). Correção futura exigiria encolhimento
  responsivo dos slots (sistema novo na HUD).
- Correções aplicadas dos lows/advisories: comentário 22→23;
  `FATOR_LENTIDAO_FAMILIARIDADE` derivado da expressão do fator base;
  âncoras independentes das constantes (1,25/0,865/15 m) no teste da
  Familiaridade; decay exato 1/tick e retorno da cadência após a
  lentidão expirar; toggle de `ferramentas_recarga_ticks` no teste
  de hash; `AGENTS.md` com a lista de exceções de destino em 5
  tokens; adaptação −15% (fator da Carga) da Enxada registrada na
  spec FR-088-3.
