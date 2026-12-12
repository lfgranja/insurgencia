# Decision: HUD base testável sem depender de debug

- **Slug**: hud-base-sem-debug
- **Decided**: 2026-12-11
- Verdict: go
- **Artifacts reviewed**: intake.md (presente) | research.md (presente) | problem.md (presente) | concept.md (presente)
- **Concept**: .specify/assessments/hud-base-sem-debug/concept.md@2026-12-11

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | strong | Superfície primária texto/debug-bound, duplicação, contradição de sincronia e cor-só presentes no código pós-071 `[EV, high]` (`research.md` CL-2/CL-4/CL-5). |
| Evidence strength | adequate | Existência e defeitos `[EV]` alta em código/GDD/registros internos; legibilidade em janela real, escala HiDPI e custo ms/frame `[NV]` — carregados como aceite do specify, não como premissa. |
| Value vs. inaction | strong | Custo recorrente por sessão de teste (ler debug/parede de texto, conferindo o mesmo estado em duas superfícies) e contradição com GDD §12.1 `[EV]`; não fazer mantém CL-2/CL-4/CL-5 intactos. |
| Feasibility / appetite | adequate | Mecanismos existem (toggle F1, widgets 070/071, `UiScale` sem uso, lib pura testada) `[EV]`; appetite medium na Opção A, com risco de geometria px-fixa no item 5. |
| Strategic fit | strong | É o contrato do próprio GDD §12 (três perguntas sem explicação prévia, contraste, cor+número+forma) `[EV]`; sem rede nova, sem stack nova, com screenshots obrigatórios de UI. |
| Risk posture | adequate | Riscos nomeados no premortem (6 presentes) com mitigação dentro do conceito A; regressão de quem testa pelo debug e custo/frame seguem `[NV]` a validar no specify. |

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Debug recolhido por padrão, com visibilidade inicial sincronizada no spawn | ADOPT | A | A | A | A | F1 já alterna por `Visibility` `[EV]`; hoje nasce ligado e o spawn não nasce oculto — correção pequena, ganho direto em CL-2. |
| 2. Painel principal delimitado (fundo, largura, colapso) e fonte única de recursos (sem duplicar texto × gráfico) | ADOPT | A | A | A | A | Elimina a duplicação Vida/Fôlego/Materiais/Suprimentos `[EV]` e o overflow sem bound do texto principal. |
| 3. Sincronia com fonte única (texto = medidor) e latch de falha visível no gatilho escalonado | ADOPT | A | A | A | A | Corrige CL-4: hoje sucesso tem latch de 45 ticks e falha, nenhum `[EV, high]`. |
| 4. Redundância não-cor para convertido (súdito/Nó) e interrupção de canalização | ADOPT | A | M | A | A | CL-5 viola o piso do GDD §12.4 `[EV]`; a forma exata (símbolo/contorno/rótulo) é escolha do specify. |
| 5. Piso mínimo de legibilidade: rótulos primários ≥18px, fundo no texto principal, escala mínima sem overflow em janelas estreitas | ADOPT | M | M | A | A | CL-6 `[EV]`; `UiScale` existe sem uso `[EV]`, mas a geometria px-fixa é o risco de appetite. |
| 6. Minimapa schematic persistente (self-dot, controle, marcadores de objetivo) | DEFER | M | B | M | M | Opção B (appetite large): hoje o mapa nem sincroniza fechado `[EV]`; decidir após a Opção A provada por capturas. |
| 7. Frames de aliados remotos e feed de prontidão/ult por rede | DEFER | B | B | M | B | NC-3 `[EV, alta]`: zero rede no Cargo; remoto não-representável, só espelho local. |
| 8. Customização plena (posições/presets/temas) e acessibilidade completa (alto-contraste configurável, daltonismo, narração, remapeamento) | DEFER | M | B | M | M | Além do piso do item 5; sem evidência de necessidade em teste real hoje, entra depois da base provada. |
| 9. HUD nova do zero substituindo widgets 070/071 | REJECT | B | B | B | B | Reutilizar o que existe em código `[EV]`; reconstrução sem âncora repete o erro 070 e a lição de familiaridade do gênero. |
| 10. Capturas before/after dos estados interativos (sincronia aberta/escalonada, canalização ativa/interrompida, mapa aberto) como aceite | ADOPT | A | M | A | A | Regra de venue/screenshot de UI `[EV, alta]`; hoje esses estados são `[NV]` nas evidências. |

