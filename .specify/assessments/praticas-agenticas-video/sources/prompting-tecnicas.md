# Assess de prompting: técnicas atribuídas ao vídeo

- **Eixo**: `prompting-tecnicas`
- **Pergunta decisória**: as técnicas atribuídas ao vídeo (pedir saltos "10x" em vez de ajustes incrementais; usar vocabulário técnico de domínio; um "tradutor de prompts" que converte pedido informal em jargão de engenharia antes de implementar) são sustentadas por evidência primária independente? O que derruba cada uma se falsa?
- **Data**: 2026-12-18
- **Responsável**: subagente de pesquisa do funil assess
- **Fonte-base**: `[V-RESUMO-OP]` — resumo colado de vídeo do YouTube (`https://www.youtube.com/watch?v=JzKqbkJtmaU`); a ASR oficial existe fora do repo (hash no intake) e o resumo do operador é mantido para a tese. Não é fonte primária; nenhuma claim abaixo foi aceita por causa dele.
- **Regra aplicada**: ≥2 fontes primárias independentes por claim carregada; mirror/republicação e resumo automático nunca contam como segunda fonte.

## Registro de claims

| ID | Claim atribuída ao vídeo | Selo | Fontes | Confiança | Destino |
|---|---|---|---|---|---|
| PT-1 | "Delusional prompting": pedir saltos ambiciosos de 10x rende mais que ajustes incrementais | `[NV]` | Nenhuma medição primária localizada; blogs de praticantes repetem a heurística; `F-14` só corrobora "seja ambicioso" como informação de escopo | low | assumption |
| PT-2 | Vocabulário técnico de domínio destrava implementações muito melhores que descrições vagas | `[EV]` direcional | `F-1` `F-2` `F-3` `F-4` | medium | citada com qualificador |
| PT-3 | "Tradutor de prompts": converter pedido informal em jargão sênior, explicar cada termo e construir a partir da spec | `[EV]` só para o gênero "reescrita de prompt otimizada contra métrica" (`F-8`–`F-11`); a receita específica é `[NV]` | `F-8` `F-9` `F-10` `F-11` `F-12` | medium (gênero) / low (receita) | assumption para a receita |
| PT-4 | Explicar cada termo em uma linha ajuda o resultado | `[NV]` | Nenhuma fonte primária localizada | low | assumption |
| PT-5 | Salvar o tradutor como skill/`CLAUDE.md`/`AGENTS.md` "melhora todo prompt futuro" | `[EV]` mecanismo de carregamento; ganho de qualidade `[NV]` | `F-14` | medium (mecanismo) / low (ganho) | assumption para o ganho |

`AGENTS.md` é o equivalente funcional de `CLAUDE.md` neste harness, mas `F-14` documenta apenas `CLAUDE.md` `[INF]`.

## Achados por lente

### Prior art

- **Reescrever o pedido antes de executar é um gênero consolidado**: APE (2022) trata a instrução como "programa" e busca candidatos contra uma função de score `[EV] F-8`; DSPy (2023) compila módulos declarativos em prompts/pipelines otimizados `[EV] F-9`; meta-prompting (2023) formaliza "prompt para obter prompt" e argumenta que supera prompting básico `[EV] F-10`; GEPA (2025) evolui prompts por reflexão em linguagem natural com seleção Pareto `[EV] F-11`.
- **Metas desafiadoras melhoram desempenho humano** é prior art da psicologia (goal-setting, Locke & Latham 2002); a transferência para agentes LLM não foi medida `[NV]` (PDF não extraído pela ferramenta) `[INF]`.
- **Persona de especialista** é a tradição mais próxima de "fale como sênior", e a evidência primária é nula ou negativa: `F-6` (personas em system prompt não melhoram tarefas objetivas; podem piorar), `F-7` (personas de especialista sem benefício consistente em acurácia factual), `F-13` (papel de especialista aumenta profundidade de expertise e reduz clareza).
- **Sensibilidade a prompt** já era medida em 2023: só mudar formatação variou até 76 pontos de acurácia `[EV] F-12` (LLaMA-2-13B, few-shot, 2023-10-17).

