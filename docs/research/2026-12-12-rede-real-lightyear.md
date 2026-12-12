# Lightyear × Bevy 0.20.1 para rede autoritativa 5v5 — viabilidade

Pergunta: Lightyear (pin histórico 0.31.0, ADR-004) é viável com Bevy 0.20.1 + Rust 1.99.1 do repo? Inclinação: **viável-com-ressalvas** (detalhe abaixo). Acesso às fontes: 2026-12-12.

## O que muda

- **Versão/compatibilidade exatas:** `lightyear 0.31.0` (2026-10-21) declara Bevy 0.20 e Rust ≥1.97.1 — atendido pelo pin 1.99.1 do repo [S1][S2][S4]. Instalação: `lightyear = "0.31"` [S2][S3]. Dependências diretas `bevy_app/bevy_ecs 0.20` [S3][S4].
- **Modelo client/server:** grupos `ClientPlugins`/`ServerPlugins` com `tick_duration` configurável (ex.: 60 Hz nos exemplos; o repo roda 30 Hz — parametrizar) [S13]; cliente/servidor são entidades Bevy (`Link`+`Client`/`Server`+`ReplicationSender`/`Receiver`+`MessageManager`), protocolo compartilhado registrado (mensagens/componentes/canais) antes de spawnar cliente/servidor [S7][S13]. Servidor aceita conexões e dispara `Start`; cliente dispara `Connect` [S7].
- **Autoridade/replicação:** biblioteca "para jogos multiplayer server-authoritative" [S2][S3]; replicação de mundo via `bevy_replicon` (interest management, pre-spawn) [S2]; canais com garantias de confiabilidade/ordem configuráveis e fragmentação >~1200 B [S2][S12].
- **Prediction/interpolation:** opt-in por componente/entidade — `Predicted`+`ConfirmedHistory`+rollback (políticas state/input) [S8], `Interpolated`+`InterpolationTarget`+função de lerp [S9]; inputs bufferizados por tick e retransmitidos contra perda [S2][S12].
- **Transportes:** UDP nativo; via `aeronet`: WebSocket, Steam, WebTransport (wasm); `crossbeam` local/teste [S2][S6][S12]. Camada de conexão sobre UDP = Netcode (netcode.io), com `ConnectToken` [S6][S7].
- **Prova de caminho oficial:** `simple_setup` (mínimo cliente+servidor+replicação) e `simple_box` (prediction/interpolation) com servidor headless executável (`cargo run -- server`; `--no-default-features --features=server,...`) [S10][S2]. É o spike natural.
- **Preço de integração:** o `sim` atual é `Mundo` engine-free (não ECS Bevy) com servidor CLI stdin — adotar Lightyear exige ponte: rodar o `sim` autoritativo dentro de um App Bevy server consumindo inputs via mensagens, ou replicação determinística só-de-inputs (suportada quando a simulação é determinística [S2]), ou portar regras p/ ECS. Qual rota compila sob `verify.sh` é **[NV]** até spike.

## O que não muda

- **Não fornece serviço de plataforma:** lobby/matchmaking/contas não aparecem como crate/serviço no layout do repo [S2] — ausência tratada como **[NV]/fonte única por inspeção**. A distribuição segura do `ConnectToken` (backend HTTPS/TCP+TLS) é responsabilidade do integrador [S6][S11-auth]. O exemplo `lobby` é só padrão de topologia/recursos em código (dedicado ou host), não serviço [S11-lobby].
- **NAT:** travessia NAT não documentada nas fontes lidas **[NV]**. Arquitetura dedicada contorna NAT do cliente (ele conecta ao servidor), mas host/P2P fica **[NV]**.
- **Regras do jogo:** Lightyear não altera GDD/`sim`; continua necessário validar comandos no servidor autoritativo e manter determinismo/hash do `sim`.
- **Churn alto (risco real):** tabela de compatibilidade sobe 1 Lightyear por minor de Bevy (0.31→0.20; 0.28–0.30→0.19…) [S2][S3], e guias de migração 0.28/0.29/0.30 trazem breaking changes de API (ex.: `Client` vira marcador unitário, `PredictionManager` vira recurso, `PeerMetadata`/`ServerInputConfig` removidos) [S5]. Pré-1.0: pinar `=0.31.0` e orçar migração a cada bump de Bevy. Agravante: docs.rs reporta falha de build da 0.31.0 (último OK: 0.30.1) [S3] — não bloqueia crates.io, mas é sinal de maturidade; dependência `aeronet_io 0.22.0-rc.1` também é pré-release [S4].

