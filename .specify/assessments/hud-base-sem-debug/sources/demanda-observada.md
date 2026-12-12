# Source axis: demanda-observada (substrato de evidência — não é decisão)

Subagente de research, somente leitura. Pergunta alimentada: o relato do
operador é problema de comportamento observado forte o bastante para separar
`go` de `needs-clarification`? Selos e destinos de NC abaixo são do eixo.

## C-fonte-1 — "não há nenhum indicador visual exceto debug"

- Literalmente refutada pós-071 `[EV, high]`: sem F1, visível = marcadores 3D
  PNJ/súdito/nó/alavanca/ponto + barreiras/pontes/armadilhas dinâmicas
  (`main.rs:1094-1192,229-234`); painel inferior-direito Vida/Fôlego (barras
  gráficas+números), Materiais/Suprimentos (quadrados+flash), presença
  (`691-830,2403-2524`); pips/barra/contador de sincronia quando aberta/
  escalonada/concluída (`832-906,2539-2617`); barra de canalização sobre o
  avatar (`647-682,2732-2805`); mapa `M` nós/arestas/borda tracejada
  (`913-1046,2625-2678`); texto sempre-visível `[Estado]/[Progresso]` + dicas
  de teclas (`3225-3308`).
- Ressalva `[EV, high]`: `DebugAberto(true)` no startup (`1333`) — lançamento
  fresco mostra debug até F1 (`2813-2844`); texto principal exclui o debug
  (`3302-3308`).
- Verdadeira em substância pré-070 `[EV, high]`: evidência do ciclo 070 —
  base `fa7d06b` sem marcadores/painel (`ciclo-070-hud/README.md:7`); decisão
  da `hud-grafica`: 070 = marcadores + texto reorganizado, "ZERO HUD" de
  widgets (`hud-grafica/decision.md:3-4`).
- Ainda texto/debug-bound `[EV, high]`: contadores só no debug — análise de
  PNJ, autogestão, contagens de barreira/ponte/armadilha, progresso de
  alavancas, súditos/nós convertidos, ilhas controladas, hash, timings
  (`3274-3301`); objetivo/prompt só em texto (`3089-3162`); sincronia/canal/
  mapa ocultos em idle (`ciclo-071-hud/README.md:13`).

## C-fonte-2 — "testar depende do debug"

- Enfraquecida pós-071 para o loop central `[INF de EV, medium-high]`:
  ações do loop legíveis via texto principal + widgets + marcadores sem F1;
  auditoria completa do estado continua debug-texto-dependente (acima).
- Teste lógico headless ignora a HUD `[EV, high]` (research anterior C4,
  `hud-indicadores-visuais/research.md:24`).

## NC-1 (âncora do relato)

- Cabe forte em pré-070; parcialmente em pós-070 ("texto, zero HUD");
  literalmente falsa pós-071 `[EV, high]` (código/histórico).
- Run exata relatada (commit, tamanho de janela/minimizado, chassis) não
  declarada `[NV, low]` → **destino: respondida com fonte (histórico) /
  segue `[NV]` (reobservação atual); bloqueante para inferir o pós-071 só
  pela citação.**

## NC-2 (mínimo observável) — GDD §12.1 três perguntas → código

- Q1 aliados na ilha: `RotuloPresenca` textual "Ilha X: N aqui" via `ilha_em`
  + `contar_presentes` (greybox), peers de scaffold excluídos — sem
  vermelho/piscar/dificuldade 2× (`2508-2523`; GDD `963-970`) `[EV]`.
- Q2 tempo de sincronia: barra central drena por
  `fracao(restantes, TICKS_JANELA_SINCRONIA)`, pips `n/3`, vermelho em falha
  escalonada / verde latch (`2554-2616`; GDD `943-950`, retangular não
  circular) `[EV]`.
- Q3 falta para canalização: barra de fração sobre o avatar, flash vermelho
  na interrupção, cobre construir/ponte/coletar/ponto/propaganda
  (`2681-2715,2751-2799`; GDD `981-988`, sem mensagem de 1,5s) `[EV]`.
- Desvio de painel: sem linha de Ouro (só Vida/Fôlego/Materiais/Suprimentos;
  GDD `972-979` pede Ouro/Materiais/Suprimentos) `[EV]`.
- → **destino: respondida com fonte (cada pergunta tem canal não-debug no
  código); legibilidade/percepção em janela real `[NV]` (só capturas virtuais).**