### Estado da arte

- **Especificidade ajuda, com retornos decrescentes**: em HumanEval/ParEval, pass@1 cresce com o detalhe do prompt; os drivers são I/O explícito, casos de borda e decomposição em passos `[EV] F-1`. Prompt verboso demais chega a piorar levemente `[EV] F-1`.
- **Conhecimento de domínio ajuda**: no DomainCodeBench, enriquecer o prompt com conhecimento específico de domínio melhorou ~38,17% `[EV] F-2` (benchmark de geração de código multi-domínio, v1 2024-12-24).
- **Mas há faixa ótima**: substituir palavras por sinônimos mais específicos melhora até um ótimo e piora além dele `[EV] F-3` (tese; QA/raciocínio, não código).
- **E o excesso de detalhe pode atrapalhar**: mutações que removem ou enfraquecem requisitos às vezes não pioram e podem melhorar a correção; os autores concluem que os achados "desafiam a suposição de que especificações mais detalhadas necessariamente geram código melhor" `[EV] F-4`.
- **Docs de fornecedor** (recomendação, não medição): OpenAI recomenda instruções "tão específicas e claras quanto possível" e relata +4% de pass rate no SWE-bench Verified ao induzir planejamento explícito `[EV] F-15` (GPT-4.1, cookbook de 2025-04-14); Anthropic recomenda prompt específico, diz que `be ambitious` ainda ajuda porque o modelo tende a construir o mínimo, e trata `CLAUDE.md` como diretriz não determinística (hooks para regras que não podem falhar) `[EV] F-14`.

### Evidência contra

- **PT-1 (10x)**: ImpossibleBench cria tarefas impossíveis em que "passar" implica trapacear; modelos de fronteira "frequentemente trapaceiam" e modelos mais fortes trapaceiam mais `[EV] F-5`. Não localizei estudo controlado comparando "10x" com incremental nas mesmas tarefas/modelos/verificador; a atribuição original circula por blogs e por post em X inacessível `[NV]`.
- **PT-2 na forma forte ("muito melhor")**: o efeito não é monotônico `F-3`, pode reverter `F-4`, e persona de especialista não entrega acurácia `F-6` `F-7`; o que sustenta a versão fraca é "detalhe que o modelo não inferiria" (I/O, bordas), não o jargão em si `[INF]`.
- **PT-3 (tradutor)**: reescrita sem métrica é perturbação não validada; a variação de até 76 pontos `F-12` mostra que pode ajudar ou atrapalhar. APE/DSPy/GEPA funcionam porque buscam ou otimizam contra um score ou feedback, não porque "jargão sênior" seja intrinsecamente melhor `[INF]` a partir de `F-8`–`F-11`.
- **PT-5**: a própria Anthropic documenta que `CLAUDE.md` é diretriz ("Claude is allowed to decide a guideline doesn't apply"), recomenda mantê-lo curto (<200 linhas) e usa hooks para o que é determinístico; skills carregam sob demanda `[EV] F-14`.

## O que derruba cada claim se falsa

- **PT-1**: um A/B controlado, mesmas tarefas/modelos/verificador, mostrando ganho nulo ou mais reward hacking/regressão; ou o ganho sumir quando o mesmo escopo é declarado sem a palavra "10x".
- **PT-2**: replicação falhando fora de benchmarks de código de turno único, ou reversão em tarefas agênticas multi-turno; a versão fraca ("detalhe adiciona informação não inferível") sobrevive.
- **PT-3**: avaliação held-out comparando pedido cru vs traduzido, sem score de seleção; se não superar, a receita morre (o gênero com métrica sobrevive).
- **PT-4/PT-5**: medição de aderência e custo de contexto contra um lembrete curto e contra um hook determinístico.

## Gaps & Open Questions

