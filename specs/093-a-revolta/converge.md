# Converge — 093-a-revolta (append-only)

## 2026-12-17 — 1ª entrada (Camponês R: A Revolta)

- Token `a_revolta` no `sim` (26→27): sem destino (7ª exceção), 45 de
  Fôlego + 20 Suprimentos (débito imediato), recarga 3300t (110 s),
  nível 6, bloqueada por silêncio, recusa `RevoltaEmRecarga` (nova);
  razões `#[expect]` atualizadas para 27 ações.
- `Paramilitar { id, dono, equipe, posicao, pv, ataque_ticks, ticks_restantes }`
  em `paramilitares`/`proximo_paramilitar_id` no `Mundo`; 3 por cast em
  offsets fixos de 2 m, 200 PV, equipe do dono, 360 ticks (12 s);
  `avancar_paramilitares` decrementa recarga/duração, ataca o jogador de
  equipe diferente mais próximo a ≤2 m com `DANO_ATAQUE_PNJ` na cadência
  `TICKS_ATAQUE_PNJ` e remove expirados. Hash cobre recarga e
  paramilitares.
- Adaptações declaradas: sem deslocamento/seguir (PNJ do protótipo não
  se move); paramilitares não são alvo de ataque neste ciclo; sem
  velocidade de ataque; sem itens.
- Cliente: `Digit4`, sistema separado `solicitar_a_revolta`, 14º slot
  `4 Revolta`, fileira recalibrada (compacto 52/4/796 → 620,9px físicos
  ≤ 640; normal 1184), fonte compacta 12px, rótulo do feed. Servidor
  diff zero em produção (27 ações / 20 com destino).
- Prova: 4 testes novos no `sim` (invocação/expiração/custo/sinal;
  ataque a inimigo sem atingir aliado; guardas/recarga/nível/silêncio;
  hash) + suíte 213; lib 39; servidor 20; `./verify.sh` ALL STAGES OK
  (300 testes); 5 gates Python PASS.
- R6 (`taskstoissues`) não executável neste alvo (BF-007).
- Baseline append-only: entrada adicionada ao
  `converge-append-only-baseline.json` (+1).

## 2026-12-17 — 2ª entrada (rodada ACR + rename)

- Rename solicitado pelo operador: `milicianos` → `paramilitares`
  (conotação de "milícia" em pt-BR-BR difere do sentido do GDD), com
  glossário "força paramilitar, guarda civil, grupo armado, exército
  irregular" na primeira ocorrência da spec/README; captura do depois e
  mídia regeradas; baseline re-hashado.
- ACR independente (contexto limpo, sem autoavaliação): sem
  bloqueadores; 2 médios + lows/advisories tratados.
- [medium] `geometria_vertical_janela` e o cliente ainda usavam 13 slots:
  corrigido para 14 (lib, main e teste).
- [medium] Critério do GDD "paramilitares contam como Súditos" não
  implementado: declarado fora do escopo na spec, junto da execução
  instantânea (sem o 1 s) e da convenção de expiração (359 ticks de ação).
- [low] `validar_a_revolta` recusa jogador morto (`AcaoBloqueada`) e
  `aplicar_a_revolta` não age com partida encerrada.
- [low] Razões `#[expect]` 26→27 ações.
- [low] Teto de largura (90% normal / 96% compacto) documentado: com 14
  slots a fileira é apertada pelo contêiner e os slots encolhem ~2 px em
  1280px; a âncora de 1184px é o layout natural, não o renderizado.
- [advisory] Registrados: `proximo_paramilitar_id` fora do hash
  (consistente com os demais contadores `proxima_*_id`); `pv`/`dono` sem
  rota de dano neste ciclo (declarado); `equipe` nunca ≠ 0 em produção
  (o cliente não a altera; só testes exercitam o ataque).
- Evidência do passo 6 preenchida com a captura versionada.
