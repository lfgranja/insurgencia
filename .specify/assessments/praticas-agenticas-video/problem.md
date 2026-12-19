# Problem: adotar práticas de desenvolvimento agêntico sem evidência uniforme

- **Slug**: `praticas-agenticas-video`
- **Created**: 2026-12-18
- **Inputs**: `.specify/assessments/praticas-agenticas-video/{intake.md,research.md}` · fonte S-1 YouTube `JzKqbkJtmaU`

## Problem Statement

O operador e os agentes deste repositório recebem de uma fonte comercial um catálogo de práticas para desenvolver software com agentes de IA, enquanto o efeito real de cada prática varia de medido (context rot, verificação por sinal executável) a desconhecido ou contraditório ("10x", tradutor de jargão como receita, exit handover). O ALVO já pratica boa parte delas por convenção própria; não existe hoje um critério explícito e auditável que separe prática medida de folclore antes de mexer em convenções de trabalho.

## Users & Stakeholders

- O operador que escolhe como alocar ciclos, contexto e orçamento de tokens.
- Os agentes que trabalham no repositório: convenções mudam o que eles leem, quando param e como provam que terminaram.
- Indiretamente, a qualidade das entregas em `dev`: convenções erradas degradam decisões (contexto inflado, handover sem teste, fan-out sem fronteira).

## Goals

- Registrar uma disposição por prática relevante do catálogo, com evidência e selo.
- Nomear o subconjunto adotável sem mudança Tier 4 e o que depende de gate/harness.
- Manter a análise independente de números não rastreáveis do vídeo.

## Non-Goals

- Regras canônicas do GDD, código de `sim`/`cliente`/`servidor`, gates e proteções de CI, preços de ferramentas, compra de assinaturas.
- Auditar a qualidade do curso/comunidade do vendor: o interesse material foi registrado no research e não é o problema.

## Success Metrics + baseline

- **Métrica**: número de práticas com disposição registrada e justificada / total de práticas relevantes do catálogo (12 na matriz do decide).
- **Baseline**: 0 registradas antes deste assess; nenhum critério explícito de adoção documentado no ALVO.
- **Métrica secundária**: 0 números `[NV]` do vídeo citados como fato nos artefatos adotados.

## Cost of Inaction

- Re-decidir o mesmo catálogo a cada ciclo, ou adotar por entusiasmo itens sem medida (metas impossíveis aumentam trapaça; especificação excessiva pode piorar código; fan-out amplo custa ~15× tokens).
- Perder as práticas que já têm evidência forte (contexto, verificação executável) por falta de registro.

## Open Questions

- Handover tem efeito medível? (research G1)
- Breakeven assinatura×API e o número real de subagentes para código. (G3, G4)
- Cobertura multi-turno dos benchmarks encontrados. (G6)
