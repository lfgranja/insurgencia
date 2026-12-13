# Decisão enxuta — espalhar-rumores (feature)

- **Slug**: espalhar-rumores
- **Decided**: 2026-12-12
- Verdict: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica
(GDD §10.4, Agitador E) com consumidor nomeado (jogador nível ≥3 no
cliente + CLI do servidor pelo novo token). Placar do diagnóstico 082:
impacto 4 × confiança 4 × fechamento 4 × esforço-inverso 3 ×
risco-inverso 3 = 576. É a menor fatia da Fase 5 restante: reaproveita
`aplicar_analise_materialista` (molde integral), a cadência/dano de
`fase_ataque_pnjs` e `aplicar_dano_a_pnj` — sem entidade, geometria ou
cadência nova. As demais (Guerreiro R: orientação/"atrás"; Camponês W:
posturas/geografia do Delta; Intelectual Q: attack-speed inexistente)
exigiriam inventar semântica — fora deste ciclo.

**Escopo**: token `espalhar_rumores` (19→20 em `ACOES_PERMITIDAS`),
custo 30 Fôlego, alcance 10m, raio 5m, recarga 480t, nível mínimo 3,
`confuso_ticks` 120 (elite 60 via campo novo `elite` default false) com
decay pré-`fase_skills`; na fase de PNJs, confuso ataca o PNJ ativo mais
próximo a ≤2m (dano 8, desempate por distância→id) e **nunca** um jogador
(sem PNJ em alcance, não ataca ninguém). Cliente: tecla Z no PNJ ativo
mais próximo ≤10m + 7º slot de HUD. Servidor: zero diff (valida pela
lista). Fora: elite semeada de fábrica (só o campo), Panfletagem de
Súditos do Discurso (habilidade separada), Greve Geral (R do Agitador).

**Sucesso**: testes no `sim` (área/custo/recarga/alcance/nível/não-acumula/
elite/fase de ataque com jogador intacto/hash); regressão das alavancas e
do harness de bots verde; captura headless com `--bots` mostrando a
confusão em curso (cones dos guardas) ou o feed/estado, conforme o venue;
`./verify.sh` e CI verdes; ACR ≤2 rodadas. R6 não executável (BF-007).
Spec em `specs/084-espalhar-rumores/spec.md` (FR-084-1..5).
