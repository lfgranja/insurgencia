# Rede real autoritativa 5v5 — alternativas (Lightyear × UDP fino × adiar rede pública)

- **Data**: 2026-12-12 · **Tipo**: research (arquitetura, sem implementação) · **HEAD**: `e56161f`
- **Pergunta**: como sair de servidor CLI `stdin` (sem sockets) para rede autoritativa 5v5, dado o `sim` determinístico atual?
- **Método**: código local lido no worktree + fontes primárias externas consultadas em 2026-12-12 (título+URL na lista final). Afirmações externas carregadas buscam ≥2 fontes independentes; subclaims com fonte única ficam marcados no texto e sem fonte viva verificada ⇒ `[NV]`. Esforços relativos são estimativa `[INF]` do autor, não fato externo.

## 0. Base local verificada (o que existe para reutilizar)

- `Mundo` engine-free recebe comandos por fila (`agendar_comando`, `VecDeque`) e avança em `avancar_tick` a 30 Hz (`PASSO_SEGUNDOS = 1/30`), fases ordenadas fixas: `crates/sim/src/lib.rs:15,1378,1386`.
- `hash_estado()` é SHA-256 canônico ordenado: `crates/sim/src/lib.rs:3257`. O cliente é espelho local `Simulacao(Mundo)`: `crates/cliente/src/main.rs:91`, HUD exibe prefixo de 12 chars via `hash_curto`: `crates/cliente/src/lib.rs:237`.
- `contratos`: `PROTOCOL_VERSION = 1`, `TipoPacote::{Join,JoinAceito,JoinRecusado,Comando,Snapshot,EventoDesafio}`; `normalizar_pacote` só sobrescreve chaves do contrato e nunca confia em chaves do cliente: `crates/contratos/src/lib.rs:20,48,202`.
- Servidor atual: lê `peer_id acao seq request_id [x y]` da `stdin`, valida monotonicidade/ação via `ValidacaoComandos` **antes** de `agendar_comando`, imprime `<tick>\t<hash>`: `crates/servidor/src/main.rs:198`. Busca por `lightyear|UdpSocket|std::net` em `crates/` + `Cargo.toml` = **zero ocorrências** (conferido em 2026-12-12) — não há rede.
- Não-reuso honesto: `exportacao` exporta `ContaExportada`, não estado de `Mundo` (`crates/exportacao/src/lib.rs:68`) — snapshot de partida exige serializador novo. `metricas::correr_partidas` gera telemetria sintética aritmética, **não** dirige `Mundo` (`crates/metricas/src/lib.rs:288`) — bots de gameplay também são código novo.
- ADR-004 adotou Bevy 0.20.1 + Lightyear 0.31 e previu servidor headless com `ScheduleRunnerPlugin` + `lightyear`, assumindo “churn de API ~3 em 3 meses do Bevy 0.x”: `docs/adr/004-migracao-bevy-lightyear.md:17,30` (governança local: divergir exige novo ADR + autorização SWE).

## A) Lightyear sobre Bevy (conforme ADR-004)

**O que entrega [`EXT`]**: servidor autoritativo client-server (F-LY-INTRO); replicação de entidades/componentes do `World`, predição com rollback e interpolação de snapshots (F-LY-README); canais com confiabilidade/ordenação/prioridade configuráveis — confiável reenvia até ACK (F-LY-SETUP). Fragmentação >~1200 B e redundância de inputs dos últimos frames constam do README (F-LY-README). Suporte declarada: Lightyear 0.31 ↔ Bevy 0.20, Rust ≥1.97.1 (F-LY-README; tabela de pareamento repetida nas releases, F-LY-RELEASES). ⚠️ `[NV]` divergência: a página de Releases consultada lista `0.30.0` como “Latest”; o objeto Release da 0.31 não foi confirmado vivo — verificar tag/crate no ciclo de adoção antes de pinar.

**Esforço relativo `[INF]`**: **L (≈3–5× C)** — maior dos três. **Reuso**: cliente Bevy 0.20.1 e `contratos` conceitual; `sim` só entra via adapter `Mundo`↔ECS (componentes registrados replicáveis, F-LY-SETUP), pois o `Mundo` atual não é ECS. Servidor `stdin` é descartado (headless Bevy novo, previsto na ADR-004:30).

