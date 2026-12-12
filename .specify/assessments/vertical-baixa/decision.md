# Decisão enxuta — vertical-baixa (fluxo de correção)

- **Slug**: vertical-baixa
- **Decided**: 2026-12-12
- Verdict: go

**Roteamento (80/20 §4 + Anexo F)**: correção de defeito nomeado
(colisões verticais a <600px de altura, capturas do 078) com consumidor
nomeado (testador em janela pequena/minimizada, herdado de 075/078).
Placar do diagnóstico 079: impacto 3 × confiança 4 × fechamento 4 ×
esforço-inverso 3 × risco-inverso 4 = 576 — à frente da patrulha de bots
(432) e de candidatos inelegíveis (molduras de líderes sem consumidor
provado, pausa-instrumento, ocultar molduras <640px). Rede segue
bloqueada por NC-3 (SWE). Terceiro ciclo de implementação consecutivo
(077/078/079) — anti-loop satisfeito por entrega, não por nota.

**Escopo**: helper puro `geometria_vertical_janela(largura, altura)` +
aplicação contínua por (largura, altura) no sistema responsivo: minimapa
com 132px de layout quando H<600 (188 caso contrário), `bottom` dos slots
derivado da sobreposição horizontal com o minimapa, teto de altura do
painel calculado para H<600 com folga de 8px ao obstáculo (minimapa/slots)
e clamp [28%, teto atual]. Aceite formal: zero interseção entre painel,
minimapa e slots para 480≤H<600 e W≥640; H≥600 idêntico ao 078. Abaixo de
480px de altura: limitação documentada. Fora: ocultar superfícies,
redesenho, mapa de rotas, molduras/feed/recursos, rede, sim/hash.

**Sucesso**: testes unitários da geometria (regressão exata a 800×600 e
1280×720; vão vertical ≥8px na faixa aceita); capturas headless pareadas
720×540/640×480; `./verify.sh` e CI verdes; ACR ≤2 rodadas.
R6 não executável (BF-007) — sem simulação.
Spec em `specs/079-vertical-baixa/spec.md` (FR-079-1..4).
