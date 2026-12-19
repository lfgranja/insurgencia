# Concept: opções antes da solução

- **Assessment**: `praticas-agenticas-video` · estágio `shape`
- **Fonte**: S-1 YouTube `JzKqbkJtmaU` · insumos: `research.md`, `problem.md`

## Opção A (menor viável / do-nothing): só registrar a análise

Manter as convenções atuais do ALVO intactas e arquivar o research como referência; nenhuma prática nova vira regra.

- **Custo**: um PR de docs (este assess). **Risco**: quase nulo; a decisão volta no próximo ciclo.
- **Evidência**: o ALVO já cobre worktrees, verificação por gate, escopo de subagente e commits pequenos `[EV: AGENTS.md]`; nada no research mostra lacuna operacional urgente.
- **Limite**: não captura os itens com evidência (contexto, verificação) nem testa o handover.

## Opção B (recomendada): subconjunto com evidência + piloto medido do heurístico

Adotar como convenções aditivas apenas o que tem evidência primária independente ou já é prática do ALVO, e tratar o restante como piloto com métrica ou item postergado com gatilho:

1. **Contexto**: sessão curta e nota estruturada; orçamento de contexto explícito (context rot `[EV]` forte).
2. **Verificação**: concluir só com sinal executável (teste/compilador/captura); quando houver UI, abrir o fluxo e provar com captura headless (o fluxo de UI é `[NV]`; entra condicionado).
3. **Escopo**: subagente com paths permitidos/proibidos e fan-out curto; commit antes do fan-out (`[EV]` mecanismo; "2–4" é heurística `[NV]`).
4. **Prompt**: informação não inferível (I/O, bordas, domínio) em vez de jargão "sênior" ou "10x" (vocabulário `[EV]` direcional não monotônico; 10x `[NV]`).
5. **Handover**: checklist ao segundo loop, como piloto com métrica (retrabalho por sessão), nunca como fato (evidência direta `[NV]`).
6. **Instrução persistente**: manter `AGENTS.md` curto e aditivo; o que precisa ser determinístico vira hook/script, não prosa (mecanismo `[EV]`; ganho de qualidade `[NV]`).

- **Custo**: 1 PR de docs + revisão ACR; sem código. **Risco**: baixo e reversível; o piloto do handover precisa de métrica antes/depois.
- **Evidência**: itens 1–3 e 6 têm base primária ou já são ALVO; item 5 é explicitamente experimental.

## Opção C (ampla): pacote completo do vídeo

Adotar todas as práticas: tradutor de jargão como skill permanente, "delusional prompting" 10x, prompting por vídeo/voz, fan-out 2–4 fixo e assinatura fixa como regra.

- **Custo**: alto em contexto e manutenção de skill; muda hábitos de operação.
- **Risco**: alto para os itens sem medida: 10x pode aumentar trapaça `[EV: F-5]`; tradutor sem métrica é perturbação não validada `[EV: F-12]`; "2–4" não é ótimo medido `[NV]`; assinatura não é ilimitada `[EV]`.
- **Evidência**: só nos itens já cobertos por B; o restante é `[NV]` ou `[INF]`.

## Recomendação

**B** com `Go scope: conditional`: adota o subconjunto com evidência, e posterga C com gatilhos. A reduz o aprendizado a zero; C paga por claims não medidas.
