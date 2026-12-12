# Research: HUD consolidada dos gêneros — a melhor possível para o Insurgência

- **Slug**: hud-consolidada-generos
- **Created**: 2026-12-12
- **Evidence confidence (overall)**: high

> Overall = **high** para existência dos gaps/defeitos e para os padrões
> provados dos gêneros (código `[EV]` + primárias independentes); a
> legibilidade visual em janela real e o custo em ms seguem `[NV]` e são
> critérios de aceite do specify, não premissas. Selos: `[EV]` verificado na
> fonte · `[EV-ext]` primária web acessada · `[NV]` não verificado ·
> `[INF]` inferência. Mirror/`[MT]` nunca contam como 2ª fonte.

## Camada por eixo (pergunta + responsável + destino de cada NC)

Pergunta decisória: *"que evidência separa `go` de
`kill`/`needs-clarification` para um ciclo consolidado de HUD de gênero?"*
Parada: saturação decisória dentro do teto de 6 eixos (5 usados; adversarial
fundido em `premortem`).

| Eixo | Verificação central | Destino das NCs |
|---|---|---|
| `demanda-observada` | Rejeição repetida é comportamento observado; premissas literais parcialmente falsas/misordenadas; âncoras de aceite já existem no GDD §12 | NC-1 respondida com fonte (âncoras GDD/contagens 072); escores do comparativo colado seguem `[NV]` (documento ausente do worktree — re-derivados aqui do código) |
| `prior-art` | Minimapa persistente, cast bar no ator, command card com hotkey, tracker, triagem e lentes: provados e transferíveis sem rede/turnos; frames de ult, idle-recovery e salto de câmera: bagagem | NC-1 alimentada (mínimo provado por gênero) |
| `alternativas-e-inação` | A não-fazer / B corretiva / C consolidada / D completa com custos reais no código; `sinais` do sim é fonte de feed viável (cursor read-not-drain); cooldowns representáveis do espelho | NC-2 respondida `[EV]` alta (espelho representável, remoto `[NV]`); NC-3 respondida (appetites por opção ancorados nos itens DEFER do 072) |
| `restrições-locais` | Sem rede no Cargo; `sinais` entra no hash (drenar diverge); zero persistência de customização hoje; teto ~600 LOC/PR; venue sem janela + bug de present-mode sob Xvfb | NC-2 fronteira confirmada; NC-3 bounda o shape (fatiar) |
| `premortem` | Latch perde gatilho same-tick (criação+consumo da memória escalonada no mesmo tick, amostragem por frame); clutter a 1280×720 já presente; escala ≤800px; teatro de evidência; drift de docs; explosão de escopo vs orçamento de ACR | Riscos nomeados por item (não-carregantes da existência do problema; carregantes do desenho do specify) |

## Registro de claims carregáveis

