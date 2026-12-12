# Decision: bots locais determinísticos

- **Slug**: bots-locais
- **Decided**: 2026-12-12
- Verdict: go
- **Artifacts reviewed**: intake.md (presente) | research.md (presente) | problem.md (presente) | concept.md (presente)
- **Concept**: .specify/assessments/bots-locais/concept.md@2026-12-12

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | strong | Solo com fixtures passivas não exercita vitória/grupo em escala; rede bloqueada por NC-3 (`rede-real`) `[EV, alta]`. |
| Evidence strength | strong | Desenho mínimo convergente em 2 diagnósticos independentes sobre o código (`sim` zero mudança, LOC ≈200–250) `[EV, alta]`. |
| Value vs. inaction | strong | Fecha o passo C da sequência do assess 076 com consumidor nomeado (testador solo) `[EV]`; inação mantém fixtures como teto de prova. |
| Feasibility / appetite fit | adequate | Opção A é `small/medium` fatiável: policy pura + testes antes da flag; GUI é espelho, harness é o oráculo. |
| Strategic fit | strong | É a sequência preferida registrada no assess da rede (`rede-real/concept.md`), sem invocar NC-3 nem tocar a ADR-004. |
| Risk posture | adequate | Riscos nomeados (teatro, GUI×harness, paridade CLI impossível) com mitigações no conceito (rótulo, prova na lib, escopo declarado). |

## Matriz de disposições

| Item | Disposition | Justificativa (1 linha) |
|---|---|---|
| 1. Policy pura `comandos_bots` na lib (BTreeMap, seq por peer, pré-validação) | ADOPT | Determinismo fora da GUI; `sim` intocado `[EV]`. |
| 2. Líderes 1/Nó emitem `propaganda_no` 1× no nível 3, spawn exato no Nó | ADOPT | Mínimo p/ vitória provável sem mover/coletar — A1/A2 do conceito. |
| 3. Flag `--bots` semeia peers 4..=10 + system antes de `avancar_simulacao` | ADOPT | Comportamento observável opt-in; default off preserva o solo atual. |
| 4. Rótulo permanente `Bots locais: N (espelho, sem rede)` na HUD | ADOPT | Anti-teatro é carregante: sem ele a captura mente (research). |
| 5. Harness tick-a-tick até `Vitoria` + hash reprodutível (2 execuções) | ADOPT | É o oráculo; GUI 1×/frame não prova hash (research). |
| 6. Bots com repertório completo (mover/coletar/construir/atacar) | DEFER | Custo/risco desproporcionais à fatia; ciclo próprio se A vingar. |
| 7. Molduras individuais p/ bots 4..=10 e equipes/funções por bot | DEFER | Clutter/sincronização por frame sem consumidor provado além do rótulo. |
| 8. Paridade com servidor CLI / flag `--espelho-local` no servidor | REJECT | Lote pré-validado a nível 1 recusa `propaganda_no`; mudar o CLI é outro ciclo. |
| 9. Alegar prova de rede/5v5 real a partir de bots locais | REJECT | 10 peers no mesmo processo nunca exercitam perda/ordem/atraso. |

Contagem `DEFER/REJECT`: 2 DEFER, 2 REJECT, 5 ADOPT (matriz ≥8 itens).

## Verdict & Rationale

**go** — trava satisfeita: problema `strong`, evidência `strong`, opção
recomendada A (`≠ none`) com appetite `small/medium`. Nem `kill` (o
caminho de vitória já existe no `sim` e a policy é aditiva) nem
`needs-clarification` (NC-B1…B3 respondidas com fonte no research).

## If go — Handoff to `/speckit.specify`

- **Problem**: solo com fixtures passivas não exercita vitória/grupo em escala.
- **Chosen approach**: Opção A do `concept.md` — policy pura + harness
  primeiro, flag `--bots` + rótulo depois, cada fatia com teste/captura.
- **In scope / out of scope**: dentro — itens 1–5; fora — repertório
  completo (6), molduras 4..=10 (7), servidor CLI (8), qualquer alegação
  de rede (9).
- **Success metrics**: ver `problem.md` §Success Metrics (harness vence
  <4000 ticks, hash reprodutível, rótulo visível em captura, gate+CI verdes).
- **Carried-forward**: custo de frame `[NV]`; aceite visual do rótulo.

## Auditoria

- `Verdict: go` presente e uniforme; contagem DEFER/REJECT = 2/2.
- Trava conferida: problem `strong` · evidence `strong` · `Recommended option: A`.
- R1: o specify subsequente deste ciclo cita este arquivo; R6 segue não
  executável (BF-007) — nunca simular issue.
