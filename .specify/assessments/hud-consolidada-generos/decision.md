# Decision: HUD consolidada dos gêneros para o Insurgência

- **Slug**: hud-consolidada-generos
- **Decided**: 2026-12-12
- **Verdict**: go
- **Artifacts reviewed**: intake.md (presente) | research.md (presente) | problem.md (presente) | concept.md (presente)
- **Concept**: .specify/assessments/hud-consolidada-generos/concept.md@2026-12-12

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | strong | Superfície primária texto-bound sem espaço/vitória/eventos legíveis e rejeição repetida observada `[EV, alta]` (`research.md` CL-3). |
| Evidence strength | strong | Defeitos e ausências `[EV]` em código do snapshot + padrões provados com ≥2 primárias independentes por editora (`research.md` CL-4/CL-5/CL-6); `[NV]` só de prova visual/custo, não da existência. |
| Value vs. inaction | strong | Não fazer preserva P0s baratos e a rejeição serial do operador `[EV]`; o custo recorrente por sessão supera o da fatia corretiva incluída na consolidada. |
| Feasibility / appetite fit | adequate | Opção B é `large` mas fatiável: mecanismos existem (estado público do espelho, `sinais`, nós do mapa, helpers puros) `[EV, alta]`; remoto/persistência fora do appetite. |
| Strategic fit | strong | É o contrato do GDD §12 estendido pelos itens DEFER 6–8 do assess 072, agora ativados por evidência comparativa; sem rede/stack nova. |
| Risk posture | adequate | Premortem nomeia clutter, escala, evidência e escopo com mitigações no conceito (fatiar, desplazar texto, readback headless); custo ms/frame e aceite dos frames-scaffold seguem `[NV]` a validar. |

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Latch da sincronia robusto ao gatilho same-tick (armar pelo salto da soma de gás) + teste de integração medidor×texto | ADOPT | A | A | A | A | CL-5 `[EV, alta]`: hoje a borda amostrada por frame pode nunca armar; custo é helper puro + wiring. |
| 2. Higiene de docs do 072 (latch “gás local” em validate/converge/plan, tasks marcadas, contagens da evidence) | ADOPT | A | A | A | M | Drift provado `[EV, alta]`; barato, destrava claims honestos do ciclo seguinte. |
| 3. Contraste: rótulos do mapa não-controlado e texto do debug ≥4,5:1 por construção (medir uma vez, fechar a divergência 4,29 vs ≥8,18) | ADOPT | A | A | M | A | CL-6 `[EV, alta]`; piso do GDD §12.4 já adotado, só falta cumprir no mapa/debug. |
| 4. Painel principal sem truncamento: altura máxima legível a 720p/800px (dica encurtada ou recolhível), nunca cobrindo a sincronia | ADOPT | A | M | A | A | Truncamento visível na captura 072 `[EV]`; §12.3 limita o painel a ≤15% e fora da sincronia. |
| 5. Minimapa schematic persistente do espelho (self-dot, controle de ilhas, marcadores de objetivo/alavanca/ponto com forma+cor+rótulo), substituindo espaço do painel de texto | ADOPT | M | M | A | A | CL-4 `[EV-ext, high]`: superfície de objetivos provada em 3 gêneros; sem rede/turnos; item 6 DEFER do 072 ativado pela evidência. |
| 6. Faixa primária de vitória/objetivos (ilhas, nós, alavancas) sempre visível, sem F1 | ADOPT | A | A | A | M | Hoje a vitória inteira mora no debug recolhido `[EV, alta]` (premortem #6 do comparativo); custo = reaproveitar contadores já coletados. |
| 7. Feed transitório de eventos do sim (`sinais` por cursor read-not-drain, máx. visível curto + log no debug) | ADOPT | A | M | A | M | 7 tipos de evento já emitidos e sem consumidor `[EV, alta]`; cursor preserva o hash por construção. |
| 8. Slots das ações do jogador local com recarga em barra (ações com ticks no sim), tecla impressa no slot | ADOPT | M | M | M | M | Forma degenerada já existe (prompt contextual); prontidão em ticks de texto hoje `[EV]`; sem inventário de habilidades novo. |
| 9. Frames de presença/prontidão dos peers do **espelho** (vida/fôlego/gás/recargas), rotulados como locais/scaffold | ADOPT | M | M | M | B | NC-2 `[EV, alta]`: representável do espelho; semântica remota segue fora — o rótulo é o que separa evidência de teatro. |
| 10. Captura headless reproduzível dos estados interativos (readback sem janela, versionado no repo) como pré-condição de aceite de cada fatia | ADOPT | M | M | A | A | Premortem #5 `[EV, alta]`: cópias descartáveis não reproduzem do head do PR e Xvfb esbarra no present-mode; sem isto, cada fatia nasce `[NV]`. |
| 11. Customização persistente (escala/opacidade/posições), pausa/velocidade de teste, lentes, narração/remapeamento/paleta | DEFER | M | B | M | M | Sem persistência hoje nem consumidor além do teste local (`alternativas` D); reavaliar após a base consolidada provada. |
| 12. HUD nova do zero, assets externos, segunda câmera (`ViewportNode`) ou fog-of-war inventado | REJECT | B | B | B | M | Reusa schematic/nós/helpers existentes; câmera extra teve custo `[NV]` e fog não tem regra no GDD — copiar o gênero aqui seria inventar jogo. |

Divergência declarada: item 11 `DEFER` e item 12 `REJECT` não bloqueiam o
`go` porque estão fora do conceito recomendado (Opção B fatiada) e do
appetite declarado — o veredito segue a trava do conceito recomendado,
não o mapeamento item a item. Contagem `DEFER/AVOID/REJECT`: 1 DEFER,
0 AVOID, 1 REJECT (matriz ≥8 itens com rejeições declaradas).

## Verdict & Rationale

**go** — a trava está satisfeita: ① Problem validity `strong` (≥ adequate),
② Evidence strength `strong` (≥ adequate; os `[NV]` são de prova visual/
custo e viram pré-condições de aceite, não premissas), ③ conceito
recomendado presente com `Recommended option: B ≠ none` (appetite large
**fatiado**, fatias ≤ teto revisável com captura+ACR próprias). Nem `kill`
(não é escopo fantasioso: cada elemento do item 3–9 tem mecanismo presente
no código ou padrão primário nos gêneros) nem `needs-clarification` (as
três NCs têm destino único no research; NC-2 virou fronteira de escopo —
espelho rotulado — e não pergunta aberta).

## If go — Handoff to `/speckit.specify`

- **Problem**: sem abrir debug/mapa sob tecla, o jogador não responde onde
  está, quem está pronto, qual é a vitória nem o que acabou de acontecer.
- **Chosen approach**: Opção B (Base consolidada fatiada) do `concept.md` —
  fatia 1 = itens 1–4 + 10 (correção P0 + captura headless reproduzível);
  fatias seguintes = 5 (minimapa), 6–9 (vitória, feed, slots, frames do
  espelho), cada uma como incremento entregável próprio.
- **In scope / out of scope**: dentro — itens 1–10 da matriz; fora —
  customização persistente/pausa/lentes/narração (11), rede e prontidão
  remota, HUD do zero/câmera extra/fog (12), regras canônicas novas.
- **Success metrics**: ver `problem.md` §Success Metrics (3 perguntas sem
  F1/`M`; zero contradição nos 4 estados + same-tick; ≥4,5:1 nominal em
  todo rótulo primário; zero corte/sobreposição a 720p e 800×600; feed
  visível; capturas headless de todos os estados novos ou `[NV]` nomeado
  por estado).
- **Carried-forward open questions**: custo ms/frame agregado (medir na
  fatia 1); frequência prática do same-tick (teste de integração define);
  aceite dos frames-scaffold rotulados (operador, na prova visual).

## Auditoria (§7 do prompt do ciclo)

- `Verdict: go` presente e uniforme (campo EN canônico); contagem
  DEFER/AVOID/REJECT = 1/0/1 registrada acima.
- Trava conferida item a item: problem `strong` ≥ adequate · evidence
  `strong` ≥ adequate · `Recommended option: B ≠ none` em `concept.md`.
- Nenhum `[NV]`/`[INF]` sustenta `strong` sozinho: problem/evidence/value/
  strategic ancoram em `[EV]` de código + primárias; nenhum critério
  sustentado só por `[NV]/[INF]` acima de adequate.
- `Concept:` declarado com path@data; `Artifacts reviewed:` completo.
- Menção a specify com R1 ao lado: executar `/speckit.specify` exige
  gatilho explícito do operador citando este `decision.md` com
  `Verdict: go` (R1); este assess para aqui, sem specify/implementação
  neste disparo. R6 segue não executável (BF-007) em qualquer disparo
  futuro — nunca simular issue.
