# Decision: rede real (ADR-004) — especificar agora?

- **Slug**: rede-real
- **Decided**: 2026-12-12
- Verdict: needs-clarification
- **Artifacts reviewed**: intake.md (presente) | research.md (presente) | problem.md (presente) | concept.md (presente)
- **Concept**: .specify/assessments/rede-real/concept.md@2026-12-12

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | strong | Sem transporte/sessão/snapshot, a tese multiplayer do GDD §14/§16.4 é indemonstrável na stack Rust `[EV, alta]` (CL-1). |
| Evidence strength | adequate | Gap e reuso `[EV]` em código; alternativas/segurança com primárias `[EV-ext]`; mas nenhum spike compilado/executado — viabilidade de integração segue `[NV]` (CL-3/CL-4). |
| Value vs. inaction | adequate | Fazer nada preserva o solo provado, mas mantém §14.3/§16.4 inalcançáveis; valor da fatia mínima é real, porém condicionado a spike/autorização. |
| Feasibility / appetite fit | weak | A = large com churn duplo + adapter ECS não provado; B = medium só em loopback confiável e diverge da ADR-004; C = small mas não é rede. Nenhuma fecha Specify sem `[NV]` carregante. |
| Strategic fit | strong | Direção é a do GDD (autoridade, conexão direta, soberania) e da ADR-004; o que falta é autorização/decisão de desvio, não alinhamento. |
| Risk posture | weak | Exposição sem CL-7 (identidade do transporte, token do operador, revalidação, rate-limit, replicação mínima) é forjável/inundável/vazante; loopback reduz o risco, o escopo público exige o spike. |

## Matriz de disposições

| Item | Disposition | Justificativa (1 linha) |
|---|---|---|
| 1. Servidor contínuo + snapshot serializável mínimo em loopback (2 clientes, hash conferido) | DEFER | É a fatia demonstrável certa, mas exige transporte escolhido (A×B) e autorização — depende do spike + NC-3. |
| 2. Lightyear integral (ADR-004) até 5v5 público | DEFER | Conforme à ADR e traz Netcode pronto (CL-3/CL-7), mas appetite large + adapter `[NV]`; reabrir só com A1 verde. |
| 3. UDP fino próprio (divergente da ADR-004) | DEFER | Reuso máximo em loopback (CL-4), mas exige novo ADR/autorização SWE e, exposto, reinventa sessão/token. |
| 4. Bots locais 5v5 como valor imediato (sem alegar prova de rede) | DEFER | Fecha jogabilidade em escala já (`small`), mas é ciclo próprio e não responde à pergunta da rede (CL-5). |
| 5. Servidor exposto sem condições CL-7 (token manual, replicação integral, join anônimo) | REJECT | Forja/inundação/vazamento provados por desenho atual + primárias Netcode/RFC (CL-7). |
| 6. Lobby/matchmaking/contas/NAT/deploy como parte da primeira fatia | REJECT | Fora do MVP no GDD §19 e sem fornecedor no Lightyear (CL-6); deploy é do SWE. |
| 7. Spike comparativo A1×B1 em loopback como próximo passo técnico | ADOPT | É o experimento que transforma `[NV]` de viabilidade em evidência — executável assim que NC-3 for decidida. |
| 8. Manter solo atual sem rede (do-nothing permanente) | REJECT | Deixa §14.3/§16.4 inalcançáveis e DEFERs dependentes sem consumidor; aceitável só como espera, não como destino. |

Contagem `DEFER/REJECT`: 4 DEFER, 3 REJECT, 1 ADOPT (matriz ≥8 itens com
rejeições declaradas). Divergência declarada: os itens 1–4 estão fora de
execução por decisão de sequência/autorização, não por falta de mérito —
o veredito segue a trava do conceito (`Recommended option: none` hoje).

## Verdict & Rationale

**needs-clarification** — a trava do `go` não se sustenta: embora problema
(`strong`) e evidência (`adequate`) passem, `Recommended option: none`
não é `≠ none` e NC-3 (autorização explícita do SWE para networking,
hoje non-goal, incluindo aceitar divergência da ADR-004 se B) é questão
de autoridade que este assess não pode responder por evidência. Some-se
o `[NV]` carregante de viabilidade: nenhum spike A1/B1 foi compilado sob
o gate, então appetite/custo de A e B são `[INF]`, não prova. Nem `kill`
(o caminho está desenhado e as primitivas existem — CL-2/CL-3/CL-4), nem
`go` (especificar agora seria escolher transporte no escuro).

### Clarificações exigidas para redecidir (uma por vez, R3)

1. **NC-3a (autorização de escopo)**: o SWE autoriza networking além de
   loopback (processos locais, sem hosting) em LAN confiável? Hosting
   público/deploy segue fora, como hoje.
2. **NC-3b (via ADR)**: aceita divergir da ADR-004 (novo ADR p/ UDP próprio)
   ou mantém Lightyear como única via de rede?
3. **Spike primeiro**: autoriza-se um ciclo-spike (sem mudar o `sim`)
   compilando A1 (exemplo oficial Lightyear headless) e B1 (`UdpSocket`
   loopback 2 peers) sob `./verify.sh`, com relatório de custo/banda?
4. **Operador do token (só se houver exposição)**: quem emite `ConnectToken`
   por servidor (chave fora de repo/cliente) no modelo convite-only?