**Risco principal [`EXT`]**: churn acoplado em duas camadas — Bevy publica migração por minor (guia 0.19→0.20 na release 0.20, F-BEVY020) e o Lightyear traz *migration guides com breaking changes* recorrentes (troca do backend de replicação p/ `bevy_replicon` na 0.27, serializer `bincode→postcard` e timelines virando `Resource` na 0.29, remoção de `PeerMetadata` na 0.30: F-LY-RELEASES). Cada bump Bevy pode virar migração dupla sob `verify.sh` pedantic/`forbid(unsafe_code)` sem exceções novas.

**Fatias**: A1 `cargo add lightyear=0.31` pinado + exemplo oficial client/server loopback *sem tocar no sim* (prova compatibilidade real, resolve o `[NV]` acima) → A2 adapter mínimo: replicar posição dos jogadores `Mundo→Component`, 2 peers `mover` convergem → A3 inputs do cliente via `agendar_comando` validado no servidor → A4 10 peers, predição só do jogador local.
**Critério de parada**: se A1/A2 exigir reescrever regras do `sim` em sistemas ECS, violar `forbid(unsafe_code)`/`deny(pedantic)` ou divergir hash entre peers após correção — parar, registrar evidência e escalar p/ novo ADR antes de insistir.

## B) Transporte UDP fino próprio sobre o `sim` determinístico

**Desenho**: `std::net::UdpSocket` síncrono (sem async, conforme convenção do repo); cliente envia `Comando` JSON do contrato (`normalizar_pacote` na borda), servidor valida como hoje (`seq`/`request_id` monotônicos já recusam replay no `sim`), avança ticks e devolve `<tick,hash>` + snapshot sob demanda p/ ressincronizar. Determinístico input-only reduz o problema: redundância (últimos N comandos por peer) + dedup por `seq` substituem ACK genérico.

**Por que “fino” não é grátis [`EXT`]**: UDP é não-confiável, sem ordenação e sem garantia de entrega/duplicidade (F-RFC768; F-STDUDP “unordered, unreliable”); na Internet aberta a aplicação precisa prover o que o protocolo não tem — controle de congestionamento, RTT/retransmissão, tamanho de mensagem/anti-fragmentação (F-RFC8085 §3, abstract e §3.1). A std entrega primitivas suficientes e síncronas — `bind/send_to/recv_from/set_nonblocking` (F-STDUDP; interface datagrama da F-RFC768) — sem crate novo.

**Esforço relativo `[INF]`**: **M (≈2–3× C)** p/ LAN confiável; **L** se exigir NAT traversal/congestionamento justo público. **Reuso**: máximo — `sim` intacto, validação+monotônicos do servidor, `contratos` na borda, espelho do cliente só troca a fonte de comandos; serializador de snapshot é a única peça nova relevante.

**Risco principal**: confiabilidade/ordenação caseiras (ACK, retransmit, circuit-breaker) vira subsistema próprio; erro aqui = dessincronia silenciosa ou tempestade de retransmissão — mitigável justamente pelo `hash_estado` por tick como oráculo de divergência.

**Fatias**: B1 loopback: `--udp 127.0.0.1:<porta>` no servidor recebe 1 peer `mover`, responde `tick+hash`; teste de integração sobe os dois binários (padrão já usado nos testes CLI) → B2 dedup por `seq` + redundância de comandos + ACK mínimo em LAN → B3 snapshot JSON novo + ressync quando `hash` diverge → B4 10 peers em LAN com hash idêntico nos clientes. Público (NAT/congestion) fica fora até B4 verde.
**Critério de parada**: se após B3 a divergência de hash persistir em LAN controlada, ou se a confiabilidade exigir implementar congestion control completo (F-RFC8085) — parar o transporte próprio e reavaliar A com evidência.

## C) Adiar rede pública: bots locais 5v5 (+ loopback mínimo opcional)

**Desenho**: 9 bots determinísticos no mesmo processo alimentam `agendar_comando` no `Mundo` do cliente (1 humano + 9 bots = 5v5), reusing o espelho Bevy atual; opcionalmente, 2 clientes loopback via o mesmo `UdpSocket` de B1 **sem** confiabilidade — loopback prende o escopo à máquina local, LAN exige bind `UNSPECIFIED` (F-STDUDP, nota de `bind`; ambientes controlados dispensam congestionamento próprio, F-RFC8085 §3.1.9). Servidor headless local, se quiser, roda sem janela via `ScheduleRunnerPlugin`/`MinimalPlugins` (F-BEVY-SCHED), padrão já previsto na ADR-004:30.

