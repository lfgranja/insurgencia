# Decision: HUD base e indicadores visuais

- **Slug**: hud-indicadores-visuais
- **Decided**: 2026-12-11
- **Verdict**: go
- **Artifacts reviewed**: intake.md ✓ | research.md ✓ | problem.md ✓ | concept.md ✓ (`concept.md@2026-12-11`)
- **Concept**: .specify/assessments/hud-indicadores-visuais/concept.md@2026-12-11

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Operador relatou em primeira mão e a inspeção integral do código confirma: elementos de jogo invisíveis na cena e nenhum indicador espacial [EV C1/C2]; o GDD §12 já normatiza esses indicadores e nenhum consta implementado [EV]. |
| Evidence strength | strong | 3 eixos com leitura integral de `main.rs`/`lib.rs`, GDD §12/§16.4 linha a linha e cruzamento com ciclos 029/036/066; o único [NV] (percepção em tela) é não-carregante (NC-2). |
| Value vs. inaction | strong | Sem isto, todo teste manual de loop e toda confirmação visual (recorrentemente [NV] desde 029/036) seguem bloqueados; o custo de não fazer é o bloqueio mapeado ação a ação em research §3. |
| Feasibility / appetite | adequate | Builders procedurais e padrões de lib testável já existem; o risco é de custo/frame e legibilidade em janela — mensuráveis e mitigáveis na fase seguinte, não estruturais. |
| Strategic fit | strong | Implementa requisitos já decididos no GDD §12 sem dever novo: lê só o espelho (determinismo), zero asset proprietário/externo (soberania). |
| Risk posture | adequate | Riscos nomeados (custo/frame, cursor de escopo câmera/mapa, legibilidade sem captura) com mitigações concretas: lib pura testável, mapa DEFER, validação visual com captura exigida no roteiro. |

**Trava do go (conferida):** ① Problem validity `strong` ≥ adequate ✓ ② Evidence strength `strong` ≥ adequate ✓ ③ `Recommended option: A` (≠ none) ✓. Nenhum critério sustentado só por [NV]/[INF]; NC-2/NC-3 seguem [NV] declarados e não-carregantes.

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Marcadores espaciais dos pontos de interesse (PNJs, nós, alavancas, ponto, construções) | ADOPT | A | A | A | A | É o bloqueio central provado em código (C2); builders procedurais existentes. |
| 2. Direção/distância ao objetivo interagível + prompt contextual por alcance | ADOPT | A | A | A | A | GDD §12.3 exige destaque+ícone a ≤2 m; validações de alcance já existem no espelho. |
| 3. Painel em blocos legíveis (barras vida/fôlego/recursos; progresso e sincronia como medidores) separando o debug | ADAPT | A | A | A | A | Adaptar ao idioma de nós de UI do Bevy sem assets; valor direto no teste manual. |
| 4. Lógica de apresentação na lib pura, testável sem Bevy | ADOPT | A | A | M | A | Habilita teste do comportamento de tela; precedente `hash_curto`/geometria na lib. |
| 5. Minimapa / mapa de rotas com M (Option B) | DEFER | M | M | A | M | Pós-base: a câmera fixa já mostra o arquipélago; ganho marginal agora não paga o custo. |
| 6. Ícones/sprites externos ou asset pack | AVOID | B | M | B | B | Procedural basta; asset externo traz licença/custo/pipeline sem necessidade provada. |
| 7. Ocultar o avatar durante a Fuga pelas Sombras | DEFER | M | A | B | M | Carry-over do ciclo 068 fora da base; desejabilidade baixa para testar o loop. |
| 8. Do-nothing (manter só o painel de texto corrido) | REJECT | A | A | B | B | Não entrega nenhum goal; mantém o bloqueio integral de teste visual. |

Contagem de não-adopt: DEFER 2 (itens 5, 7), AVOID 1 (item 6), REJECT 1 (item 8) — regra ≥8 satisfeita sem carimbo. A disposição selecionada (itens 1–4, Option A) mapeia para `go` pelo mapeamento-padrão; sem divergência a justificar.

## Verdict & Rationale

**Verdict: go.** O problema é real e evidenciado em três frentes independentes (relato do operador, inventário de código, requisitos não cumpridos do GDD §12), a opção recomendada cabe no apetite com o pipeline procedural existente, e os riscos residuais são de medição/validação visual na fase seguinte — não de conceito. A evidência fraca da fala literal (“nenhum indicador de nada”) foi corrigida pelo research sem enfraquecer o núcleo do problema: faltam indicadores espaciais e legibilidade, e é isso que a Option A entrega.

## If go — Handoff to `/speckit.specify`

- **Problem**: quem testa manualmente não vê onde agir nem o progresso das ações — só um bloco de texto corrido de debug; elementos de jogo são invisíveis na cena.
- **Chosen approach**: Option A de `concept.md` (indicadores espaciais mínimos procedurais + prompt contextual + direção/distância ao objetivo + painel em blocos com medidores, lógica de apresentação na lib pura testável), appetite `small`.
- **In scope**: marcadores/meshes dos pontos de interesse a partir do espelho; prompt por alcance; bloco de estado legível separado do debug; testes de lib para a lógica de apresentação; validação com captura de tela no roteiro.
- **Out of scope**: minimapa/mapa M (DEFER), ícones externos (AVOID), câmera que segue avatar, gamepad/toque, ocultar avatar na Fuga (DEFER), qualquer mudança no núcleo/simulação.
- **Success metrics**: testador identifica alavancas/ponto/PNJs/nós e lê progresso de canalização/sincronia só pela tela (captura no roteiro); suíte verde com a lógica de apresentação coberta na lib.
- **Carried-forward open questions**: NC-2 (janela normal×minimizada do relato — [NV] não-carregante; confirmar com captura), NC-3 (gamepad/toque para o specify), custo/frame aceitável dos widgets (medir na implementação).
