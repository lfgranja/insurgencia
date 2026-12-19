# Loop de verificação, contexto longo e exit handover: medido ou heurística?

- **Eixo:** `loop-verificacao-contexto` (funil assess)
- **Alvo:** `/home/luis/development/MDMV/projetos/insurgencia/.specify/queue/worktrees/assess-video`
- **Fonte avaliada:** [V-RESUMO-OP] resumo colado do vídeo "He Accidentally Invented a Genius Way to Prompt AI" (canal Samin Yasar, YouTube); a ASR oficial existe fora do repo (hash no intake) e o resumo é mantido para a tese; capturado em 2026-12-18.
- **Método:** fetch HTTP direto de fontes primárias externas em 2026-12-18; cada URL citada foi aberta e o título conferido. O resumo do vídeo não é usado como fonte de nenhum achado.
- **Selos:** `[EV]` verificado em fonte primária externa; `[EV-mirror]` cópia/espelho; `[MT]` resumo/tradução automática ou número de fornecedor sem medição independente (glossário único: `research.md`); `[NV]` não verificado (razão tipada); `[INF]` inferência minha a partir de evidência adjacente.
- **Nota de contagem:** `[EV]` sustentado por uma única fonte não é consenso; a coluna Confiança explicita isso.

## Registro de claims

| ID | Claim atribuído ao resumo | Selo | Fontes | Confiança | Destino |
|---|---|---|---|---|---|
| CL-01 | Contexto de entrada maior degrada o desempenho de LLMs, mesmo quando não se excede o teto. | [EV] | S1, S2, S3 (S10 é vendor) | alta, citada | achado (b) |
| CL-02 | A degradação é grande: 11 de 13 LLMs que alegam ≥128K caem abaixo de 50% da linha de base de 1K aos 32K (NoLiMa); só metade de 17 modelos long-context mantém desempenho satisfatório aos 32K (RULER). | [EV] | S3, S2 | alta, citada | achado (b) |
| CL-03 | O dano depende da posição da informação e de distratores: meio do contexto pior que início/fim; contexto irrelevante pode reduzir acurácia em RAG. | [EV] | S1, S4, S2 | alta, citada | achado (b) |
| CL-04 | Em multi-turno, modelos top caem em média 39% em seis tarefas; a maior parte é instabilidade, e quem erra cedo tende a não se recuperar. | [EV] | S5 (fonte única) | média, citada | achado (b)/(c) |
| CL-05 | Agentes que executam o código e usam o resultado (testes, compilador, erros) para corrigir antes de concluir melhoram em benchmarks de programação. | [EV] | S6, S7, S8, S9, S16 | alta, citada | achado (a) |
| CL-06 | Autocorreção sem feedback externo não melhora raciocínio e às vezes piora. | [EV] | S11, S12, S8 | alta, citada | achado (a) |
| CL-07 | Com o custo do reparo contabilizado, ganhos de self-repair são modestos e irregulares; feedback mais forte aumenta o ganho. | [EV] | S12 | média, citada | achado (a) |
| CL-08 | A variante "abrir o app, percorrer o fluxo do usuário e mostrar prova" não tem medição direta localizada; a evidência cobre testes/compilador em código, não fluxo de UI ponta a ponta. | [NV] (sem estudo primário com esse desenho) + [INF] | S6, S9, S16 | baixa, assumption | gap G2 |
| CL-09 | O "exit handover" (resumo do que mudou, do que falhou e do teste que valida, colado em sessão nova) não é medido como intervenção por nenhuma fonte localizada. | [NV] (sem estudo primário) + [INF] | S5, S13, S15 | baixa, assumption | gap G1 |
| CL-10 | Sumarizar histórico e manter notas estruturadas são práticas de fato recomendadas por laboratório e técnicas estudadas (memória virtual, compressão de prompt), mas o efeito isolado do handover não foi medido. | [EV] (prática e técnicas) + [INF] (handover) | S15, S13, S14 | média, citada | achado (c) |
| CL-11 | "Context rot" como rótulo vem de relatório técnico da Chroma (jul/2025), fornecedora de banco vetorial/memória para agentes; o fenômeno tem medições independentes sob outros nomes. | [EV] | S10, S1, S2, S3 | alta, citada | achado (b) |

## Achados

### (a) Loop de verificação

**Medido, mas condicional.** O ganho documentado vem do sinal externo executável, não de autoexame puro: Self-Debugging usa resultados de execução e explicação do código (S6); Reflexion usa feedback de testes/compilador entre tentativas (S7); CRITIC mostra que a autocrítica precisa de ferramenta externa para validar (S8). Magnitude varia com benchmark e com existência de testes: no Spider, sem testes unitários, +2–3% sobre a linha de base (e +9% nos problemas mais difíceis); no TransCoder/MBPP, com testes, até +12% (S6); Reflexion alcança 91% pass@1 em HumanEval contra 80% do GPT-4 da época (S7, 2023). Interfaces que expõem execução e feedback ao agente afetam o desempenho medido (S16); pipelines simples com etapas de verificação competem com agentes complexos (S9). Condições: tarefas de código com verificação barata e determinística.

### (b) Context rot