## Fontes

- [S1] crates.io — *lightyear* (versão 0.31.0, 2026-10-21; MSRV 1.97.1): https://crates.io/crates/lightyear
- [S2] GitHub cBournhonesque/lightyear — *README* (Getting started Bevy 0.20/Rust 1.97.1; tabela de compatibilidade; features/transportes): https://github.com/cBournhonesque/lightyear
- [S3] docs.rs — *lightyear 0.31.0* (deps Bevy 0.20; "docs.rs failed to build lightyear-0.31.0"): https://docs.rs/crate/lightyear/0.31.0
- [S4] docs.rs — *lightyear 0.31.0 Cargo.toml* (`rust-version=1.97.1`, `bevy_* 0.20`, `aeronet_io 0.22.0-rc.1`): https://docs.rs/crate/lightyear/latest/source/Cargo.toml
- [S5] GitHub Releases — *lightyear* (notas/migração 0.28.0, 0.29.0, 0.30.0): https://github.com/cBournhonesque/lightyear/releases
- [S6] Lightyear Book — *Connection* (Netcode/Steam/Local; token seguro é do integrador): https://cbournhonesque.github.io/lightyear/book/concepts/connection/title.html
- [S7] Lightyear Book — *Building the client and server* (entidades Link/Client/Server, UdpIo+Netcode, Start/Connect): https://cbournhonesque.github.io/lightyear/book/tutorial/build_client_server.html
- [S8] Lightyear Book — *Prediction* (Predicted, ConfirmedHistory, rollback): https://cbournhonesque.github.io/lightyear/book/concepts/advanced_replication/prediction.html
- [S9] Lightyear Book — *Interpolation* (InterpolationTarget, lerp): https://cbournhonesque.github.io/lightyear/book/concepts/advanced_replication/interpolation.html
- [S10] GitHub — *examples/README* (`simple_setup`, `simple_box`, servidor headless): https://github.com/cBournhonesque/lightyear/tree/main/examples
- [S11] GitHub — *examples/auth/README* e *examples/lobby/README* (backend de token; lobby como padrão): https://github.com/cBournhonesque/lightyear/tree/main/examples/auth
- [S12] Lightyear Book — *Concepts* (camadas IO/Transport/Messages/Connection/Replication): https://cbournhonesque.github.io/lightyear/book/concepts/title.html
- [S13] docs.rs — *lightyear lib.rs* (`ClientPlugins`/`ServerPlugins`, subcrates, protocolo): https://docs.rs/crate/lightyear/latest/source/src/lib.rs

## Lacunas [NV]

- **[NV]** Spike local não executado: compilar `simple_setup`/`simple_box` com a toolchain 1.99.1 e o gate do repo (`forbid(unsafe_code)`, clippy pedantic, semanic/async do integrador) — compatibilidade de API entre crates não provada por estas fontes.
- **[NV]** Rota `sim`→Lightyear (mensagens vs replicação só-de-inputs vs port ECS) e custo de CPU/banda para 10 peers a 30 Hz: nenhuma fonte primária lida mede isso.
- **[NV]** Ausência de lobby/matchmaking/contas/NAT: inferida do escopo documentado/layout de crates, não de declaração negativa explícita.
- **[NV]** Release 0.31.0 sem notas de migração publicadas na tag lida (página só traz "Lightyear 0.31.0") [S5]; causa da falha docs.rs [S3] não investigada.
- **[NV]** Nomes de API citados do book/`latest` (ex.: `Client`/`Server`, `Predicted`) podem divergir da API da 0.31.0 pinada — conferir na versão fixada antes de qualquer adoção (mesma ressalva de `Authentication::Manual` na nota de segurança).
