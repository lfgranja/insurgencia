# Intake: bots locais determinísticos (partida 10-peer no espelho)

- **Slug**: bots-locais
- **Created**: 2026-12-12
- **Source**: assess `rede-real` opção C (sequência preferida) + diagnóstico do ciclo 077
- **Type**: feature

## Idea (as captured)

Adicionar bots locais determinísticos ao espelho do cliente (opt-in por
flag), alimentando a mesma fila de comandos do `Mundo`, para exercitar uma
partida com 10 peers (1 humano + bots) até a vitória provável — sem rede,
sem socket, sem alegar prova de multiplayer.

## Restated

Preencher a partida local com peers não-humanos dirigidos por uma policy
pura e determinística, rotulados como scaffold na HUD, provando escala de
peers e o caminho de vitória com hash reproduzível.

## Origin & Context

- **Raised by**: diagnóstico 80/20 pós-076 — rede/spike inelegíveis sem
  NC-3 do SWE; bots são o passo C da sequência do assess `rede-real`.
- **Trigger**: cliente hoje semeia só 3 peers (humano + alvo + sinal);
  molduras/HUD foram desenhadas para scaffold, não para partida completa.
- **Contexto no disco** (ponteiro): `sim` já expõe `POSICOES_NOS_LOCAIS`,
  progressão automática de nível (900 ticks) e vitória por Propaganda nos
  3 Nós (600 ticks); `semear_espelho_local` já torna a vitória alcançável.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-B1 — Quantos peers/bots e quais ações mínimas bastam para vitória provável sem virar IA de jogo?]
- [NEEDS CLARIFICATION: NC-B2 — Onde mora a policy (lib pura testável vs sistema Bevy) para o hash ser reproduzível fora da GUI?]
- [NEEDS CLARIFICATION: NC-B3 — Como rotular na HUD para não vender scaffold como 5v5 real?]

## Saída para o próximo estágio

NC-B1…NC-B3 ao `research.md` com destino único. Parada dura no `decision.md`
se este disparo fosse só-assess; aqui o ciclo 077 é feature completa e o
`go` destrava o specify subsequente no mesmo PR.
