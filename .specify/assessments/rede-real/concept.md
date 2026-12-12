# Concept: rede real — do espelho local à partida autoritativa

- **Slug**: rede-real
- **Created**: 2026-12-12
- **Recommended option**: none

## Options

### Option A — Lightyear integral conforme ADR-004

- **Sketch**: servidor Bevy headless com Lightyear 0.31 pinado; adapter
  `Mundo`↔ECS (ou replicação só-de-inputs sobre o `Mundo` determinístico);
  canais confiáveis p/ comandos, replicação mínima pública, predição só do
  jogador local; conexão Netcode com token emitido pelo operador.
- **Appetite**: large (budget, não estimativa) — ~3–5× a opção C `[INF]`.
- **Trade-offs**: única opção conforme à letra da ADR-004 e a que já traz
  Netcode (identidade do transporte, anti-amplificação, interest management,
  bandwidth) cobrindo os bloqueadores CL-7 sem subsistema próprio. Custo:
  churn duplo Bevy+Lightyear pré-1.0, docs.rs falho na 0.31.0, e o adapter
  ECS↔`Mundo` engine-free é trabalho de integração não provado.
- **Rabbit holes**: reescrever regras do `sim` em sistemas ECS; perseguir
  breaking changes a cada minor; replicar `Jogador` integral por conveniência
  (vaza estado interno — CL-7).

### Option B — UDP fino próprio sobre o `sim` determinístico

- **Sketch**: `std::net::UdpSocket` síncrono no servidor (sem async, como o
  repo hoje); cliente envia intenções do contrato, servidor valida como hoje
  e devolve tick+hash; snapshot JSON novo p/ ressincronizar; em loopback/LAN
  confiável o `seq` anti-replay substitui ACK genérico.
- **Appetite**: medium em loopback/LAN (~2–3× C `[INF]`); large se exigir
  exposição pública — aí token de conexão, anti-flood e limites de banda
  viram subsistema próprio equivalente ao Netcode.
- **Trade-offs**: reuso máximo (`sim` intacto, validação, hash-oráculo) e
  soberania sem dependência nova; diverge da letra da ADR-004 (exige novo
  ADR + autorização SWE). Risco central: confiabilidade caseira mal feita =
  dessincronia silenciosa — mitigável pelo hash por tick, não eliminado.
- **Rabbit holes**: congestionamento justo na Internet aberta (RFC 8085);
  NAT traversal; reinventar sessão/token quando o escopo virar público.

### Option C — Bots locais 5v5 (+ loopback mínimo opcional)

- **Sketch**: 9 bots determinísticos no mesmo processo alimentando a fila
  de comandos do espelho (1 humano + 9 bots = 5v5), provando regras/vitória
  em escala com hash final reproduzível via servidor CLI; rede real fica
  para o ciclo seguinte, com decisão própria.
- **Appetite**: small (budget) — menor dos três; zero dependência nova.
- **Trade-offs**: fecha valor jogável já e prepara o terreno (partida
  10-peer determinística), mas **não prova multiplayer**: perda/ordem/atraso
  nunca são exercitados. Vender C como prova de rede seria teatro — o
  escopo precisa ser declarado em qualquer PR derivado.
- **Rabbit holes**: balancear bots como feature de jogo; confundir vitória
  local com prontidão de rede e pular o spike de transporte.

### Do-nothing (avaliado)

Manter o solo atual: custo zero, preserva tudo que os ciclos 066–075
provaram, mas a tese federada do GDD §14.3 e o critério §16.4 seguem
inalcançáveis na stack Rust, e os DEFERs dependentes de peers remotos
seguem sem consumidor.

## Recommendation

**Recommended option: none** — nenhuma fatia de rede é especificável hoje
sem violar uma trava: A exige spike de integração não executado (`[NV]`)
e appetite large em cima de churn duplo; B diverge da ADR-004 e só é
barata em loopback confiável, escopo que precisa de autorização para
divergência registrada; C não responde à pergunta da rede. A sequência
preferida, para quando o SWE decidir NC-3, é **C (valor imediato, ciclo
próprio) → spike comparativo A1/B1 em loopback → escolha A×B por evidência
do spike + novo ADR se B**. Até lá, expor servidor além de loopback/LAN
confiável sem as condições CL-7 é no-go explícito desta síntese.

## Out of Scope (para qualquer fatia futura especificável)

- Lobby, matchmaking, contas e join público anônimo (GDD §19; CL-7).
- NAT traversal/relay público e deploy (competência do SWE).
- 5v5 público como primeira fatia (GDD §19 adia até servidores estáveis).
- Mudar regras canônicas, ordem de fases ou formato do `hash_estado`.

## Assumptions to Validate

- A1: o exemplo oficial mínimo do Lightyear (`simple_setup`/`simple_box`)
  compila e roda headless sob toolchain 1.99.1 + gate pedantic do repo —
  validar no spike A1; se falhar, A perde a conformidade prática.
- A2: em loopback/LAN, redundância de comandos + dedup por `seq` + hash por
  tick bastam sem ACK completo — validar no spike B1 com perda injetada.
- A3: o snapshot serializável novo cabe no orçamento de banda de 10 peers
  a 30 Hz — medir no spike; sem medida, replicação integral é no-go (CL-7).
- A4: partidas 10-peer com bots (C) mantêm o hash final idêntico ao do
  servidor CLI com o mesmo roteiro — validar no ciclo próprio de C.
