# Research: rede real (ADR-004) — do espelho local à partida autoritativa

- **Slug**: rede-real
- **Created**: 2026-12-12
- **Evidence confidence (overall)**: medium

> Overall = **medium**: existência do gap e reutilidade do núcleo são
> `[EV]` alta por leitura de código; viabilidade externa (Lightyear ×
> Bevy 0.20, transporte UDP) está provada documentalmente em primárias,
> mas **nenhum spike foi compilado/executado** — compilação sob o gate,
> custo de CPU/banda e comportamento em NAT seguem `[NV]`. Selos:
> `[EV]` verificado localmente · `[EV-ext]` primária externa acessada ·
> `[NV]` não verificado · `[INF]` inferência/estimativa.

## Pergunta decisória e destino das NCs

Pergunta: *"que evidência separa `go` de `needs-clarification`/`kill` para
sair do espelho local para rede autoritativa multi-cliente?"*

| NC | Destino |
|---|---|
| NC-1 Lightyear 0.31 × Bevy 0.20.1 | Respondida com fonte: pacote existe, declara Bevy 0.20 e Rust ≥1.97.1 (atende 1.99.1); docs.rs acusa falha de build da 0.31.0 e há divergência UI de Releases — maturidade `[NV]` até spike |
| NC-2 Escopo mínimo/hosting | Respondida como fronteira: GDD §16.3/§19 mandam conexão direta 2–4 jogadores sem lobby/matchmaking; a demonstração loopback = processos locais na mesma máquina (sem hosting, sem porta pública); hosting público/deploy é do SWE |
| NC-3 Autorização SWE p/ networking | **Bloqueante para specify**: `AGENTS.md` lista networking como non-goal sem autorização explícita; ADR-004 autorizou a stack (Bevy+Lightyear), não cada fatia de rede |
| NC-4 Identidade anti-forja | Respondida com condições na nota de segurança/operação: identidade sempre do transporte (nunca do payload), emissor de token por operador, validação autoritativa no caminho de rede, tetos de taxa e replicação mínima pública são bloqueadores de desenho para qualquer servidor exposto |

## Registro de claims carregáveis

| ID | Afirmação | Selo/confiança | Destino |
|---|---|---|---|
| CL-1 | Não há rede alguma hoje (0 sockets/sessões/snapshots) | `[EV, alta]` (`gap-interno`) | Carrega o problema |
| CL-2 | Núcleo determinístico é reutilizável como autoridade (tick 30 Hz, fila, validação anti-replay, hash) | `[EV, alta]` código | Carrega o shape (reuso) |
| CL-3 | Lightyear 0.31.0 é compatível no papel com Bevy 0.20/Rust 1.99.1 e traz autoridade/replicação/predição/UDP | `[EV-ext, média]` crates.io/README/docs.rs; build docs.rs falhou | Carrega opção A com ressalvas |
| CL-4 | UDP fino próprio reutiliza o máximo do código, mas confiabilidade/ordenação/congestionamento viram subsistema próprio | `[EV-ext]` RFC 768/8085 + std — `[EV, alta]` desenho; custo `[INF]` | Carrega opção B e seu critério de parada |
| CL-5 | Bots locais 5v5 fecham valor jogável sem rede e sem dependência, mas não provam multiplayer | `[EV, alta]` desenho; falsa-confiança nomeada | Carrega opção C como valor imediato |
| CL-6 | Lobby/matchmaking/contas/NAT não são fornecidos pelo Lightyear (escopo além da fatia mínima) | `[NV]` ausência inferida do escopo documentado (`[EV-ext]` p/ o escopo) | Bounda o escopo (GDD §19 concorda) |
| CL-7 | Servidor exposto sem identidade-do-transporte, token por operador, revalidação no caminho de rede, limites de taxa e replicação mínima é forjável/inundável/vazante | `[EV, alta]` código + `[EV-ext, alta]` Netcode/RFCs na nota de segurança/operação | Carrega condições obrigatórias de qualquer opção exposta; loopback confiável reduz, não elimina |

Contrafactual: se CL-1 fosse falsa (já houvesse transporte/sessão), o ciclo
seria de correção; é verdadeira, logo qualquer fatia de rede é infraestrutura
nova, não remendo.

## Users & Demand

- Consumidor nomeado hoje: operador/testadores em loopback/LAN (2 processos
  na mesma máquina ou rede local) exercitando a tese do GDD §16.4 (dois
  clientes na mesma partida, servidor aceita só intenções). Jogador público
  via Internet/NAT é demanda futura do GDD §14.3, sem instância executável.
- JTBD: provar coordenação coletiva entre pessoas reais, não entre fixtures
  do mesmo processo — é o que o espelho local não entrega.

## Prior Art

- Interno: o antigo `nucleo/` Godot provou UDP real entre 2 clientes em
  loopback no E2E legado (ciclo 017, registro histórico em STATE/GDD §16.7);
  o padrão “servidor aceita só intenções + hash” já está contratado no
  `sim`/`contratos` atuais. A fatia mínima de rede já foi o caminho de
  prova do projeto antes — o que falta é re-materializá-la na stack Rust.
