#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

//! Spike de rede do assess `rede-real` (2026-12-18).
//!
//! B1: troca de snapshots por `UdpSocket` em loopback com dois peers.
//! A1: compilação do `lightyear` 0.31 sob a toolchain do alvo (feature `a1`).

fn main() {
    let modo = std::env::args().nth(1).unwrap_or_default();
    match modo.as_str() {
        "b1" => b1(),
        #[cfg(feature = "a1")]
        "a1" => a1(),
        outro => {
            eprintln!("uso: spike-rede b1{}", if cfg!(feature = "a1") { " | a1" } else { "" });
            let _ = outro;
            std::process::exit(2);
        }
    }
}

/// B1: dois peers em loopback trocam 64 snapshots numerados; o receptor
/// confere ordem e conteúdo. Determinístico, sem relógio.
fn b1() {
    use std::net::UdpSocket;
    let receptor = UdpSocket::bind("127.0.0.1:0").expect("bind receptor");
    let endereco = receptor.local_addr().expect("endereco");
    let emissor = UdpSocket::bind("127.0.0.1:0").expect("bind emissor");
    emissor.connect(endereco).expect("connect");
    let mut buf = [0u8; 64];
    for tick in 0..64u32 {
        emissor
            .send(&tick.to_le_bytes())
            .expect("envio do snapshot");
        let (n, origem) = receptor.recv_from(&mut buf).expect("recebe snapshot");
        assert_eq!(origem, emissor.local_addr().expect("addr emissor"));
        assert_eq!(n, 4);
        assert_eq!(u32::from_le_bytes(buf[..4].try_into().expect("4 bytes")), tick);
    }
    println!("b1 ok: 64 snapshots em loopback, ordem e conteúdo conferidos");
}

/// A1: smoke de compilação do lightyear sob a toolchain do alvo.
#[cfg(feature = "a1")]
fn a1() {
    println!("a1 ok: lightyear =0.31.0 compilado (dependência, features padrão)");
}
