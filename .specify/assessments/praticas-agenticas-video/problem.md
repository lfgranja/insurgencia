# Problem: adotar práticas de desenvolvimento agêntico sem evidência uniforme

- **Assessment**: `praticas-agenticas-video` · estágio `define`
- **Fonte**: S-1 YouTube `JzKqbkJtmaU` · research: `research.md`

## O problema

O operador e os agentes deste repositório recebem de uma fonte comercial um catálogo de práticas para desenvolver software com agentes de IA, enquanto o efeito real de cada prática varia de medido (context rot, verificação por sinal executável) a desconhecido ou contraditório ("10x", tradutor de jargão como receita, exit handover). O ALVO já pratica boa parte delas por convenção própria; não existe hoje um critério explícito e auditável que separe prática medida de folclore antes de mexer em convenções de trabalho.

## Quem é afetado

- O operador que escolhe como alocar ciclos, contexto e orçamento de tokens.
- Os agentes que trabalham no repositório: convenções mudam o que eles leem, quando param e como provam que terminaram.
- Indiretamente, a qualidade das entregas em `dev`, já que convenções erradas degradam decisões (contexto inflado, handover sem teste, fan-out sem fronteira).

## O que está em jogo

- Custo de adotar por entusiasmo: mais contexto, mais subagentes e mais regras não medidas podem piorar resultados (metas impossíveis aumentam trapaça; especificação excessiva pode piorar código).
- Custo de não adotar nada: heurísticas potencialmente úteis ficam sem teste, e a decisão volta a cada ciclo.
- Custo de medir: cada eixo de pesquisa e cada piloto consome tempo do ciclo.

## Fora de escopo

- Regras canônicas do GDD, código de `sim`/`cliente`/`servidor`, gates e proteções de CI, preços de ferramentas e a compra de assinaturas.
- Auditar a qualidade do curso/comunidade do vendor (o interesse material foi registrado no research, não é o problema).

## Como saber que resolveu

- Cada prática relevante do catálogo tem uma disposição registrada (adotar/adaptar/postergar/evitar) com a evidência que a sustenta e, quando postergada, um gatilho mensurável.
- Existe um subconjunto adotável sem mudança Tier 4, e o que depende de gate/harness está nomeado como tal.
- A análise sobrevive sem depender de números não rastreáveis do vídeo.