- Externo: padrão client-side prediction + reconciliação e servidor
  autoritativo com inputs por tick são o estado da arte documentado
  (Gambetta/Valve citados no GDD §14.4; Lightyear implementa o padrão com
  `Predicted`/`ConfirmedHistory`/rollback `[EV-ext]`). Lockstep com sync
  hashes (OpenRA, GDD §14.5) é a alternativa determinística clássica —
  o `hash_estado` atual já é o oráculo que ela exige.

## Market & Context

- Sem mercado: o custo de oportunidade é cada ciclo continuar sem prova
  multiplayer da tese central, e os DEFERs dependentes de peers remotos
  (frames reais, hospedagem comunitária) sem consumidor.
- Não fazer nada preserva o jogo solo provado até 075, mas deixa a promessa
  federada (§14.3) e o critério §16.4 inalcançáveis na stack vigente.

## Data & Constraints

- Gate: `./verify.sh` pedantic + `--locked`; repo proíbe `async` no código
  atual (servidor síncrono) e `unsafe_code` em toda produção — qualquer
  dependência de rede precisa compilar sob essas regras ou a exceção vira
  decisão explícita (ADR novo).
- ADR-004 fixa a letra “servidor com Lightyear”; UDP próprio ou bots como
  substitutos de rede exigem novo ADR/autorização SWE (divergência
  registrada, nunca silenciosa).
- Escala do GDD: MVP 2–4 jogadores (`§16.1`), 5v5 completo adiado até
  servidores estáveis (`§19`); metas `[HIPÓTESE]` de latência RTT ≤80 ms
  mesma-região / responsivo a 150 ms (`§14.1`) viram critérios de aceite
  de fatia futura, não premissas.
- Serialização de snapshot do `Mundo` não existe (só `Debug`); `exportacao`
  cobre conta/personagem, não estado de partida — peça nova obrigatória
  em qualquer opção de rede.

## Evidence Against the Idea

- Churn duplo (Bevy por minor + Lightyear pré-1.0 com guias de migração
  breaking a cada release) contra um gate pedantic sem exceções: o custo
  de manter Lightyear pode superar o de um transporte fino síncrono sobre
  `std::net` — a nota de alternativas ranqueia A por último exatamente por
  isso, e o docs.rs falho na 0.31.0 é sinal objetivo de maturidade.
- UDP próprio troca dependência por subsistema: ACK/retransmissão/
  ordenação/congestionamento escritos à mão são a fonte clássica de
  dessincronia silenciosa; só o `hash_estado` por tick como oráculo salva
  a honestidade, não a experiência.
- Bots locais podem virar teatro de aceite: 10 peers num `Mundo` só nunca
  exercitam perda/atraso — declarar o escopo é obrigatório para não vender
  prova de rede onde há prova de regra.
- Exposição real muda o modelo de confiança: `peer_id` autodeclarado,
  validação opt-in fora do caminho (`fase_skills` não revalida
  `mover`/replay) e fila ilimitada são aceitáveis em loopback confiável,
  inaceitáveis como servidor exposto — a nota de segurança/operação fecha
  NC-4 como condições de desenho, não como prova de implementação.
- A opção UDP fino (B) só mantém a vantagem de custo em loopback/LAN
  confiável: para servidor exposto precisaria reinventar token de conexão,
  anti-amplificação e limites de banda que o Netcode/Lightyear já traz —
  nesse escopo o ranking de esforço pode inverter.

## Gaps & Open Questions

- `[NV]` Spike de compilação não executado em nenhuma opção (Lightyear
  oficial ou `UdpSocket` mínimo sob `verify.sh`) — é a pré-condição de
  aceite da primeira fatia, não premissa deste assess.
- `[NV]` Custo CPU/banda para 10 peers a 30 Hz com snapshots; latência
  real com RTT injetado; comportamento sob perda/duplicação em LAN.
- NC-3 segue aberta por natureza (decisão do SWE, não evidência): sem
  autorização explícita para networking/fatia, o `go` não avança a specify.
- NC-4 destino: **respondida com condições** — join público anônimo é
  no-go; convite-only por operador é o escopo máximo defensável ao
  servidor exposto, e loopback/LAN confiável é o escopo demonstrável sem
  infraestrutura de token. Nomes de API do book (posteriores à 0.31 estilo
  `Authentication::Manual`) seguem `[NV]` até conferência na versão fixada.

## Sources

- Locais (base `e56161f`): `crates/sim/src/lib.rs`, `crates/contratos/src/lib.rs`,
  `crates/servidor/src/main.rs`, `crates/cliente/src/{main,lib}.rs`,
  `crates/exportacao/src/lib.rs`, `docs/GDD - Insurgência.md` §14/§16/§19,
  `docs/adr/004-migracao-bevy-lightyear.md`, `AGENTS.md`, constituição v1.2.2.
- Notas desta pesquisa: `docs/research/2026-12-12-rede-real-{gap-interno,lightyear,alternativas,seguranca-operacao}.md`.
- Externas primárias (detalhe nas notas): crates.io/docs.rs/GitHub do
  Lightyear e seu book oficial; RFC 768/8085/8489/8445/8656/9147 (IETF);
  netcode 1.03 STANDARD; doc std `std::net::UdpSocket`; Bevy 0.20
  release/migration (bevy.org); `bevy_app::ScheduleRunnerPlugin` (docs.rs).
