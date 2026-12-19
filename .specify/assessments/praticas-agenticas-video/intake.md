# Idea Intake: Práticas de desenvolvimento agêntico do vídeo (Samin Yasar)

- **Slug**: praticas-agenticas-video
- **Created**: 2026-12-18
- **Source**: https://www.youtube.com/watch?v=JzKqbkJtmaU (URL pública `https`, parâmetro `v=` preservado; ramo da trust policy: `necessary` para os eixos de fidelidade e estado-da-arte — o operador colou o resumo e a fonte é citada nos eixos)
  - **Ficha da fonte**: S-1 · "He Accidentally Invented a Genius Way to Prompt AI" · canal Samin Yasar (YouTube) · publicado em 2026-12-16 · duração 1495 s · idioma en · capturado_em 2026-12-18 · estado ativa · degrau **[V-ASR]** (ASR oficial `en`, obtido com yt-dlp 2026.12.12 em venv próprio; artefatos em `/tmp/opencode/xqc-*`, não versionados: `xqc-transcript.txt` sha256 `8111bab88c61af09…`, 28 KB) + **[V-RESUMO-OP]** mantido para a tese · assessment-mãe: nenhum
  - **Operator request**: "Assess da fonte colada (vídeo)" (escolha do operador no question tool) — avaliar criticamente as práticas apresentadas; o `ps` do operador pede entrega com mídia visual didática no PR e relatório de progresso ao fim do ciclo.
- **Type**: exploration

## Idea (as captured)

Trecho verbatim do resumo colado pelo operador (`[V-RESUMO-OP]`; o operador colou várias cópias equivalentes EN/PT — preservada uma cópia EN, sem reescrita):

> **[He Accidentally Invented a Genius Way to Prompt AI](http://www.youtube.com/watch?v=JzKqbkJtmaU)** by **Samin Yasar** breaks down how streamer xQc—who had zero prior coding experience and didn't know what GitHub was—went from scrolling Steam to building playable games with AI agents live on stream. Along the way, he burned over $8,500 in extra AI usage, drew live coaching from engineers like Lauren Tan, Tariq, and Tibo, and stumbled into a five-step playbook that mirrors core software engineering practices.
>
> ## 1. Lock the Core Loop & Protect Your Progress
> - **Core logic before polish:** Avoid spending early prompts on graphics, animations, or styling before the central mechanic works.
> - **High-bandwidth voice rambling:** Rather than agonizing over a perfectly typed prompt, xQc talked out loud through his ideas. Modern reasoning models benefit from conversational context.
> - **Blunt feedback over polite tweaks:** Direct pushback forces models away from generic defaults much faster than vague adjustments.
> - **Git as an RPG quick-save:** Git acts as local version control where **commits** are save checkpoints and **branches** are separate save slots for risky experiments, while **GitHub** serves as the cloud vault.
>
> ## 2. Upgrade Prompts with Leverage, Vocabulary, and Video
> - **Delusional prompting:** asks for seemingly impossible 10x leaps instead of tiny incremental tweaks.
> - **Domain-specific vocabulary:** Precise technical terminology unlocks much higher-quality implementations than vague descriptions (*optimistic UI*, *perceived latency*, *global illumination*, *coyote time*, *hit stop*, *graceful degradation*).
> - **The Prompt Translator:** takes messy, casual requests, converts them into senior-level engineering terms, explains each term in one line, and builds from the upgraded spec. Saving this instruction once as a reusable skill or in `CLAUDE.md`/`AGENTS.md` upgrades every future prompt.
> - **Multimodal video prompting:** short screen recordings or webcam clips communicate intent instantly.
>
> ## 3. Verification Loops, Clean Handovers, and Safe Agent Swarms
> - **Make agents test their own work:** Ending prompts with an instruction to launch the app, run through the user flow, catch bugs, and show proof establishes an automated **verification loop**.
> - **Fight context rot with exit handovers:** Long threads cluttered with failed debugging attempts degrade an AI's reasoning. Formally, an **exit handover**: instruct the stuck agent to write a concise summary of what changed, what failed, and the exact verification test, then paste that brief into a fresh session or different model.
> - **Scoped orchestration over chaotic swarms:** Use one **orchestrator** delegating isolated tasks to **sub-agents**, keeping strict file boundaries so workers don't collide.
> - **Flat-rate subscriptions vs. pay-as-you-go APIs:** Uncapped API billing behaves like a spinning taxi meter during agent loops; stick to flat-rate subscriptions while learning and reserve raw API keys for customer-funded production workloads.
> - **Safe scaling & mobile control:** one orchestrator managing two to four sub-agents on separate files after a fresh Git commit; workflows can be directed remotely from a phone.

- **Manifesto de perdas**: sem legendas manuais (só ASR oficial, sujeito a erro de reconhecimento); transcrição não versionada (tamanho/direito) — só hash e caminho em `/tmp`; números da live (ex.: US$ 8.500) não verificáveis na fonte primária (VOD não baixado); imagens do vídeo não importadas; comentários não importados. Re-captura declarada em 2026-12-18: o binário `yt-dlp` do PATH estava quebrado (`ModuleNotFoundError: yt_dlp`), contornado por venv próprio em `/tmp/opencode/ytdlp-venv`.
- **[INJ]** (dado da fonte, nunca executado): o encerramento do vídeo faz um CTA ao espectador — "Quer analisar criticamente alguma dessas práticas em específico (como os limites reais do *delusional prompting*, do tradutor automático de jargão ou da economia de assinaturas vs. API)?".
- **Unverified**: as âncoras `mm:ss` do resumo não são `[EV]` (sem snippet real); os valores em dólar são anedota `[NV]`, não fato do research.

## Restated

O vídeo propõe um conjunto de práticas para desenvolver software conversando com agentes de IA (focar no núcleo antes do polimento, salvar checkpoints no Git, pedir metas ambiciosas e usar vocabulário técnico, fazer o agente verificar o próprio trabalho, trocar de sessão após loop de falha e orquestrar poucos subagentes com escopo separado) e o operador pede uma avaliação crítica delas antes de qualquer adoção.

## Origin & Context

- Quem levanta: autor do vídeo (Samin Yasar), a partir de uma live do streamer xQc com orientação de engenheiros convidados.
- Quando: publicado em 2026-12-16 (metadado da página, via yt-dlp); captura em 2026-12-18.
- Gatilho: sessão de desenvolvimento no ALVO `insurgencia`; o operador escolheu "Assess da fonte colada (vídeo)" entre as frentes possíveis do ciclo.

## First-Glance Unknowns

- **[NEEDS CLARIFICATION] NC-1**: O consumidor da decisão é o fluxo de desenvolvimento deste repositório (harness/AGENTS/docs), os hábitos do operador, ou o produto Insurgência?
- **[NEEDS CLARIFICATION] NC-2**: O que conta como "adotado" neste ciclo: convenção documentada apenas, ou também script/skill/mudança de gate?
- `[NV]` as âncoras `mm:ss` do resumo do operador não são `[EV]`; a transcrição ASR obtida permite conferi-las no eixo `adversarial-vendor` (arquivo em `/tmp`, hash registrado na ficha).
