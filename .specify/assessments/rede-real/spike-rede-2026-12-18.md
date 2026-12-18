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

## A1 — `lightyear` 0.31 sob a toolchain do alvo

```text
$ cargo run --features a1 -- a1     # lightyear =0.31.0, features padrão
    Finished `dev` profile [unoptimized] target(s) in 2m 12s
a1 ok: lightyear =0.31.0 compilado (dependência, features padrão)
```

`[EV]`: `lightyear 0.31.0` (features padrão) resolve e compila com `bevy_ecs 0.20.1` e Rust 1.99.1. Custo: ~2 min de build após o cache.

Tentativa anterior com `default-features = false` (reprodução: trocar a dependência em
`tools/spike-rede/Cargo.toml` por `lightyear = { version = "=0.31.0", optional = true, default-features = false }`
e rodar `cargo run --features a1 -- a1`):

```text
error[E0432]: unresolved import `bevy_ecs::system::ParallelCommands`
 --> lightyear_messages-0.31.0/src/plugin.rs:7:14
...
error: could not compile `lightyear_messages` (lib) due to 12 previous errors
```

`[EV]`: as features padrão do Lightyear são **obrigatórias** com Bevy 0.20.1; desligá-las quebra `lightyear_messages`. Isso restringe a configuração de dependência de qualquer integração futura.

## O que o spike NÃO provou `[NV]`

- Exemplo headless executável de servidor + 2 clientes Lightyear em loopback (só a dependência compilou).
- Integração com o `sim`: replicação de snapshot, conferência de hash entre peers, sessão/token, revalidação.
- Custo de quadro e banda de qualquer uma das vias em partida real.
- LAN, NAT, hosting público, contas ou deploy (fora da autorização).

## Leitura para o decide

- B1 está provado no nível mais fino (troca de datagramas ordenada em loopback).
- A1 está provado no nível de dependência (compila), não no nível de exemplo executável.
- A escolha A×B segue sem evidência decisiva de custo/banda; o próximo experimento é o exemplo headless A1 com 2 peers.
