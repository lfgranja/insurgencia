# Converge — 089-sabotagem-estrutural (append-only)

## 2026-12-16 — 1ª entrada (Artesão R: Sabotagem Estrutural)

- Token `sabotagem_estrutural` no `sim` (23→24): destino no ponto de um
  Nó a ≤5 m, custo 45 de Fôlego (no início) + 30 Materiais (só no
  completion), recarga 3000t, nível 6, bloqueada por silêncio, recusa
  `SabotagemEmRecarga` (nova); razões `#[expect]` atualizadas para 24
  ações.
- Estado `sabotagem_recarga_ticks`/`sabotagem_ticks`/`sabotagem_no_alvo`
  no jogador, com hash ao fim do registro; decay de recarga em
  `avancar_sabotagens` (após `avancar_ferramentas_agricolas`), sem
  reordenar fases existentes.
- Canalização de 120 ticks com cancelamento por `mover`, dano
  (`aplicar_dano_a_jogador`), silêncio, alvo convertido/inativo, morte
  ou saída de alcance; completion debita Materiais, aplica o dano do
  §6.2 (helper `dano_direto_ao_no` compartilhado com `atacar_no`),
  `inativo_ticks = 240 + 1` consumido no próprio tick e sinal
  `sabotagem_estrutural:<peer>:<no>`.
- Bônus de +25% da marca em Nó não implementado (a Análise marca só
  PNJ) — adaptação declarada; contato a 5 m sem colisão física; 600
  nominais do GDD limitados pelo teto do §6.2.
- Cliente: tecla `Digit1` (sem letras livres; `R` é Propaganda no Nó),
  sistema separado `solicitar_sabotagem_estrutural`, 11º slot
  `1 Sabot.` com `rotulo_canalizacao_sabotagem` (puro na lib) durante a
  canalização e fração de recarga fora dela; fileira 924px (era
  848px/10 slots) com âncoras de geometria recalculadas; rótulo do feed.
  Servidor diff zero em produção (contagem 24 ações / 19 com destino).
- Prova: 4 testes novos no `sim` (completion/dano/inoperância/sinal;
  quatro cancelamentos; guardas+recarga+nível+silêncio; hash) + lib 38;
  `./verify.sh` ALL STAGES OK (286 testes); 5/5 gates Python PASS.
- R6 (`taskstoissues`) não executável neste alvo (BF-007): registrado
  no `analyze.md`, sem simulação de issue.
- Baseline append-only: entrada de `specs/089-sabotagem-estrutural/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).

## 2026-12-16 — 2ª entrada (rodada ACR)

- ACR independente (contexto limpo, sem autoavaliação): 1 blocker de
  governança (baseline de converge; resolvido após esta entrada), 1
  médio e 4 lows + 2 advisories.
- [medium] Materiais podiam ser gastos durante a canalização e o
  completion debitava só o saldo restante: agora o completion exige
  saldo ≥30 e cancela sem efeito caso contrário (testado).
- [low] Nó inoperante queimava Fôlego+recarga: validação, início e
  cliente agora filtram `inativo_ticks > 0` (além de convertido).
- [low] `LARGURA_SLOTS_LAYOUT_PX` = 932 (11×76+10×8+16), não 924;
  âncora de teste passou a comparar com a expressão (não com a
  constante). A captura corrobora: 1ª barra em x=182.
- [low] Guarda de `resultado` em `iniciar_sabotagem`/`avancar_sabotagens`
  (canalização não completa após o fim da partida).
- [low] Testes de cancelamento ampliados: Materiais intactos, morte,
  saída de alcance e saldo insuficiente no completion.
- [advisory] Spec corrigida (cancelamento por novo comando era
  inalcançável; unidade de inoperância consumida por `fase_vitoria`).
  Escudo absorvendo dano também cancela (conforme a spec registrada;
  sinergia do GDD enfraquecida, mantida por decisão).
