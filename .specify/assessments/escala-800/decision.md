# Decisão enxuta — escala-800 (fluxo de correção direta)

- **Slug**: escala-800
- **Decided**: 2026-12-12
- Verdict: go

**Roteamento (80/20 §4 + Anexo F)**: correção de defeito nomeado
(sobreposições a 800×600, captura do 074) com consumidor nomeado
(testador em janela pequena/minimizada). Placar declarado no diagnóstico
do ciclo: impacto 3 × confiança 4 × fechamento 3 × esforço-inverso 3 ×
risco-inverso 3 = 324 — acima de customização persistente (sem
infraestrutura de persistência) e pausa/velocidade (risco de
determinismo), ambos DEFER.

**Escopo**: fator de escala responsivo puro + `UiScale` em runtime +
translações de centragem corrigidas; prova por aritmética + captura
headless a 800×600 e 1280×720. Fora: redesenho de layout, customização
persistente, pausa/velocidade, rede, sim/hash.

**Sucesso**: zero interseção de caixas primárias a 800×600; 720p
inalterado; `./verify.sh` e CI verdes; ACR sem blockers; screenshots
before/after no PR. R6 não executável (BF-007) — sem simulação.
Espec em `specs/075-escala-800/spec.md` (FR-075-1..4).
