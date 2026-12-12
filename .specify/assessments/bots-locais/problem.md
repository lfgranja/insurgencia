# Problem Definition: partida completa em escala sem rede

- **Slug**: bots-locais
- **Created**: 2026-12-12
- **Inputs used**: intake.md | research.md | assess rede-real (opção C)

## Problem Statement

O cliente local roda uma partida solo com dois peers-fixture passivos
(alvo/sinal): não há como exercitar vitória, molduras de grupo e hash em
escala de partida (10 peers) sem rede, e a rede está bloqueada por NC-3.
O testador solo não consegue ver o jogo que o GDD descreve — coordenação
de grupo até a Autogestão — nem mesmo em forma local honesta.

## Affected Users & Stakeholders

- **Users**: operador/testador solo, hoje único jogador executável.
- **Stakeholders**: projeto (pré-condição local dos critérios §16.4);
  SWE (nenhuma autorização nova é pedida: zero rede).

## Goals

- Partida local opt-in com 10 peers no `Mundo` (humano + bots), dirigidos
  por policy pura determinística, até a vitória provável sem input humano.
- Prova reproduzível: harness tick-a-tick da lib chega a
  `ResultadoPartida::Vitoria` com hash final idêntico em duas execuções.
- Rotulagem honesta permanente na HUD enquanto bots estiverem ativos.

## Non-Goals

- Rede, sockets, lobby, matchmaking, NAT (NC-3 do assess `rede-real`).
- Comportamento de jogo p/ bots (coletar/construir/atacar): só o mínimo
  p/ vitória provável; balanceamento de IA é ciclo próprio.
- Molduras individuais p/ bots 4..=10, equipes 5v5 reais ou funções
  distintas por bot.
- Tocar `sim`, hash, servidor CLI ou regras canônicas.

## Success Metrics

- Baseline hoje: 3 peers, 0 bots agindo, vitória só com input humano/script.
- Meta: com `--bots`, harness determinístico vence em <4000 ticks com hash
  reprodutível; GUI exibe o rótulo de bots nas capturas; `./verify.sh` e CI
  verdes no head exato; ACR sem blockers.

## Cost of Inaction

Cada ciclo de HUD/gameplay continua validando grupo sobre fixtures
passivas; a escala de partida (preço de rede, molduras, eventos) só será
medida quando a rede chegar — tarde demais para ser barata.

## Open Questions

- Nenhuma bloqueante (NC-B1…B3 respondidas no `research.md`).
- `[NV]` custo de frame em GUI e aceite visual do rótulo — validar por
  captura headless e por leitura do diff no PR.

## Restrições nomeadas

Constituição v1.2.2 (determinismo, sem relógio/rand no núcleo);
`AGENTS.md` (pt-BR, pedantic, gate `--locked`, screenshot obrigatório em
PR de UI, janela só `--minimizado`/headless); GDD §16 (MVP 2–4 jogadores,
vitória por Autogestão); sim intocado.
