# Concept: opções antes da solução

- **Slug**: `praticas-agenticas-video`
- **Created**: 2026-12-18
- **Recommended option**: **B**
- **Inputs**: `problem.md` (define) · `research.md` (fontes por eixo)

## Opção A (menor viável / do-nothing): só registrar a análise

- **Sketch**: manter as convenções atuais intactas e arquivar o research como referência; nenhuma prática nova vira regra.
- **Appetite**: S (1 PR de docs, sem acompanhamento).
- **Trade-offs**: custo e risco quase nulos; a decisão volta no próximo ciclo e nada é aprendido sobre os itens heurísticos.
- **Rabbit holes**: nenhum por definição.
- **Evidência**: o ALVO já cobre worktrees, verificação por gate, escopo de subagente e commits pequenos `[EV: AGENTS.md do ALVO]`; nada no research mostra lacuna operacional urgente.

## Opção B (recomendada): subconjunto com evidência + piloto medido do heurístico

- **Sketch**: adotar como convenções aditivas apenas o que tem evidência primária independente ou já é prática do ALVO; o restante vira piloto com métrica ou item postergado com gatilho:
  1. **Contexto**: sessão curta e nota estruturada; orçamento de contexto explícito (context rot `[EV]` forte).
  2. **Verificação**: concluir só com sinal executável (teste/compilador/captura); quando houver UI, abrir o fluxo e provar com captura headless (fluxo de UI é `[NV]`; entra condicionado).
  3. **Escopo**: subagente com paths permitidos/proibidos e fan-out curto; commit antes do fan-out (`[EV]` mecanismo; "2–4" é heurística `[NV]`).
  4. **Prompt**: informação não inferível (I/O, bordas, domínio) em vez de jargão "sênior" ou "10x" (vocabulário `[EV]` direcional não monotônico; 10x `[NV]`).
  5. **Handover**: checklist ao segundo loop, como piloto com métrica (retrabalho por sessão), nunca como fato (evidência direta `[NV]`).
  6. **Instrução persistente**: `AGENTS.md` curto e aditivo; o que precisa ser determinístico vira hook/script, não prosa (mecanismo `[EV]`; ganho de qualidade `[NV]`).
- **Appetite**: S/M (1 PR de docs + revisão ACR; piloto do handover acompanhado).
- **Trade-offs**: paga só pelo que tem base; deixa os itens populares do vídeo fora até haver medida. O piloto do handover exige métrica antes/depois.
- **Rabbit holes**: transformar "adotar" em mudança de harness; medir handover sem baseline; inflar `AGENTS.md` com regras não medidas.

## Opção C (ampla): pacote completo do vídeo

- **Sketch**: adotar tudo: tradutor de jargão como skill permanente, "delusional prompting" 10x, prompting por vídeo/voz, fan-out 2–4 fixo e assinatura fixa como regra.
- **Appetite**: L (contexto e manutenção contínuos).
- **Trade-offs**: alto custo de contexto e hábito para itens sem medida; 10x pode aumentar trapaça `[EV: F-5]`; tradutor sem métrica é perturbação não validada `[EV: F-12]`; "2–4" não é ótimo medido `[NV]`; assinatura não é ilimitada `[EV]`.
- **Rabbit holes**: skill permanente que ninguém mede; fan-out fixo justificado por heurística; economia de assinatura tratada como regra universal.

## Recommendation

**B** com `Go scope: conditional`: adota o subconjunto com evidência e posterga C com gatilhos. A reduz o aprendizado a zero; C paga por claims não medidas.

## Out of Scope

- Regras canônicas do jogo, código do produto, gates/CI/harness, preços e compra de assinaturas.
- Qualquer mudança que exija SWE (Tier 4) neste ciclo.

## Assumptions

- O consumidor é o fluxo de desenvolvimento do ALVO, não o produto Insurgência (NC-1, classe C2).
- "Adotado" significa convenção documentada sem gate; mudança de gate reabriria C4 (NC-2).
- A fonte não é primária: nenhum número do vídeo entra como fato.
