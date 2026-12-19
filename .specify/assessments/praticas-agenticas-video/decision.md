# Decision: práticas de desenvolvimento agêntico do vídeo

- **Slug**: `praticas-agenticas-video` · **Decided**: 2026-12-18
- **Assessment**: `praticas-agenticas-video` · estágio `decide`
- **Fonte**: S-1 YouTube `JzKqbkJtmaU` (Samin Yasar, 2026-12-16, 24:55)
- **Concept**: `.specify/assessments/praticas-agenticas-video/concept.md@2026-12-18`
- **Artifacts reviewed**: intake presente · research presente · problem presente · concept nomeado.

## Veredito

**Verdict: go**

**Go scope: conditional**

**Conditions:**
1. Nenhuma mudança de gate, CI, proteção de branch ou harness: a adoção é documental e aditiva (PR de docs), revisada por ACR independente antes do merge.
2. O item 5 (exit handover) só entra como piloto com métrica antes/depois declarada (retrabalho por sessão) e revisão após o piloto; nunca como fato.
3. Itens com disposição DEFER só voltam com o gatilho nomeado na matriz; nenhum entra "de carona".
4. Números não rastreáveis do vídeo (ex.: US$ 8.500) não são citados como fato em nenhum artefato adotado.
5. O texto adotado em `AGENTS.md` é curto (<200 linhas de instrução total, diretriz da própria Anthropic) e não duplica regras que já existem.

## Scores (sem soma/média/peso)

| Critério | Score | Justificativa ancorada |
|---|---|---|
| Problem validity | adequate | O operador pediu o assess e a decisão afeta convenções de trabalho; não há dor medida além da própria pergunta. |
| Evidence strength | adequate | Context rot e verificação têm `[EV]` forte; 10x, tradutor e handover são `[NV]`; overall medium no research. |
| Value vs cost of inaction | adequate | `[EV]` observado no PR #186: `rust-gate` skipping e `gates`/`rust` pass (run 50440272409); workflow path-aware em `.github/workflows/ci-gates.yml`. |
| Feasibility/appetite fit | strong | Tudo é documental e reversível; nenhum Tier 4 exigido para os itens selecionados. |
| Strategic fit | adequate | `[EV]` AGENTS.md do ALVO manda o fluxo por worktrees/gates; a adoção é aditiva e não toca regra do jogo nem stack. |
| Risk posture | adequate | Baixo para 1–8; itens 9–12 ficam postergados justamente por risco/evidência. |

## Loop de NCs

| NC | Classe | Rodada | Resultado |
|---|---|---|---|
| NC-1 (consumidor da decisão) | C2 | shape | Resolvida como convenção de processo do ALVO; se surgir consumidor de produto, reabre C1. |
| NC-2 (o que conta como "adotado") | C2 | shape | Resolvida como convenção documentada sem gate; mudança de gate reabre C4. |

Nenhuma NC é veredito terminal; as duas foram convertidas em escopo do conceito.

## Matriz de disposições

V = viabilidade operacional-local · P = possibilidade/feasibility · D = desejabilidade/value · I = interesse/porteiro estratégico · A|M|B = Alta/Média/Baixa.

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Checkpoint Git antes de experimento/fan-out | ADOPT | A | A | A | A | Prática já do ALVO; `[EV]` Pro Git. |
| 2. Concluir só com sinal executável (teste/compilador/hash) | ADOPT | A | A | A | A | `[EV]` Self-Debug, Reflexion, CRITIC, SWE-agent. |
| 3. Percorrer fluxo de UI e capturar prova headless | ADAPT | A | M | A | M | Evidência direta de fluxo de UI é `[NV]`; entra quando houver superfície de UI. |
| 4. Orçamento de contexto + notas estruturadas | ADOPT | A | A | A | A | `[EV]` Lost in the Middle, RULER, NoLiMa. |
| 5. Exit handover ao 2º loop | ADAPT | A | A | M | M | `[NV]` direto; adjacente favorável (multi-turno, memória) — piloto com métrica. |
| 6. Subagente com paths permitidos/proibidos + fan-out curto | ADOPT | A | A | A | A | `[EV]` docs de subagentes/worktrees; "2–4" é `[NV]`, não um ótimo. |
| 7. Prompt com informação não inferível (não jargão inflado) | ADAPT | A | A | M | M | `[EV]` direcional não monotônico (F-1, F-3, F-4). |
| 8. `AGENTS.md` curto/aditivo; hook para regra determinística | ADOPT | A | A | A | A | `[EV]` Anthropic best practices (diretriz não determinística). |
| 9. "Delusional prompting" 10x como regra | DEFER | A | M | B | B | `[NV]`; metas impossíveis aumentam trapaça (F-5). Gatilho: A/B controlado com ganho sem reward hacking. |
| 10. Tradutor de jargão como skill permanente | DEFER | A | A | M | B | Gênero `[EV]` só com métrica; receita `[NV]`. Gatilho: avaliação held-out pedido cru vs traduzido. |
| 11. Prompting multimodal por vídeo/voz | DEFER | M | M | B | B | Sem consumidor demonstrado nem medição; captura headless é o limite local. Gatilho: necessidade demonstrada. |
| 12. Assinatura fixa como regra universal | DEFER | A | A | M | B | Limites existem `[EV]`; breakeven não publicado `[NV]`. Decisão do operador, não do repo. |

**Selecionados neste ciclo**: itens 1–8 (ADOPT/ADAPT) ⇒ `go` condicional. Itens 9–12 (DEFER) **não** selecionados: ficam parqueados com gatilho. Contagem da matriz: **ADOPT=5 · ADAPT=3 · DEFER=4 · AVOID=0 · REJECT=0** (12 itens; regra ≥8 satisfeita).

## Rationale

A trava do `go` fecha item a item: problem validity `adequate` (pedido do operador e decisão com consumidor nomeado), evidence strength `adequate` (overall medium no research), e a opção recomendada é B (≠ `none`). O risco residual é conhecido e mitigável por condições verificáveis (handover sem medição direta vira piloto com métrica; números do vídeo ficam fora), e a mudança é local e reversível. Por isso `go` condicional, não `defer` nem `kill`.

## Handoff mínimo

- **Problema**: catálogo de práticas com evidência heterogênea, sem critério auditável de adoção.
- **Conceito recomendado**: Opção B — subconjunto com evidência + piloto medido do heurístico.
- **Dentro de escopo**: itens 1–8 como convenções documentais aditivas e o registro das disposições.
- **Fora de escopo**: itens 9–12, gates/CI/harness, preços de ferramentas, regras do jogo e código do produto.
- **Sucesso**: disposições registradas e sobreviventes a ACR; piloto do handover com métrica declarada.
- **Unknowns carregados**: G1 handover, G3 breakeven, G4 "2–4", G6 cobertura multi-turno.
