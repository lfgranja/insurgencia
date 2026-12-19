# Research: práticas de desenvolvimento agêntico do vídeo

- **Slug**: `praticas-agenticas-video` · **Created**: 2026-12-18 · camada ASSESS sobre as 5 lentes mínimas
- **Selos**: `[EV]` verificado na fonte acessada · `[EV-mirror]` republicação da mesma origem · `[MT]` resumo/tradução automática ou número de fornecedor sem medição independente · `[NV]` não verificado/inacessível · `[INF]` inferência-síntese. Mirror e `[MT]` nunca contam como 2ª fonte.
- **Fonte**: S-1 YouTube `JzKqbkJtmaU` (Samin Yasar, 2026-12-16, 24:55) · `[V-ASR]` + `[V-RESUMO-OP]`
- **Pergunta decisória**: que evidência separa `go` de `kill`/`defer`? → uma prática só entra se (a) houver ≥2 fontes primárias independentes mostrando benefício para desenvolvimento agêntico, (b) for adotável sem mudança Tier 4 (gate, proteção, stack), e (c) tiver consumidor nomeado fora dos artefatos do ciclo.
- **Evidence confidence (overall)**: **medium** (há claims `[EV]` fortes e claims `[NV]` carregadas; ver registro)
- **Critério de parada**: saturação decisória; eixos limitados a 4 (teto 6).

## Camada por eixo

| Eixo | Pergunta decisória | Responsável | Saída | NCs/destino |
|---|---|---|---|---|
| `prompting-tecnicas` | técnicas de prompt do vídeo têm evidência primária independente? | subagente | `sources/prompting-tecnicas.md` | PT-1..PT-5 → shape |
| `loop-verificacao-contexto` | verificação, context rot e handover são medidos? | subagente | `sources/loop-verificacao-contexto.md` | CL-01..CL-11 → shape |
| `orquestracao-e-custos` | fan-out curto e assinatura vs API: o que há de evidência? | subagente | `sources/orquestracao-e-custos.md` | OC-01..OC-11 → shape |
| `adversarial-vendor` | interesse do autor e resistência do título ao conteúdo | subagente | `sources/adversarial-vendor.md` | AV-01..AV-14 → decide |

NCs do intake: **NC-1** (consumidor da decisão) → evidência: as práticas são de processo de desenvolvimento, não de regra do jogo `[INF high]`; destino shape (classe C2, ver decide). **NC-2** ("adotado" = o quê) → evidência: mecanismos documentados de `CLAUDE.md`/skills/hooks `[EV]`; destino shape (C2: convenção documentada, sem gate).

## Users & Demand

- O consumidor é o fluxo de desenvolvimento agêntico do ALVO (operador + agentes), não o produto Insurgência: o vídeo trata de como construir software com agentes `[INF, high]`.
- O ALVO já institucionaliza quase tudo o que o vídeo apresenta como descoberta: worktree por unidade e path ownership (`.specify/queue/concurrency.jsonl`), verificação por gate antes de declarar pronto (`./verify.sh`, `AGENTS.md`), subagente com paths permitidos/proibidos, commits pequenos e DCO `[EV: AGENTS.md do ALVO]`.
- Demanda observada: o operador pediu o assess (demanda declarada); não há fila de usuários pedindo as técnicas restantes `[INF]`.

## Prior Art

- Reescrever o pedido antes de executar é gênero consolidado: APE, DSPy, meta-prompting, GEPA sempre otimizam contra uma métrica/feedback `[EV: F-8..F-11 em sources/prompting-tecnicas.md]`.
- Verificação por sinal executável é essencialmente TDD/self-debugging/Reflexion/CRITIC `[EV: S6–S9, S16]`.
- Context rot/reset de contexto é literatura: Lost in the Middle, RULER, NoLiMa, Chroma `[EV: S1–S3, S10]`.
- Orquestrador-trabalhador com subagentes é padrão documentado `[EV: Anthropic multi-agent 2025-06-13]`.
- Git como checkpoint e branch como experimento é prática clássica de VCS `[EV: Pro Git]`.
- Persona de especialista ("fale como sênior") tem evidência nula ou negativa para acurácia `[EV: F-6, F-7, F-13]`.

## Market & Context

- A fonte é uma peça de funil comercial: vídeo → pacote grátis no Gumroad → comunidade "Claude Club" na Skool a US$ 97/mês (578 membros no snapshot), com CTA na descrição `[EV: AV-07; MT: AV-08 em sources/adversarial-vendor.md]`.
- O título ("inventou um jeito genial") é contrariado pelo próprio vídeo, que diz "accidentally rediscovered core software engineering concepts" e chama o handover de "pro engineering habit" `[EV: AV-02]`.
- Economia real: multi-agente usa ~15× tokens de chat `[MT: S1]`; assinaturas têm limites de 5 h e semanais compartilhados por subagentes `[EV: S5, S9, S10]`; API é metered por token `[EV: S7, S8]`; breakeven assinatura×API não é publicado `[NV: G3]`.