| ID | Afirmação | Selo/confiança | Destino |
|---|---|---|---|
| CL-1 | “Quase nada mudou” entre ciclos | Literalmente falsa `[EV, alta]` (070 +649 marcadores/texto; 071 +995 widgets; 072 +296 correções); verdadeira como continuidade arquitetural `[INF, média-alta]` | Não carrega sozinha; carrega redefinida em CL-3 |
| CL-2 | “Comparativa não aplicada” | Temporalmente impossível p/ itens que o 072 já entregou (latch/formas/fontes) `[EV, alta]`; verdadeira p/ resíduos P1 minimapa/P2 callouts/escala `[EV, alta]` | Carrega a ordem do ciclo: aplicar o que o comparativo **pós-072** nomeou |
| CL-3 | HUD atual não responde sozinha às perguntas de jogo (espaço/aliados/vitória) | `[EV, alta]` código: sem minimapa persistente, sem frames, vitória só no debug recolhido, eventos do sim sem consumidor | **Carrega o problema** |
| CL-4 | Minimapa persistente + cast bar + tracker + triagem são mínimos provados transferíveis | `[EV-ext, high]` ≥2 editoras (Valve, Blizzard, World's Edge, Paradox/2K) (`prior-art`) | Carrega o shape |
| CL-5 | Latch de falha perde gatilho same-tick | `[EV, alta]` mecanismo (fases do sim + amostragem por frame do cliente); frequência `[INF, média]` | Carrega item P0 do conceito |
| CL-6 | Contraste do mapa não-controlado e truncamento da dica a 720p | `[EV, alta]` calculado/inspecionado nas capturas do 072 | Carrega item P0 |
| CL-7 | Aliados remotos representáveis hoje | Refutada `[EV, alta]`: zero rede; só sólido local+scaffold (`NC-2`) | Bounda o shape (frames = espelho rotulado) |

Contrafactual: se CL-3 fosse falsa (HUD atual já responde espaço/aliados/
vitória na tela primária), a disposição viraria corretiva-mínima — o código
mostra que é verdadeira, logo o ciclo é consolidado, não só corretivo.

## Users & Demand

- Usuário real hoje: o operador testando em sessão local; rejeição repetida
  observada em dois ciclos (070 “ZERO HUD” no registro; verbatim pós-072)
  `[EV, média-alta]` (`demanda-observada`). A demanda nomeável (JTBD) é
  *testar/jogar lendo a tela, não o debug* — já contratada no GDD §12.1 e
  cumprida só parcialmente (vitória/eventos/espaço ainda exigem F1/M/texto).
- Critérios de aceite deriváveis sem inventar métrica: as 3 perguntas do
  GDD §12.1; §12.3 (sincronia 5,0s `n/3`, canal ≤0,2s, painel ≤15% nunca
  cobrindo a sincronia — com o desvio já registrado da linha de Ouro
  ausente); §12.4 (≥4,5:1, cor+número+forma); contagens do 072
  (`problem.md` anterior). Minimapa/callouts **não** têm âncora no §12 —
  adotá-los é decisão nova deste assess (`decide`), não aceite herdado.

## Prior Art

- Interno: 070 = marcadores+texto (rejeitado como “ZERO HUD”); 071 =
  widgets (aceito como superfície, estados interativos `[NV]`); 072 =
  promoção/correção (aceito como base testável, rejeitado como teto).
  Padrão interno: cada ciclo entregou a camada anterior sem a superfície
  espacial nem o canal de eventos `[EV, alta]`.
- Externo provado e transferível sem rede/turnos/câmera roaming:
  minimapa persistente como superfície de objetivos (Valve, World's Edge,
  Blizzard) `[EV-ext, high]`; cast bar no ator com interrupção não-cor
  `[EV-ext, high]`; command card de slots fixos com hotkey impressa
  (forma degenerada já existe: prompt contextual) `[EV-ext, high]`;
  triagem toast-vs-alerta com urgência (Paradox/Firaxis) `[EV-ext, high]`;
  lentes como toggle de overlay sobre o schematic `[EV-ext, med-high]`;
  tracker de objetivo sob o minimapa (Blizzard WoW) `[EV-ext, high]`.
- Bagagem que **não** transfere agora: frames com ult/morte de rede, shop,
  salto de câmera por alerta, idle-recovery de trabalhadores, fluxo por
  turno do ledger, fog-of-war (sem regra de visão no GDD) `[EV, alta]`.
- Falhas de cópia cega: Civ VII (info escondida → meses de follow-up),
  SMITE (rebuild acoplado desativado), AoE IV (zoom sem escala de glifos =
  ilegível) `[EV-ext, high/méd]` (`prior-art`, `premortem` #7).

## Market & Context

- Sem mercado externo: o “concorrente” é o custo de oportunidade de cada
  sessão de teste continuar dependendo de debug/texto para espaço, vitória
  e eventos `[EV, alta]`, e o custo de rejeição repetida do operador
  (comportamento observado em 2 ciclos) `[EV, média-alta]`.
- Não fazer nada (alternativa A) preserva os defeitos P0 nomeados no
  comparativo pós-072 e contraria a direção já decidida nos itens DEFER
  6–8 do assess anterior `[EV, alta]` (`alternativas`).

## Data & Constraints

- Sem rede: cliente = `bevy 0.20.1 (3d,ui)` + `insurgencia-sim`; nenhum
  socket/Lightyear apesar do ADR-004 `[EV, alta]`. Prontidão de aliado é
  representável do espelho (`jogadores` BTreeMap com vida/fôlego/cooldowns/
  ticks) `[EV, alta]`; semântica remota/liveness é `[NV]` até existir rede.
- Determinismo: `sinais` entra no `hash_estado()` — feed deve ler por
  cursor sem drenar/mutar o VecDeque do espelho `[EV, alta]`; o sim expõe
  7 tipos de evento em `sinais` (gás, expulsão, sincronia iniciada, ilha
  convertida/perdida, alavanca reiniciada, ponto esgotado) `[EV, alta]`,
  mas é log esparso, não histórico completo.
- Customização persistida: inexistente hoje (zero fs/serde/config no
  cliente; estado em memória; teclas literais) — persistência nova exige
  porta+adaptador e depende fora do `--locked` atual `[EV, alta]`.
- Gate/venue: `./verify.sh` (fmt por último), screenshots before/after
  obrigatórios versionados em PR de UI, proibido abrir janela no display do
  operador; sob Xvfb o present-mode do Bevy 0.20.1 falha sem DRI3 — estados
  interativos exigem readback headless ou ficam `[NV]` `[EV, alta]`.
- Teto prático ~600 LOC revisáveis/PR e orçamento de 2 rodadas de ACR: o
  ciclo 072 (296+/80− no cliente) já consumiu as 2 rodadas `[EV, alta]` —
  consolidação exige fatiamento declarado, não um PR monolítico.
- Acessibilidade: piso local ≥18px cumprido `[EV]`; contraste do mapa
  não-controlado 1,38–1,69:1 reprova `[EV, alta]`; resize 200%,
  narração e remapeamento ausentes e fora de escopo até aqui `[EV, alta]`.

## Evidence Against the Idea

- Consolidated scope is the exact failure shape of the premortem #7:
  each new surface (minimap, frames, feed, slots) multiplies interactive
  states that the current capture path cannot prove (present-mode bug),
  and the 072 cycle already burned both ACR rounds on a 296-line diff.
  A monolithic “best possible” PR is the most likely way to ship a second
  rejection with more surface area.
- Clutter is already at the limit at 1280×720 (premortem #2): the main
  panel truncates the key hints and covers the Meio island; adding
  always-on surfaces without fighting for space repeats Civ VII's
  launch mistake (info everywhere, readable nowhere).
- Frames/feed built on scaffold peers risk being theater: without network,
  “allied readiness” is presence of fixtures, and the operator may reject
  it as fake — the labelling requirement in the shape is load-bearing.
- Scale collapse ≤800px is unaddressed in every option that keeps fixed-px
  geometry; consolidation that ignores it ships the same `[NV]` acceptance
  hole as 072.

## Gaps & Open Questions

- NC-1 destino: **respondida com fonte** — âncoras GDD §12.1/§12.3/§12.4 +
  contagens do 072; adoção de minimapa/callouts como critério novo é
  decisão deste decide (item próprio na matriz), não aceite herdado.
- NC-2 destino: **respondida com fonte** `[EV, alta]` — espelho
  representável (com rotulagem de scaffold), remoto segue `[NV]` até rede;
  herdada ao define só como fronteira de escopo.
- NC-3 destino: **respondida com fonte** — appetites por opção ancorados
  nos ratings DEFER do 072 + custos medidos no código; a escolha de
  appetite é do shape/decide, com fatiamento obrigatório no specify.
- `[NV]` não-carregantes (risco nomeado): custo ms/frame das novas
  superfícies (se alto, o specify fatia minimapa/feed); legibilidade
  visual dos estados novos (captura readback headless é pré-condição de
  aceite, não premissa); frequência real do latch same-tick em jogo manual
  (se zero na prática, o item P0 vira só robustez — permanece barato).

## Sources

Acesso 2026-12-12. Locais (worktree `hud-consolidada-generos`, base
`origin/dev` @ `cd7d06d`): `crates/cliente/src/{main,lib}.rs`,
`crates/sim/src/lib.rs`, `docs/GDD - Insurgência.md` §12,
`.specify/assessments/hud-base-sem-debug/`, `specs/072-hud-base-sem-debug/`,
`.specify/validations/hud-base-sem-debug/`,
`docs/evidencias/ciclo-072-hud/`, `AGENTS.md`, constituição, `verify.sh`.

Externas primárias: Valve Dota 2 HUD (https://www.dota2.com/700/hud) ·
Blizzard SC2 Game Guide (https://news.blizzard.com/en-us/article/4552955/game-guide-special-control) ·
World's Edge AoE (https://www.ageofempires.com/news/ageiv_seasonfour_update_60878) ·
Firaxis Civ VII UI (https://civilization.2k.com/civ-vii/news/message-from-firaxis-games/) ·
Paradox Stellaris Wiki/2K Civ VI (https://stellaris.paradoxwikis.com/Main_interface) ·
W3C WCAG 2.2 (https://www.w3.org/TR/WCAG22/). Detalhe por afirmação em
`sources/{demanda-observada,prior-art,alternativas-e-inacao,restricoes-locais,premortem}.md`.

Disposição provisória por item (formato do decide): integridade da
sincronia (latch same-tick) ADOPT · contraste/escala P0 ADOPT · minimapa
persistente ADOPT (forma consolidada) · faixa de vitória ADOPT · feed de
eventos ADOPT · slots de ação/cooldown ADOPT · frames do espelho rotulados
ADOPT · customização persistente DEFER · pausa/lentes DEFER · HUD do zero
REJECT · higiene de docs ADOPT. Matriz completa no `decision.md`.