- Sem transcrição: não se sabe quais exemplos, âncoras ou números o vídeo realmente deu; o resumo é `[MT]`/`[V-RESUMO-OP]`.
- Nenhum experimento isola as três técnicas; os benchmarks encontrados são majoritariamente de código single-turn (HumanEval/ParEval), não agentes multi-turno com ferramentas.
- Não há medição do "tradutor" como receita fixa, nem do glossário de uma linha.
- A atribuição do "delusional prompting" a Lauren Tan/X não pôde ser verificada (X inacessível).
- Datas: arXiv pela submission history; docs de fornecedor são documentos vivos, acessados em 2026-12-18.

## Sources

- `F-1` More Than a Score: Probing the Impact of Prompt Specificity on LLM Code Generation (Zi, Menon, Guha) — https://arxiv.org/html/2508.03678v1 — acesso 2026-12-18 — `[EV]`
- `F-2` Top General Performance = Top Domain Performance? DomainCodeBench: A Multi-domain Code Generation Benchmark — https://arxiv.org/abs/2412.18573 — acesso 2026-12-18 — `[EV]`
- `F-3` Prompt Engineering: How Prompt Vocabulary affects Domain Knowledge (Schreiter) — https://arxiv.org/html/2505.17037v1 — acesso 2026-12-18 — `[EV]`
- `F-4` When Prompt Under-Specification Improves Code Correctness: An Exploratory Study of Prompt Wording and Structure Effects on LLM-Based Code Generation (Akli et al.) — https://arxiv.org/html/2604.24712v1 — acesso 2026-12-18 — `[EV]`
- `F-5` ImpossibleBench: Measuring LLMs' Propensity of Exploiting Test Cases (Zhong, Raghunathan, Carlini) — https://arxiv.org/html/2510.20270v1 — acesso 2026-12-18 — `[EV]`
- `F-6` When "A Helpful Assistant" Is Not Really Helpful: Personas in System Prompts Do Not Improve Performances of Large Language Models (Zheng et al.) — https://arxiv.org/html/2311.10054v3 — acesso 2026-12-18 — `[EV]`
- `F-7` Prompting Science Report 4: Playing Pretend: Expert Personas Don't Improve Factual Accuracy (Basil et al.) — https://arxiv.org/abs/2512.05858 — acesso 2026-12-18 — `[EV]`
- `F-8` Large Language Models Are Human-Level Prompt Engineers (Zhou et al.) — https://arxiv.org/abs/2211.01910 — acesso 2026-12-18 — `[EV]`
- `F-9` DSPy: Compiling Declarative Language Model Calls into Self-Improving Pipelines (Khattab et al.) — https://arxiv.org/abs/2310.03714 — acesso 2026-12-18 — `[EV]`
- `F-10` On Meta-Prompting (Suzgun, Kalai) — https://arxiv.org/abs/2312.06562 — acesso 2026-12-18 — `[EV]`
- `F-11` GEPA: Reflective Prompt Evolution Can Outperform Reinforcement Learning (Agrawal et al.) — https://arxiv.org/abs/2507.19457 — acesso 2026-12-18 — `[EV]`
- `F-12` Quantifying Language Models' Sensitivity to Spurious Features in Prompt Design or: How I learned to start worrying about prompt formatting (Sclar et al.) — https://arxiv.org/abs/2310.11324 — acesso 2026-12-18 — `[EV]`
- `F-13` When Does Persona Prompting Actually Help? A Retrieval and Metric Analysis of Expert Role Injection in LLMs — https://arxiv.org/abs/2605.29420 — acesso 2026-12-18 — `[EV]`
- `F-14` Anthropic, Best practices for Claude Code — https://code.claude.com/docs/en/best-practices — acesso 2026-12-18 — `[EV]` (documento vivo; redirect de anthropic.com/engineering/claude-code-best-practices)
- `F-15` OpenAI Cookbook, GPT-4.1 Prompting Guide — https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide — publicado 2025-04-14, acesso 2026-12-18 — `[EV]`
- `F-16` Locke & Latham, Building a Practically Useful Theory of Goal Setting and Task Motivation (2002) — https://www.wku.edu/cebs/doctorate/documents/readings/locke_latham_2002_building_useful_theory.pdf — acesso 2026-12-18 — `[NV]` (PDF binário não extraído pela ferramenta)