## Data & Constraints

| Claim | Estado | Consequência |
|---|---|---|
| Context rot degrada desempenho dentro da janela | `[EV]` forte (S1–S3; 39% multi-turno é fonte única S5) | orçamento de contexto importa |
| Verificação com testes/compilador melhora código | `[EV]` forte (S6–S9, S16); sem sinal externo, autocorreção não ajuda (S11, S12) | adotar só com sinal executável |
| 2–4 subagentes é ótimo | `[NV]`; heurística publicada para pesquisa, não código (S1) | não tratar como número ótimo |
| "10x" rende mais que incremental | `[NV]`; metas impossíveis aumentam trapaça (F-5) | não elevar a regra |
| Tradutor de jargão como receita | `[NV]`; o gênero com métrica é `[EV]` (F-8..F-11) | defer até avaliação held-out |
| Exit handover | `[NV]` direto; adjacente `[EV]` (S5, S13–S15) | heurística experimental com métrica |
| US$ 8.500 de excedente | `[NV]` (resumo do operador; sem VOD/recibo/config) | banido da síntese como fato |

- Restrição local: sem espaço de janela no display do operador para capturas; venue headless.
- Restrição de escopo: adotar convenção é documentável; mudança de gate/CI/harness exige SWE (Tier 4).

## Evidence Against the Idea

- **"O vídeo inventa algo"**: refutado pelo próprio conteúdo (`rediscovered`, `pro engineering habit`) e pela literatura anterior `[EV: AV-02, AV-09..AV-12]`.
- **"Poucos é sempre melhor"**: a própria Anthropic usa >10 subagentes em pesquisa complexa e condiciona ao valor da tarefa `[EV: S1]`; Cognition argumenta por agente linear `[EV: S2]`.
- **"Assinatura é ilimitada"**: limites de 5 h/semanais documentados `[EV: S9, S10]`.
- **"Vocabulário técnico sempre melhora"**: efeito não monotônico; especificação excessiva pode piorar `[EV: F-3, F-4]`.
- **"Handover resolve loop"**: nenhuma medição direta; só evidência adjacente `[NV: CL-09]`.

## Gaps & Open Questions

- **G1**: sem estudo controlado do exit handover (magnitude desconhecida).
- **G2**: verificação de fluxo de UI ponta a ponta não medida; evidência é de testes/compilador em código.
- **G3**: breakeven assinatura×API não publicado.
- **G4**: não localizei estudo primário comparando "orquestrador + 2–4" vs enxame amplo em custo/qualidade para código.
- **G5**: transcription ASR sujeita a erro; números do vídeo sem proveniência.
- **G6**: benchmarks encontrados são de código single-turn; agentes multi-turno com ferramentas têm cobertura parcial.

## Sources

Registro completo por eixo em `sources/*.md` (selos, confiança e URL de cada fonte). Carregantes principais:

- Anthropic, multi-agent research system — https://www.anthropic.com/engineering/multi-agent-research-system
- Cognition, Don't Build Multi-Agents (2025-06-12) — https://cognition.ai/blog/dont-build-multi-agents
- MAST, Why Do Multi-Agent LLM Systems Fail? — https://arxiv.org/abs/2503.13657
- Chroma, Context Rot (2025-07-14) — https://trychroma.com/research/context-rot
- Lost in the Middle (2023) — https://arxiv.org/abs/2307.03172 · RULER (2024) — https://arxiv.org/abs/2404.06654
- Self-Debug (2023) — https://arxiv.org/abs/2304.05128 · Reflexion (2023) — https://arxiv.org/abs/2303.11366
- ImpossibleBench — https://arxiv.org/html/2510.20270v1 · Persona não ajuda (2023) — https://arxiv.org/html/2311.10054v3
- Claude Code subagents — https://code.claude.com/docs/en/sub-agents · worktrees — https://code.claude.com/docs/en/worktrees
- Claude pricing — https://claude.com/pricing · API pricing — https://platform.claude.com/docs/en/about-claude/pricing
- Claude Club (vendor) — https://www.skool.com/claude/about · Gumroad — https://saminator1.gumroad.com/l/ai-builder-starter-pack
- Vídeo — https://www.youtube.com/watch?v=JzKqbkJtmaU
