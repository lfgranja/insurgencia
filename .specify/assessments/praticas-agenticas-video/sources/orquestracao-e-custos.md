# Orquestração e custos: práticas agênticas do vídeo (Samin Yasar)

- **Eixo**: `orquestracao-e-custos`
- **ALVO**: worktree `assess-video` (insurgencia)
- **Fonte avaliada**: `[V-RESUMO-OP]` — resumo colado do vídeo "He Accidentally Invented a Genius Way to Prompt AI" (canal Samin Yasar). Sem transcrição verificável; o vídeo **não** é fonte primária neste eixo.
- **Pergunta decisória**: (a) orquestrador com poucos subagentes (2–4), arquivos separados e commit antes do fan-out controla melhor custo/qualidade que enxame amplo? (b) assinatura de preço fixo vs. API pay-as-you-go para desenvolvimento pessoal/aprendizado: o que a evidência primária mostra sobre loops agênticos?
- **Acesso às fontes**: 2026-12-18. **Independência**: S1, S3, S5, S6, S7, S9 e S10 vêm da Anthropic e contam como uma única origem organizacional; S2 (Cognition), S4 (acadêmica) e S8/S11 (OpenAI) são origens distintas.
- **Selos**: `[EV]` fonte primária acessada ao vivo · `[EV-mirror]` mesmo conteúdo por espelho · `[MT]` resumo/tradução automática ou número de fornecedor sem medição independente (glossário único: `research.md`) · `[NV]` não verificado · `[INF]` inferência a partir das premissas citadas.

## Registro de claims

| id | claim | selo | fontes | confiança | destino |
|---|---|---|---|---|---|
| OC-01 | Orquestrador único delegando a subagentes em paralelo é padrão documentado e usado em produção para tarefas paralelizáveis | `[EV]` | S1, S5, S6 | alta p/ pesquisa; média p/ código | shape |
| OC-02 | "2–4 subagentes" é o número ótimo | `[NV]` — nenhuma medição; coincide com heurística publicada | S1 (2–4 p/ comparações diretas; 3–5 em paralelo na produção; >10 p/ pesquisa complexa) | baixa | research |
| OC-03 | Enxame amplo é pior que poucos subagentes | `[INF]` parcialmente sustentado | S1, S2, S4 | média | define |
| OC-04 | Arquivos separados (ou worktrees) evitam colisão entre workers | `[EV]` | S5, S6 | alta | define |
| OC-05 | Fazer commit antes do fan-out | `[INF]` — nenhuma fonte enuncia a regra | S6 (baseRef `head` p/ trabalho em andamento; limpeza só sem mudanças não commitadas) | média como mecanismo; baixa como regra | define |
| OC-06 | API pay-as-you-go é metered por token | `[EV]` | S7, S8 | alta | define |
| OC-07 | Sistemas multi-agente usam ~15× mais tokens que chat | `[MT]` | S1 (dados internos da Anthropic) | média | research |
| OC-08 | Assinatura de preço fixo é "sem teto" (*uncapped*) | `[EV]` **contrário**: limites de 5 horas e semanais se aplicam | S9, S10, S5 | alta | define |
| OC-09 | Assinatura sai mais barata que API "enquanto aprende" | `[NV]` como universal; `[INF]` depende do volume vs. cap | S9, S10 | baixa | research |
| OC-10 | Reservar API para produção paga pelo cliente | `[INF]` normativo, não testável | S7, S8 | baixa | shape |
| OC-11 | US$ 8.500 de excedente na live | `[NV]` — motivo: fonte é resumo do operador, sem VOD/transcrição e sem config de preço | — | baixa | adversarial-vendor |

## Achados

- **Orquestração com fan-out curto existe em produção.** O sistema de pesquisa da Anthropic usa orquestrador-trabalhador: o agente líder dispara **3–5 subagentes em paralelo** e os subagentes chamam 3+ ferramentas em paralelo; isso cortou até 90% do tempo de pesquisa em consultas complexas (S1). As regras de esforço embutidas no prompt: 1 agente para fato simples, **2–4 subagentes** para comparações diretas, >10 para pesquisa complexa com responsabilidades divididas (S1). O "2–4" do vídeo coincide com essa heurística, mas ela é para pesquisa, não para código (S1).
- **O custo do fan-out é token, não mágica.** Na análise da Anthropic, agentes usam ~4× mais tokens que chat e multi-agente ~15×; o uso de tokens explicou 80% da variância no BrowseComp, e a própria empresa condiciona a viabilidade econômica ao valor da tarefa (S1).
- **A Anthropic desaconselha multi-agente para código acoplado.** "A maioria das tarefas de código tem menos tarefas paralelizáveis que pesquisa, e agentes LLM ainda não são ótimos em coordenar e delegar em tempo real" (S1). Erros iniciais incluíam disparar 50 subagentes para consultas simples; cada subagente precisa de objetivo, formato de saída, ferramentas e **fronteiras de tarefa claras**, senão duplica trabalho (S1).
- **Cognition argumenta contra multi-agentes por padrão.** Princípios: compartilhar contexto e traces completos, não mensagens isoladas; ações carregam decisões implícitas e decisões conflitantes geram resultados ruins; o caminho mais simples é um agente linear single-threaded (S2, publicado 2025-06-12).
- **A taxonomia acadêmica de falhas reforça o escopo estrito.** MAST analisou 1600+ traces em 7 frameworks: 14 modos de falha em 3 categorias — desenho do sistema, desalinhamento entre agentes e verificação da tarefa (κ = 0,88 entre anotadores humanos) (S4).
- **Subagentes consomem a mesma cota.** Cada subagente roda em contexto próprio, com ferramentas e permissões próprias, mas "suas requisições contam para os mesmos limites de uso da conversa principal"; muitos subagentes retornando resultados detalhados consomem contexto significativo, e cada um gasta tokens próprios (S5).
- **Isolamento de arquivos é mecanismo documentado, não folclore.** Worktrees isolam edições de arquivo; subagentes podem rodar em worktrees próprias para edições paralelas não conflitarem; o baseRef `head` serve para isolar subagentes que precisam operar sobre trabalho em andamento (S6).
- **Preços de assinatura (listados, 2026-12-18).** Claude Pro US$ 20/mês (US$ 17/mês no anual, US$ 200 à vista), Max US$ 100/mês, Ultra US$ 200/mês; limites por 5 horas e por semana, com Pro 1×, Max 5×, Ultra sem limite de 5 h e 10× semanal; Max/Ultra incluem créditos de API (S9). ChatGPT: Plus R$ 99,90/mês; Pro "a partir de" R$ 525/mês, com 3 tiers de uso e até R$ 2.600 em créditos mensais de API — captura localizada em BRL, sem equivalente USD verificado (S11).
- **Preços de API (listados, 2026-12-18).** Claude: Opus 5.5 US$ 4/US$ 20 por MTok (entrada/saída), Sonnet 5.5 US$ 2/US$ 10, Haiku 5.5 US$ 0,10/US$ 0,50 até 100k tokens; busca web US$ 10/1.000 buscas; Managed Agents US$ 0,08 por hora-sessão (S7). OpenAI: gpt-6.3-astra US$ 8/US$ 40, gpt-6.2-sol US$ 2/US$ 10, gpt-6.1-terra US$ 1/US$ 5, gpt-6-luna US$ 0,10/US$ 0,50 por MTok (S8).
- **Custo real de codificação agêntica via API (número de fornecedor).** A doc da Claude Code declara: média de ~US$ 13 por desenvolvedor por dia ativo e US$ 150–250 por mês em implantações enterprise, com 90% dos usuários abaixo de US$ 30 por dia ativo (S10). É estimativa de fornecedor, sem metodologia publicada.

