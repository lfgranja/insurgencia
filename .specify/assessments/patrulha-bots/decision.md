# Decisão enxuta — patrulha-bots (feature)

- **Slug**: patrulha-bots
- **Decided**: 2026-12-12
- Verdict: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO com consumidor
nomeado (testador solo com `--bots`, ciclo 077) e comportamento
observável (marcadores em movimento no minimapa + posições no harness).
Placar do diagnóstico 079: impacto 4 × confiança 3 × fechamento 4 ×
esforço-inverso 3 × risco-inverso 3 = 432 — nº2 atrás das colisões
verticais (576, entregues no 079). Molduras de líderes e pausa seguem
inelegíveis (filtro de consumidor); rede bloqueada por NC-3 (SWE).

**Escopo**: ramo estrito `peer>=7` em `comandos_bots` (patrulha
stateless rumo aos cantos (±120,±90)m ciclando por tick, passo clampado
de 0,9m pré-validado por `ValidacaoComandos`, guardas de imobilizado e de
`mover` já enfileirado) — retificado na implementação: o perímetro de ±1m
colidia no centro do minimapa (ver converge do ciclo) + marcadores 7–10 no minimapa (spawn permanente,
ocultos quando o peer está ausente — sem `--bots` somem sozinhos).
Fora: patrulha de líderes 4–6, avatares 3D dos bots, molduras 4–10,
qualquer toque em `sim`/`servidor`/`contratos`, rede.

**Sucesso**: testes da policy (passo válido, guardas, lote sem vazamento
p/ líderes, harness de vitória do 077 intacto); captura headless com
`--bots` mostrando os marcadores em deslocamento; sem a flag, minimapa
idêntico ao 079; `./verify.sh` e CI verdes; ACR ≤2 rodadas.
R6 não executável (BF-007) — sem simulação. Spec em `specs/080-patrulha-bots/spec.md` (FR-080-1..4).