**Medido, com magnitude dependente de tarefa, posição e distratores.** Não é apenas "estourar a janela": em contextos dentro do limite, a acurácia já cai (S1). Aos 32K tokens, só metade de 17 modelos que alegam ≥32K mantinha desempenho satisfatório no RULER (S2), e 11 de 13 modelos que alegam ≥128K ficaram abaixo de 50% da linha de base de 1K no NoLiMa; GPT-4o caiu de 99,3% para 69,7% (S3). Em multi-turno, a queda média foi de 39% em seis tarefas, majoritariamente por inconsistência e não por perda de aptidão (S5). O relatório da Chroma mede 18 modelos em tarefas tipo NIAH, distratores, LongMemEval e repetição de palavras (S10); é medição de fornecedor, não independente (CL-11). Benchmarks de recuperação sintética (NIAH) sozinhos são sinal superficial (S2, S17).

### (c) Exit handover

**Heurística, não fenômeno medido.** Nenhuma fonte localizada testa o ritual específico (nota com "o que mudou / o que falhou / teste que valida" reaproveitada em sessão nova). Há evidência adjacente para a premissa: modelos que erram cedo em conversa tendem a não se recuperar (S5), o que favorece reiniciar; gerenciamento de memória por camadas e sumarização é estudado (S13), assim como compressão de prompt (S14); um laboratório recomenda compactação, notas estruturadas e subagentes como prática de engenharia (S15), sem oferecer medição controlada do handover. A magnitude do efeito do handover é desconhecida: [NV].

## Evidência contra

- A degradação não é uniforme: NIAH quase perfeito coexiste com quedas grandes em multi-hop e agregação (S2); alguns modelos e tarefas permanecem estáveis.
- Ganhos de verificação podem encolher ou desaparecer quando o custo do reparo entra na conta (S12), e autocorreção intrínseca pode piorar o resultado (S11).
- O estudo multi-turno é simulação (200 mil conversas simuladas), não traço real de agente (S5); a magnitude de 39% é regime-específica.
- O relatório da Chroma é de fornecedora do espaço de memória para agentes (S10): não conta como segunda fonte independente.

## Gaps & Open Questions

- **G1:** Não há estudo controlado do exit handover; não se sabe a magnitude, nem se os três campos da nota são necessários ou suficientes.
- **G2:** Verificação de fluxo de usuário/UI ("abrir o app e percorrer") não foi medida; a evidência é de testes unitários, compilador e benchmarks de código.
- **G3:** Context rot em sessões reais de agente (logs de ferramentas, tentativas falhas acumuladas) versus haystacks sintéticos: cobertura ainda parcial.
- **G4:** Interação entre momento do handover, modelo e tamanho da janela: sem dados.
- **G5:** Números e âncoras do vídeo são [MT]/[NV]; este eixo não depende deles.

## Sources

Todas acessadas em 2026-12-18. Anos entre parênteses vêm do prefixo do ID arXiv; datas exatas de submissão não foram coletadas.

- S1. Lost in the Middle: How Language Models Use Long Contexts (2023) — https://arxiv.org/abs/2307.03172
- S2. RULER: What's the Real Context Size of Your Long-Context Language Models? (2024) — https://arxiv.org/abs/2404.06654
- S3. NoLiMa: Long-Context Evaluation Beyond Literal Matching (2025) — https://arxiv.org/abs/2502.05167
- S4. Making Retrieval-Augmented Language Models Robust to Irrelevant Context (2023) — https://arxiv.org/abs/2310.01558
- S5. LLMs Get Lost In Multi-Turn Conversation (2025) — https://arxiv.org/abs/2505.06120
- S6. Teaching Large Language Models to Self-Debug (2023) — https://arxiv.org/abs/2304.05128
- S7. Reflexion: Language Agents with Verbal Reinforcement Learning (2023) — https://arxiv.org/abs/2303.11366
- S8. CRITIC: Large Language Models Can Self-Correct with Tool-Interactive Critiquing (2023) — https://arxiv.org/abs/2305.11738
- S9. Agentless: Demystifying LLM-based Software Engineering Agents (2024) — https://arxiv.org/abs/2407.01489
- S10. Context Rot: How Increasing Input Tokens Impacts LLM Performance, Chroma Technical Report (jul/2025) — https://research.trychroma.com/context-rot
- S11. Large Language Models Cannot Self-Correct Reasoning Yet (2023) — https://arxiv.org/abs/2310.01798
- S12. Is Self-Repair a Silver Bullet for Code Generation? (2023) — https://arxiv.org/abs/2306.09896
- S13. MemGPT: Towards LLMs as Operating Systems (2023) — https://arxiv.org/abs/2310.08560
- S14. LLMLingua: Compressing Prompts for Accelerated Inference of Large Language Models (2023) — https://arxiv.org/abs/2310.05736
- S15. Effective context engineering for AI agents, Anthropic (2025) — https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents
- S16. SWE-agent: Agent-Computer Interfaces Enable Automated Software Engineering (2024) — https://arxiv.org/abs/2405.15793
- S17. HELMET: How to Evaluate Long-Context Language Models Effectively and Thoroughly (2024) — https://arxiv.org/abs/2410.02694
