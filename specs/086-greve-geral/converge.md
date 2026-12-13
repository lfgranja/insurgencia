# Converge — 086-greve-geral (append-only)

## 2026-12-13 — 1ª entrada (Agitador R: Greve Geral)

- Token `greve_geral` no `sim` (20→21): custo 45, destino ≤25m, recarga
  3600t, nível 6, bloqueada por silêncio (molde do vandalismo), recusa
  `GreveEmRecarga`; razões `#[expect]` atualizadas para 21 ações.
- `inoperante_ticks=180` atribuído a PNJs ativos e armadilhas (efeito
  global declarado — sem `ilha_id` no protótipo); `fase_ataque_pnjs`
  pula antes de incrementar a cadência e `avancar_armadilhas` decrementa
  só o timer inoperante (arme/duração/gatilho congelados). Decays de
  jogador intactos. Ilha Central intocada por construção (nós/desafios
  nunca são tocados).
- `revelado_ticks=240` no conjurador + sinal `greve_geral:<peer>`; cliente
  com rótulo próprio no feed e helper puro
  `jogador_visivel_no_minimapa(revelado>0 || invisivel==0)` nos pontos
  remotos do minimapa. Hash cobre `greve_recarga_ticks`,
  `revelado_ticks` e os dois `inoperante_ticks`.
- Cliente: tecla `U` (PNJ mais próximo ≤25m) + 8º slot `U Greve`;
  fileira 680px (7×76+6×8+16 → 8×76+7×8+16) na geometria vertical;
  solicitação fora da tupla `chain()` (aridade máxima do Bevy) como
  sistema separado. Servidor diff zero (contagens 21/17).
- Prova: 6 testes novos no `sim` (freeze dos dois subsistemas com
  retomada) + lib 35; capturas headless sem janela antes/depois
  (`U Greve 3277t` no depois; feed não exibe o texto nos frames).
- R6 (`taskstoissues`) não executável neste alvo (BF-007): registrado no
  `analyze.md`, sem simulação de issue.
- Baseline append-only: entrada de `specs/086-greve-geral/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).