**Esforço relativo `[INF]`**: **S (1×)** — menor dos três; zero dependência nova, zero transporte. **Reuso**: total (`sim`, cliente, CLI servidor como oráculo de hash); bots = policy nova simples (mover/coletar/construir) sobre a fila existente — `metricas` serve só de padrão “sem relógio/rede/aleatoriedade”, não de código de bot.

**Risco principal**: falsa confiança — 10 peers num `Mundo` só nunca exercitam perda/ordem/atraso; vitória local **não** prova rede. Mitigado declarando o escopo: C fecha *valor jogável e regras* (Autogestão na Ilha Central em 5v5), não prova multiplayer.

**Fatias**: C1 flag de bots no cliente (9 peers policy-driven, seed fixa) → C2 partida completa até vitória/derrota com `hash` final igual ao do servidor CLI submetido ao mesmo roteiro de comandos → C3 (opcional) loopback 2 clientes.
**Critério de parada (conclusão da fase)**: partida 10-peer fecha deterministicamente sob `./verify.sh` com hash reproduzível via CLI; a partir daí, rede real vira ciclo próprio (B) por decisão SWE, não por inércia.

## Recomendação ranqueada

1. **C primeiro** — fecha o 5v5 jogável e valida regras/vitória já no ciclo atual, com risco e dependência zero; é a fatia demonstrável mínima.
2. **B em seguida** — caminho público soberano que reutiliza o determinismo (comandos+hash+`seq`) em vez de reescrever o jogo em ECS; loopback→LAN→snapshot antes de qualquer NAT/congestionamento.
3. **A por último (ADR-004 em espera)** — predição/replicação prontas, mas churn duplo Bevy+Lightyear (`[NV]` na 0.31) e adapter ECS↔`Mundo` custam mais que o problema até existir servidor ECS; reabrir com spike A1 verde sob a ADR-004 vigente (novo ADR só para divergir dela, i.e. opção B).

> Nota de governança: B/C divergem da letra da ADR-004 (“servidor … de `lightyear`”) — adoção exige novo ADR/autorização SWE; nada aqui autoriza implementar rede sem essa decisão.

## Fontes primárias consultadas em 2026-12-12

| ID | Título | URL |
|---|---|---|
| F-LY-INTRO | Lightyear book — Introduction | https://cbournhonesque.github.io/lightyear/book/introduction.html |
| F-LY-SETUP | Lightyear book — Setup (canais: reliability/ordering/priority) | https://cbournhonesque.github.io/lightyear/book/tutorial/setup.html |
| F-LY-README | Lightyear — README (`main`: features, matriz Bevy, 0.31↔0.20) | https://raw.githubusercontent.com/cBournhonesque/lightyear/main/README.md |
| F-LY-RELEASES | cBournhonesque/lightyear — Releases (migration guides 0.27–0.30) | https://github.com/cBournhonesque/lightyear/releases |
| F-BEVY020 | Bevy 0.20 (release notes + guia de migração 0.19→0.20) | https://bevy.org/news/bevy-0-20/ |
| F-BEVY-SCHED | `bevy_app::ScheduleRunnerPlugin` (docs.rs, bevy_app 0.20.1) | https://docs.rs/bevy_app/latest/bevy_app/struct.ScheduleRunnerPlugin.html |
| F-RFC768 | RFC 768 — User Datagram Protocol (IETF) | https://www.rfc-editor.org/rfc/rfc768.html |
| F-RFC8085 | RFC 8085 — UDP Usage Guidelines (IETF BCP 145) | https://www.rfc-editor.org/rfc/rfc8085.html |
| F-STDUDP | `std::net::UdpSocket` (Rust std) | https://doc.rust-lang.org/stable/std/net/struct.UdpSocket.html |

Fontes locais (HEAD `e56161f`): `docs/adr/004-migracao-bevy-lightyear.md`; `crates/sim/src/lib.rs`; `crates/contratos/src/lib.rs`; `crates/servidor/src/main.rs`; `crates/cliente/src/main.rs`; `crates/cliente/src/lib.rs`; `crates/exportacao/src/lib.rs`; `crates/metricas/src/lib.rs`.
