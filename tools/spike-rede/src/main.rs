//! Spike de rede do assess `rede-real` (2026-12-18).
//!
//! B1: troca de snapshots por `UdpSocket` em loopback com dois peers.
//! A1: servidor Lightyear + 2 clientes em loopback trocando o hash canônico
//! do `sim` por cima do transporte UDP (camada link, sem replicação).

#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

fn main() {
    let modo = std::env::args().nth(1).unwrap_or_default();
    match modo.as_str() {
        "b1" => b1(),
        #[cfg(feature = "a1")]
        "a1" => a1(),
        outro => {
            eprintln!("uso: spike-rede b1 | a1 (a1 exige --features a1)");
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
        assert_eq!(
            u32::from_le_bytes(buf[..4].try_into().expect("4 bytes")),
            tick
        );
    }
    println!("b1 ok: 64 snapshots em loopback, ordem e conteúdo conferidos");
}

/// A1: servidor Lightyear e dois clientes em loopback; cada cliente envia o
/// hash do `sim` pela camada de transporte e o servidor responde com o hash
/// dele após comparar.
#[cfg(feature = "a1")]
#[expect(
    clippy::too_many_lines,
    reason = "spike: servidor + 2 clientes num único exemplo executável"
)]
fn a1() {
    use bevy::prelude::*;
    use insurgencia_sim::Mundo;
    use lightyear::prelude::client::{ClientPlugins, *};
    use lightyear::prelude::endpoint::*;
    use lightyear::prelude::server::{ServerPlugins, *};
    use lightyear::prelude::*;
    use std::net::SocketAddr;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::sync::Arc;
    use std::thread;
    use std::time::{Duration, Instant};

    const TICK: Duration = Duration::from_millis(16);

    /// Estado do cliente para o spike.
    #[derive(Resource, Default)]
    struct Estado {
        hash_local: String,
        hash_servidor: Option<String>,
        enviado: bool,
        bytes_enviados: u64,
    }

    /// Contadores de custo do servidor.
    #[derive(Resource, Default)]
    struct Recebido {
        mensagens: u64,
        bytes: u64,
    }

    /// Cliente: envia o hash local periodicamente e lê a resposta do servidor.
    fn cliente_hash(mut links: Query<&mut Link, With<Linked>>, mut estado: ResMut<Estado>) {
        if !estado.enviado {
            for mut link in links.iter_mut() {
                let bytes = estado.hash_local.clone().into_bytes();
                estado.bytes_enviados += bytes.len() as u64;
                link.send.push(bytes.into());
                estado.enviado = true;
            }
        }
        for mut link in links.iter_mut() {
            for payload in link.recv.drain() {
                let texto = String::from_utf8_lossy(&payload).to_string();
                if let Some(hash) = texto.strip_prefix("ok:") {
                    estado.hash_servidor = Some(hash.to_string());
                }
            }
        }
    }

    /// Servidor: compara o hash recebido com o do `sim` local e responde.
    fn servidor_hash(
        mut links: Query<&mut Link, With<ClientOf>>,
        mut mundo: Local<Option<Mundo>>,
        mut recebido: ResMut<Recebido>,
    ) {
        let local = mundo.get_or_insert_with(Mundo::new).hash_estado();
        for mut link in links.iter_mut() {
            let recebidos: Vec<Vec<u8>> = link.recv.drain().map(|p| p.to_vec()).collect();
            for bytes in recebidos {
                recebido.mensagens += 1;
                recebido.bytes += bytes.len() as u64;
                let texto = String::from_utf8_lossy(&bytes).to_string();
                let resposta = if texto == local {
                    format!("ok:{local}")
                } else {
                    format!("erro:{local}")
                };
                link.send.push(resposta.into_bytes().into());
            }
        }
    }

    fn app_base() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy_state::app::StatesPlugin));
        app
    }

    let parar = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel::<String>();
    let (endereco_tx, endereco_rx) = mpsc::channel::<SocketAddr>();

    // Servidor.
    let parar_srv = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let mut app = app_base();
        app.add_plugins(ServerPlugins {
            tick_duration: TICK,
        });
        let entidade = app
            .world_mut()
            .spawn((
                RawServer,
                UdpEndpoint::default(),
                LocalAddr("127.0.0.1:0".parse().expect("addr do servidor")),
            ))
            .id();
        app.world_mut().trigger(LinkStart { entity: entidade });
        let endereco = app
            .world()
            .get::<LocalAddr>(entidade)
            .map(|addr| addr.0)
            .expect("endereço ligado do servidor");
        let _ = endereco_tx.send(endereco);
        app.init_resource::<Recebido>();
        app.add_systems(Update, servidor_hash);
        let inicio = Instant::now();
        while !parar_srv.load(Ordering::Relaxed) && inicio.elapsed() < Duration::from_secs(15) {
            app.update();
            thread::sleep(Duration::from_millis(2));
        }
        let recebido = app.world().resource::<Recebido>();
        println!(
            "servidor: mensagens={} bytes={}",
            recebido.mensagens, recebido.bytes
        );
    });

    let endereco = endereco_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("servidor ligado");

    // Dois clientes.
    let hash_local = Mundo::new().hash_estado();
    let mut clientes = Vec::new();
    for id in 0..2u32 {
        let parar_cli = Arc::clone(&parar);
        let tx = tx.clone();
        let hash_local = hash_local.clone();
        clientes.push(thread::spawn(move || {
            let mut app = app_base();
            app.add_plugins(ClientPlugins {
                tick_duration: TICK,
            });
            app.insert_resource(Estado {
                hash_local,
                ..Estado::default()
            });
            let entidade = app
                .world_mut()
                .spawn((
                    RawClient,
                    UdpIo::default(),
                    LocalAddr("127.0.0.1:0".parse().expect("addr local")),
                    PeerAddr(endereco),
                ))
                .id();
            app.world_mut().trigger(LinkStart { entity: entidade });
            app.add_systems(Update, cliente_hash);
            let inicio = Instant::now();
            loop {
                app.update();
                let pronto = {
                    let estado = app.world().resource::<Estado>();
                    estado.hash_servidor.is_some()
                };
                if pronto
                    || parar_cli.load(Ordering::Relaxed)
                    || inicio.elapsed() > Duration::from_secs(15)
                {
                    break;
                }
                thread::sleep(Duration::from_millis(2));
            }
            let estado = app.world().resource::<Estado>();
            let confere = estado.hash_servidor.as_deref() == Some(estado.hash_local.as_str());
            let _ = tx.send(format!(
                "cliente {id}: hash_servidor={:?} confere={confere} bytes_enviados={}",
                estado.hash_servidor, estado.bytes_enviados
            ));
        }));
    }

    // Espera os dois clientes (com teto) e encerra o servidor.
    let mut resultados = Vec::new();
    for _ in 0..2 {
        match rx.recv_timeout(Duration::from_secs(18)) {
            Ok(linha) => resultados.push(linha),
            Err(erro) => {
                resultados.push(format!("timeout: {erro}"));
                break;
            }
        }
    }
    parar.store(true, Ordering::Relaxed);
    servidor.join().expect("thread do servidor");
    for cliente in clientes {
        cliente.join().expect("thread do cliente");
    }
    for linha in &resultados {
        println!("{linha}");
    }
    let ok = resultados
        .iter()
        .filter(|l| l.contains("confere=true"))
        .count();
    assert_eq!(ok, 2, "os dois clientes devem confirmar o hash do servidor");
    println!("a1 ok: 2 clientes Lightyear em loopback confirmaram o hash do servidor");
}
