# Decisão enxuta — medidor-estreito (fluxo de correção)

- **Slug**: medidor-estreito
- **Decided**: 2026-12-12
- Verdict: go

**Roteamento (80/20 §4 + Anexo F)**: correção de defeito nomeado
(sobreposição do medidor a <786px, capturas do diagnóstico 078) com
consumidor nomeado (testador em janela pequena/minimizada, herdado do
075). Placar do diagnóstico: impacto 3 × confiança 3 × fechamento 4 ×
esforço-inverso 4 × risco-inverso 4 = 576 — à frente de patrulha de bots
(432), molduras de líderes (288) e pausa (144, instrumento sem capacidade
de partida). Rede segue bloqueada por NC-3 (SWE); 077 foi implementação,
portanto este ciclo é a entrega que mantém o anti-loop.

**Escopo**: helper puro de geometria do medidor (largura+translação por
largura da janela, folga lateral nomeada, piso de largura 180px layout) +
aplicação contínua no sistema responsivo ao mudar a largura (não só no
cruzamento de 900px) + trilho da barra em 100% da largura corrente.
Aceite formal: zero interseção medidor×painel e medidor×molduras para
larguras ≥640px até 899px; 800px e 1280×720 sem regressão. Abaixo de
640px: limitação documentada (largura mínima vence; sobreposição com
molduras pode retornar) — nunca alegada como corrigida. Fora: ocultar
superfícies, redesenho de layout, customização, pausa/velocidade, rede,
sim/hash.

**Sucesso**: testes unitários da geometria (800 regressão exata, 720/640
dentro do vão, piso 180); capturas headless pareadas 720/640 sincronia
aberta + regressões 800 e 720p; `./verify.sh` e CI verdes; ACR ≤2 rodadas.
R6 não executável (BF-007) — sem simulação.
Spec em `specs/078-medidor-estreito/spec.md` (FR-078-1..4).
