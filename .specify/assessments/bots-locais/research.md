# Research: bots locais determinísticos no espelho

- **Slug**: bots-locais
- **Created**: 2026-12-12
- **Evidence confidence (overall)**: high

> Overall = **high** para viabilidade/desenho (código lido no HEAD `4c22a02`
> em dois diagnósticos independentes, convergentes); custo de frame em GUI e
> legibilidade do rótulo novo seguem `[NV]` até captura do ciclo.

## Destino das NCs

| NC | Destino |
|---|---|
| NC-B1 peers/ações mínimas | **Respondida com fonte**: 3 bots-líderes (1/Nó) bastam — `propaganda_no` 1×/líder após nível 3 (progressão automática 900 ticks/nível), propagação de 600 ticks e `fase_vitoria` no tick seguinte`; demais bots idle. Sem mover/coletar/construir é preciso p/ vitória provável |
| NC-B2 onde mora a policy | **Respondida com fonte**: lib pura do cliente (`comandos_bots(&Mundo, ...) -> Vec<Comando>`), Bevy só traduz p/ `agendar_comando`; sim zero mudança (tudo já é `pub`) |
| NC-B3 rotulagem | **Respondida como condição de desenho**: linha permanente `Bots locais: N (espelho, sem rede)` na HUD enquanto a flag estiver ativa; molduras atuais já dizem `(espelho)` |

## Users & Demand

- Consumidor: operador/testador solo (único jogador real hoje), que ganha
  uma partida completa em escala sem depender de rede — pré-condição do
  critério GDD §16.4 (partida com múltiplos peers) na forma local honesta.
- JTBD: exercitar vitória, molduras e hash com 10 peers sem segundo
  processo/máquina.

## Prior Art

- Interno: `demo_deterministica.rs` já prova o padrão “policy fixa →
  `agendar_comando` → hash por tick” com 2 peers; os peers 2/3 scaffold do
  cliente já exercitam molduras/sinais. `metricas::correr_partidas` é
  telemetria sintética, **não** dirige o `Mundo` — bots de gameplay são
  código novo, como qualquer policy.
- Externo: nenhum necessário — o problema é determinista e local; importar
  framework de bot/IA seria dependência sem consumidor.

## Market & Context

- Sem mercado: o custo de oportunidade é continuar testando vitória e HUD
  de grupo só com fixtures estáticas (P2/P3 sem agência).

## Data & Constraints

- Determinismo: policy sem relógio/rand/`HashMap`; iteração `BTreeMap`
  ascendente; `seq/request_id` monotônicos **por peer** derivados do
  próprio `Jogador` (nunca do `ComandoLocal` do humano).
- Gate/venue: `forbid(unsafe_code)` + pedantic; HUD com screenshot
  antes/depois obrigatória (venue headless sem janela do ciclo 075).
- Escopo de rede: zero — bots são peers no mesmo processo; nenhuma
  autorização NC-3 é invocada nem simulada.

## Evidence Against the Idea

- Teatro de evidência é o risco nº1: 10 peers no mesmo `Mundo` nunca
  exercitam perda/ordem/atraso — vitória local **não** prova prontidão de
  rede (mitigação: rótulo permanente + linguagem do PR).
- GUI roda 1 decisão/frame e o acumulador avança até 4 ticks/frame: a GUI
  é espelho, não oráculo — a prova de hash tem de ser o harness tick-a-tick
  da lib, não a janela.
- O servidor CLI pré-valida o lote inteiro antes do tick 0 (nível 1), logo
  paridade CLI da partida com bots **não** é alegável sem mudar o servidor;
  fora do escopo — a prova é determinismo interno + vitória no harness.
- Molduras seguem hardcode de 3 peers: bots 4..=10 não ganham moldura
  própria neste ciclo (custo de clutter/sincronização por frame).

## Gaps & Open Questions

- `[NV]` Custo de frame da policy+agenda em GUI real (esperado desprezível:
  ≤9 decisões/frame; medir só se a captura mostrar travamento).
- `[NV]` Aceite visual do rótulo novo a 720p/800px (captura pareada do ciclo).
- Sem NC aberta bloqueante: NC-B1…B3 respondidas acima.

## Sources

- Locais (HEAD `4c22a02`): `crates/sim/src/lib.rs` (ações, Nós, fases,
  validação), `crates/cliente/src/{main,lib}.rs`, `crates/sim/examples/demo_deterministica.rs`,
  `.specify/assessments/rede-real/{concept,decision}.md`, GDD §16.
- Diagnósticos do ciclo 077 (2 subagentes read-only, convergentes): viabilidade
  de código (desenho mínimo, LOC ≈200–250, sim zero mudança) e riscos
  (rotulagem, determinismo, venue headless).