Respondidas 1–3 (4 só se houver exposição), este assess pode ser
redecidido para `go` restrito à fatia vencedora do spike — sem novo
ciclo de pesquisa.

## If go (futuro) — Handoff

- **Problem**: sem servidor contínuo, snapshot e sessão, §14/§16.4 são
  indemonstráveis. Ver `problem.md`.
- **Chosen approach (após clarificações)**: fatia mínima loopback/LAN da
  opção vencedora do spike (A ou B), 2 clientes, hash conferido, condições
  CL-7 embutidas desde o desenho; público/NAT/5v5 fora.
- **Success metrics**: ver `problem.md` §Success Metrics (`[EV]` local +
  CI no head exato; nenhuma alegação de rede pública sem exposição real).

## Auditoria

- `Verdict: needs-clarification` presente e uniforme; contagem
  DEFER/REJECT = 4/3 (1 ADOPT) registrada.
- Trava conferida: problem `strong` ≥ adequate · evidence `adequate` ≥ adequate ·
  `Recommended option: none` ⇒ `go` bloqueado por desenho; item ADOPT é o
  spike, que é experimento de clarify, não specify.
- Nenhum `[NV]`/`[INF]` sustenta `strong`: problem/strategic ancoram em
  `[EV]` local + GDD; feasibility/risk ficam `weak` exatamente onde o
  `[NV]` mora.
- Menção a specify com R1: executar `/speckit.specify` exige gatilho
  explícito citando um `decision.md` futuro com `Verdict: go` (R1) **e**
  NC-3 decidida; este assess para aqui. R6 segue não executável (BF-007)
  em qualquer disparo futuro — nunca simular issue.
## Rodada 2 — respostas do operador e conversão (2026-12-18)

`needs-clarification` não é veredito terminal: esta rodada registra as respostas do SWE e converte.

- **NC-3a (escopo)** respondida pelo SWE: **só loopback** (processos locais na mesma máquina, sem porta pública). LAN, hosting público, contas e deploy seguem fora.
- **NC-3b (via)** respondida pelo SWE: **spike A1×B1 primeiro**; a escolha Lightyear × UDP próprio (novo ADR) fica para depois da evidência.
- **Spike (item ADOPT 7)** autorizado e executado em `tools/spike-rede/`; detalhes em `spike-rede-2026-12-18.md`:
  - B1 `[EV]`: 64 snapshots em `UdpSocket` loopback com ordem e conteúdo conferidos.
  - A1 `[EV]`: `lightyear 0.31.0` (com as features usadas) compila com `bevy_ecs 0.20.1`/Rust 1.99.1 em 2m12s; `default-features = false` sem features explícitas não compila (`ParallelCommands`); com `std,client,server,udp,raw_connection` compila e roda.
  - `[NV]`: exemplo headless executável com 2 peers, integração com o `sim`, custo/banda.
- **Veredito vigente (esta rodada): needs-clarification (estado de espera, não terminal)**
  - O contrato do alvo aceita `go|needs-clarification|kill`; o `defer` do prompt da fábrica fica registrado como espera dentro de `needs-clarification`, com o trigger abaixo.
  - **Trigger**: exemplo headless A1 executável em loopback (servidor + 2 clientes, hash conferido) com relatório de custo/banda comparado ao B1.
  - **Precondition**: autorização de loopback (concedida em 2026-12-18); LAN e exposição pública exigem nova autorização.
  - **Revisit stage**: decide (redecidir para `go` restrito à via vencedora, sem novo ciclo de pesquisa).
- O `Verdict: needs-clarification` do topo permanece como histórico; a trava do `go` segue valendo até o trigger acima.

## Rodada 3 — trigger satisfeito (2026-12-18)

O exemplo headless A1 executável foi construído em `tools/spike-rede/` (worktree `spike-a1`): servidor Lightyear + 2 clientes em UDP loopback trocando o hash canônico do `sim`; ambos confirmaram `confere=true` (detalhes em `spike-rede-2026-12-18.md`).

- **Veredito vigente (esta rodada): go**
- **Go scope: conditional**
- **Conditions:**
  1. Fatia mínima restrita a loopback: servidor contínuo + snapshot serializável do `sim` + 2 clientes, hash por tick conferido; replicação de snapshot é requisito do specify.
  2. Condições CL-7 desde o desenho: identidade sempre do transporte (nunca do payload), validação autoritativa no caminho de rede, tetos de taxa e replicação mínima; nenhuma exposição pública.
  3. ADR-004 mantida: Lightyear é a via; nenhuma dependência no workspace do produto sem spec aprovada.
  4. R6 N/A (BF-007); R4 antes de R7.
- Trava conferida: `problem` strong, `evidence` adequate (spike executado), `Recommended option: A` no campo e na prosa de `concept.md` (reavaliação datada). A justificativa do scorecard de 12/12 ("nenhum spike compilado/executado") fica superada por esta rodada; a nota `adequate` permanece válida.

## Rodada 4 — autorização ampliada (2026-12-19)

O SWE autorizou **rede além de loopback** (operador, nesta data). Interpretação registrada: LAN confiável; hosting público, contas, token de produção e deploy continuam Tier 4. A fatia LAN é uma extensão da feature 100 (`specs/100-rede-loopback`), com bind configurável e prova de tráfego pela interface não-loopback; duas máquinas reais seguem `[NV]`.