## Evidência contra

- **"Poucos é sempre melhor"**: a própria Anthropic usa >10 subagentes para pesquisa complexa e considera o fan-out viável quando o valor da tarefa paga os ~15× tokens (S1). O "2–4" é heurística por tipo de consulta, não ótimo medido.
- **"Assinatura é ilimitada"**: a página de preços e a doc de custos mostram limites de 5 h/semanais compartilhados por subagentes; esgotada a cota, resta esperar ou comprar créditos de uso (S9, S10, S5).
- **"API é sempre caro"**: cache de leitura a 0,05×, desconto de Batch (~metade: Opus 5.5 US$ 2/US$ 10) e modelos pequenos (Haiku 5.5 US$ 0,10/US$ 0,50) mudam a aritmética; preço de lista não é custo efetivo (S7).
- **"Enxame sempre falha"**: MAST documenta modos de falha, mas o sistema multi-agente de pesquisa operou em produção com ganhos de tempo (S1, S4) — a evidência é dependente da tarefa.

## Gaps & Open Questions

- **G1**: não localizei estudo primário comparando "orquestrador + 2–4" vs. enxame amplo em custo/qualidade para código → `[NV]`.
- **G2**: o caso US$ 8.500 não tem modelo, número de agentes, regime de preço nem data; permanece anedota `[NV]` até VOD/transcrição.
- **G3**: breakeven assinatura vs. API não é publicado; depende de tokens, mix de modelos, cache hit e batch.
- **G4**: preços do ChatGPT capturados em BRL; valores em USD não verificados.
- **G5**: datas de publicação não capturadas para a maioria das fontes (exceção: S2, 2025-06-12).
- **G6**: desconhecido se o "2–4" do vídeo deriva da heurística da Anthropic ou é observação própria.

## Sources

| id | título | URL | data |
|---|---|---|---|
| S1 | Multi-agent research system (blog de engenharia da Anthropic; título descritivo) | https://www.anthropic.com/engineering/multi-agent-research-system | acesso 2026-12-18 |
| S2 | Don't Build Multi-Agents (Cognition, Walden Yan) | https://cognition.ai/blog/dont-build-multi-agents | publicado 2025-06-12; acesso 2026-12-18 |
| S3 | Building effective agents (Anthropic) | https://www.anthropic.com/engineering/building-effective-agents | acesso 2026-12-18 |
| S4 | Why Do Multi-Agent LLM Systems Fail? (MAST) | https://arxiv.org/abs/2503.13657 | acesso 2026-12-18 |
| S5 | Claude Code: subagents (documentação) | https://code.claude.com/docs/en/sub-agents | acesso 2026-12-18 |
| S6 | Claude Code: worktrees (documentação) | https://code.claude.com/docs/en/worktrees | acesso 2026-12-18 |
| S7 | Claude API pricing (documentação) | https://platform.claude.com/docs/en/about-claude/pricing | acesso 2026-12-18 |
| S8 | OpenAI API pricing (documentação) | https://platform.openai.com/docs/pricing | acesso 2026-12-18 |
| S9 | Claude: planos e preços | https://claude.com/pricing | acesso 2026-12-18 |
| S10 | Claude Code: costs (documentação) | https://code.claude.com/docs/en/costs | acesso 2026-12-18 |
| S11 | ChatGPT: planos e preços | https://chatgpt.com/pricing | acesso 2026-12-18 |

Nota: algumas URLs redirecionaram para outra rota do mesmo domínio (ex.: S1 exibida em `/research/multi-agent-research-system`; S2 em `cognition.com`; S8 em `developers.openai.com/api/docs/pricing`); os títulos entre parênteses são descritivos, não copiados de `<title>`.
