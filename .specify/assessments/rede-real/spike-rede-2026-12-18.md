# Spike de rede — 2026-12-18

- **Autorização**: SWE respondeu NC-3a (**só loopback**) e NC-3b (**spike A1×B1 primeiro**) nesta data.
- **Código**: `tools/spike-rede/` (crate standalone, fora do workspace do produto).
- **Venue**: sessão interativa local; sem hosting, sem porta pública, sem deploy.

## B1 — `UdpSocket` loopback com dois peers

```text
$ cargo run --quiet -- b1
b1 ok: 64 snapshots em loopback, ordem e conteúdo conferidos
```

`[EV]`: dois sockets em `127.0.0.1` (efêmero), 64 snapshots `u32` numerados enviados e recebidos em ordem, com endereço de origem e conteúdo conferidos. Sem relógio e sem aleatoriedade. Custo: segundos, std-only.

## A1 — `lightyear` 0.31 executável em loopback

```text
$ cargo run --quiet --features a1 -- a1
servidor: mensagens=2 bytes=128
cliente 1: hash_servidor=Some("4a791a69…") confere=true bytes_enviados=64
cliente 0: hash_servidor=Some("4a791a69…") confere=true bytes_enviados=64
a1 ok: 2 clientes Lightyear em loopback confirmaram o hash do servidor
```

`[EV]`: um `App` servidor Lightyear (`ServerPlugins` + `UdpEndpoint` em porta efêmera (`127.0.0.1:0`, endereço lido após o bind e publicado às clientes)) e dois `App`s clientes (`ClientPlugins` + `UdpIo`) trocam o hash canônico de `Mundo::new()` pela camada de link UDP em loopback. Cada cliente envia 64 bytes; o servidor recebe 2 mensagens (128 bytes), compara com o próprio `hash_estado()` e responde `ok:<hash>`; os dois clientes confirmam `confere=true`. Sem hosting e sem porta pública.

Custo observado: build incremental ~2 min (Lightyear + Bevy); a troca efetiva leva ~1 s dentro do teto de 15 s. Banda: 64 bytes por cliente (um envio único após a conexão); o servidor recebeu 128 bytes no total. `[EV]` também: `lightyear 0.31.0` (com as features usadas) resolve e compila com `bevy_ecs 0.20.1` e Rust 1.99.1.

Tentativa anterior com `default-features = false` (reprodução: trocar a dependência em
`tools/spike-rede/Cargo.toml` por `lightyear = { version = "=0.31.0", optional = true, default-features = false }`
e rodar `cargo run --features a1 -- a1`):

```text
error[E0432]: unresolved import `bevy_ecs::system::ParallelCommands`
 --> lightyear_messages-0.31.0/src/plugin.rs:7:14
...
error: could not compile `lightyear_messages` (lib) due to 12 previous errors
```

`[EV]`: com `default-features = false` e **nenhuma** feature, `lightyear_messages` não compila; com `std,client,server,udp,raw_connection` explícitas (a configuração atual de `tools/spike-rede/Cargo.toml`) compila e roda. Ou seja: desligar os defaults exige reenumerar as features usadas; os defaults (replication/prediction/interpolation) não são obrigatórios.

## O que o spike NÃO provou `[NV]`

- Camada de mensagens/replicação do Lightyear: o spike usou o link cru (`Link.send`/`Link.recv`); o `MessageSender` não drenou no protótipo (bloqueio registrado, não investigado até o fim).
- Integração com o `sim` além do hash inicial: replicação de snapshot por tick, sessão/token, revalidação autoritativa.
- Custo de quadro e banda de qualquer uma das vias em partida real.
- LAN, NAT, hosting público, contas ou deploy (fora da autorização).

## Leitura para o decide

- B1 está provado no nível mais fino (troca de datagramas ordenada em loopback).
- A1 está provado no nível de link: servidor + 2 clientes sobre UDP real em loopback, com o hash do `sim` conferido nos dois sentidos.
- A camada de mensagens/replicação do Lightyear permanece `[NV]`; a escolha A×B tem agora evidência de transporte, não de replicação.
