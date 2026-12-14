# Converge — 087-carga-piquete (append-only)

## 2026-12-14 — 1ª entrada (Guerreiro E: Carga de Piquete)

- Token `carga_piquete` no `sim` (21→22): custo 25, destino ≤6 m e
  ≠origem, recarga 360t, nível 3 (slot E), bloqueada por silêncio
  (molde Greve), recusa `CargaEmRecarga`; razões `#[expect]`
  atualizadas para 22 ações.
- Conjurador desloca-se ao destino; jogadores a ≤1,5 m do segmento
  origem→destino (helper puro `distancia_ponto_segmento`) são
  empurrados 2 m no vetor e recebem `lentidao_ticks=60` atribuído.
  PNJs fora do escopo declarado; sem colisão (semântica atual do
  `mover`). Decay em `avancar_carga_piquete` (após
  `avancar_fuga_sombras`), sem reordenar fases existentes.
- Lentidão: ramo `mover` da validação usa
  `LIMITE_MOVIMENTO_M × 0,85` enquanto `lentidao_ticks>0` (mesmo
  código `MovimentoForaDoLimite`). Hash cobre `carga_recarga_ticks`
  e `lentidao_ticks` ao fim do registro do jogador.
- Cliente: tecla `X` (sistema separado, aridade do Bevy), destino =
  posição + direção de movimento pressionada ×6 m via helper puro
  `destino_carga_piquete`; 9º slot `X Carga` — fileira 764px
  (9×76+8×8+16, era 680px/8 slots) com âncoras de geometria
  recalculadas (1280×540 eleva a fileira: teto 49,6%); rótulo
  `carga_piquete` no feed. Servidor diff zero em produção
  (contagens 22/18 nos testes).
- Prova: 5 testes novos no `sim` (corredor/empurrão, largura inclusiva,
  guardas+NaN+silêncio, lentidão no `mover` com expiração, hash) +
  lib 36 (destino puro/rótulo/geometria 764px); capturas headless sem
  janela antes/depois (`X Carga 160t` + evento no feed no depois).
- R6 (`taskstoissues`) não executável neste alvo (BF-007): registrado
  no `analyze.md`, sem simulação de issue.
- Baseline append-only: entrada de `specs/087-carga-piquete/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).