Divergência declarada: itens 6–8 `DEFER` e 9 `REJECT` não bloqueiam o `go`
porque estão fora do conceito recomendado (Opção A) e do appetite medium —
o veredito segue a trava do conceito recomendado (§5), não o mapeamento
item a item. Contagem `DEFER/AVOID/REJECT`: 3 DEFER, 0 AVOID, 1 REJECT.

## Verdict & Rationale

**go** — a trava está satisfeita: ① Problem validity `strong` (≥ adequate),
② Evidence strength `adequate` (≥ adequate; os `[NV]` são de prova visual/
runtime e viram critérios de aceite, não premissas), ③ conceito recomendado
presente e `Recommended option: A ≠ none` (`concept.md`, appetite medium).
A frase literal do relato está superada pós-071, mas o problema redefinido
por evidência de código — superfície primária ainda texto/debug-bound, com
contradição de sincronia, duplicação, cor-só e overflow — é real, nomeado
no GDD §12 e corrigível reaproveitando o que já existe. `kill` não se
aplica (não é problema-fantasma nem custo>valor dentro do appetite A);
`needs-clarification` não se aplica porque NC-1/NC-2/NC-3 têm destino no
research e os resíduos `[NV]` são validáveis no specify sem mudar a
disposição.

## If go — Handoff to `/speckit.specify`

- **Problem**: testar/jogar exige ler debug e parede de texto como superfície
  primária; a tela primária não responde sozinha às três perguntas do GDD
  §12.1 sem duplicação, contradição, cor-só ou overflow.
- **Chosen approach**: Opção A do `concept.md` — promoção mínima com
  correções (itens 1–5 e 10 da matriz): debug recolhido por padrão e
  sincronizado, painel principal delimitado sem duplicar recursos,
  sincronia texto=medidor com latch de falha, redundância não-cor,
  piso de legibilidade/escala, capturas interativas pareadas de aceite.
- **In scope / out of scope**: dentro — itens 1–5 e 10; fora — minimapa
  persistente (6), frames/feed remotos (7), customização/acessibilidade
  plena (8), HUD do zero (9), rede/stack nova e regras canônicas novas.
- **Success metrics**: ver `problem.md` §Success Metrics (0 dependência
  primária do debug; 0 contradições de sincronia nos 4 estados; 0 duplicação
  de recursos; 0 estados primários cor-só; 0 rótulos primários <18px/sem
  fundo; capturas interativas versionadas em venue virtual).
- **Carried-forward open questions**: NC-2-resíduo (legibilidade/escala em
  janela real e minimizada + custo ms/frame — validar com capturas pareadas
  e medição); NC-3-resíduo (prontidão só no espelho local até rede existir);
  NC-1-resíduo (build exata do relato segue `[NV]`, não bloqueante).

## Auditoria (§7 do prompt do ciclo)

- `Verdict: go` presente e uniforme (campo EN canônico); contagem
  DEFER/AVOID/REJECT = 3/0/1 registrada acima (matriz ≥8 itens com rejeições
  declaradas — sem carimbo limpo).
- Trava conferida item a item: problem `strong` ≥ adequate · evidence
  `adequate` ≥ adequate · `Recommended option: A ≠ none` em `concept.md`.
- Nenhum `[NV]`/`[INF]` sustenta `strong`; nenhum critério sustentado só por
  `[NV]`/`[INF]` acima de `needs-clarification` (evidence = adequate com
  base `[EV]` de código/GDD).
- `Concept:` declarado com path@data; `Artifacts reviewed:` completo.
- Menção a specify com R1 ao lado: executar `/speckit.specify` exige gatilho
  explícito do operador citando este `decision.md` com `Verdict: go` (R1);
  este assess para aqui, sem specify/implementação neste disparo.
