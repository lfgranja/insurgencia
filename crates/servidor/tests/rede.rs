#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

//! Integração da fatia mínima de rede autoritativa em loopback (spec 100).

use std::thread;
use std::time::Duration;

use insurgencia_servidor::rede::{ClienteRede, PassoRoteiro, ResultadoCliente, ServidorRede};

/// Ticks replicados em cada partida de teste.
const TICKS: i64 = 60;

/// Roda o servidor até encerrar, com teto de passos.
fn rodar_servidor(servidor: &mut ServidorRede) {
    let mut passos = 0;
    while servidor.passo() {
        passos += 1;
        // Partidas de milhares de ticks a 30 Hz: 1M passos de 1 ms = ~17 min,
        // ainda uma trava real contra servidor que nao encerra.
        assert!(passos < 1_000_000, "servidor nao encerrou");
        thread::sleep(Duration::from_millis(1));
    }
}

/// Sobe um cliente em thread e devolve o resultado.
fn cliente_em_thread(
    servidor: std::net::SocketAddr,
    forjado: bool,
) -> thread::JoinHandle<ResultadoCliente> {
    thread::spawn(move || {
        let mut cliente = ClienteRede::novo(servidor, TICKS, forjado).expect("cliente em loopback");
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    })
}

/// Cliente loopback que apresenta `hash_modulo` na `Ola` (spec 142).
fn cliente_com_hash_em_thread(
    servidor: std::net::SocketAddr,
    hash_modulo: Option<&str>,
) -> thread::JoinHandle<ResultadoCliente> {
    let hash = hash_modulo.map(str::to_string);
    thread::spawn(move || {
        let mut cliente = ClienteRede::novo(servidor, TICKS, false).expect("cliente em loopback");
        cliente.definir_hash_modulo(hash);
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    })
}

#[test]
fn handshake_de_modulo_aceita_hash_igual() {
    let (mut servidor, endereco) = ServidorRede::novo(1, TICKS).expect("servidor em loopback");
    servidor.exigir_hash_modulo(Some("hash-do-modulo".to_string()));
    let cliente = cliente_com_hash_em_thread(endereco, Some("hash-do-modulo"));
    rodar_servidor(&mut servidor);
    let resultado = cliente.join().expect("thread do cliente");
    assert!(resultado.convergiu(), "{resultado:?}");
    assert_eq!(resultado.id, 1, "{resultado:?}");
}

#[test]
fn handshake_de_modulo_recusa_hash_divergente_ou_ausente() {
    for hash_cliente in [Some("outro-hash"), None] {
        let (mut servidor, endereco) = ServidorRede::novo(1, TICKS).expect("servidor em loopback");
        servidor.exigir_hash_modulo(Some("hash-esperado".to_string()));
        let cliente = cliente_com_hash_em_thread(endereco, hash_cliente);
        let mut passos = 0;
        while !cliente.is_finished() && passos < 2_000 {
            let _ = servidor.passo();
            passos += 1;
            thread::sleep(Duration::from_millis(1));
        }
        let resultado = cliente.join().expect("thread do cliente");
        assert_eq!(resultado.id, 0, "{resultado:?}");
        assert!(
            resultado.recusas.iter().any(|c| c == "modulo divergente"),
            "{resultado:?}"
        );
        assert_eq!(resultado.ticks, 0, "{resultado:?}");
        assert_eq!(servidor.ticks_enviados(), 0);
    }
}

#[test]
fn espectador_com_hash_de_modulo_dirige_servidor_que_exige() {
    let (mut servidor, endereco) = ServidorRede::novo(1, TICKS).expect("servidor em loopback");
    servidor.exigir_hash_modulo(Some("hash-cliente".to_string()));
    let fila = insurgencia_rede::rede::FilaComandos::nova();
    let espectador = insurgencia_rede::espectador::EspectadorCompartilhado::novo_com_fila_hash(
        endereco,
        TICKS,
        fila,
        Some("hash-cliente".to_string()),
    )
    .expect("espectador em loopback");
    rodar_servidor(&mut servidor);
    let espelho = espectador.aguardar().expect("espelho disponivel");
    assert_eq!(espelho.tick, TICKS);
    assert_eq!(servidor.ticks_enviados(), TICKS);
}

#[test]
fn dois_clientes_convergem_em_loopback() {
    let (mut servidor, endereco) = ServidorRede::novo(2, TICKS).expect("servidor em loopback");
    let clientes = [
        cliente_em_thread(endereco, false),
        cliente_em_thread(endereco, false),
    ];
    rodar_servidor(&mut servidor);
    assert_eq!(servidor.ticks_enviados(), TICKS);
    let resultados: Vec<ResultadoCliente> = clientes
        .into_iter()
        .map(|cliente| cliente.join().expect("thread do cliente"))
        .collect();
    for resultado in &resultados {
        assert!(resultado.convergiu(), "{resultado:?}");
        assert_eq!(resultado.ticks, TICKS, "{resultado:?}");
        // O teste não pode passar se todos os comandos forem descartados.
        assert!(resultado.comandos_aplicados > 0, "{resultado:?}");
        assert!(resultado.deslocamento_maximo > 0.0, "{resultado:?}");
    }
    let mut ids: Vec<u64> = resultados.iter().map(|resultado| resultado.id).collect();
    ids.sort_unstable();
    assert_eq!(ids, vec![1, 2]);
}

#[test]
fn comando_forjado_nao_e_replicado() {
    let (mut servidor, endereco) = ServidorRede::novo(2, TICKS).expect("servidor em loopback");
    let forjado = cliente_em_thread(endereco, true);
    let normal = cliente_em_thread(endereco, false);
    rodar_servidor(&mut servidor);
    let forjado = forjado.join().expect("thread do cliente forjado");
    let normal = normal.join().expect("thread do cliente normal");
    // O comando forjado foi mesmo enviado e recusado pelo servidor.
    assert!(forjado.forjado_enviado, "{forjado:?}");
    assert!(!forjado.recusas.is_empty(), "{forjado:?}");
    assert_eq!(forjado.forjados_replicados, 0, "{forjado:?}");
    assert!(forjado.convergiu(), "{forjado:?}");
    assert_eq!(forjado.ticks, TICKS, "{forjado:?}");
    assert!(normal.convergiu(), "{normal:?}");
    assert_eq!(normal.ticks, TICKS, "{normal:?}");
}

#[test]
fn cliente_recupera_tick_perdido_por_replay() {
    let (mut servidor, endereco) = ServidorRede::novo(2, TICKS).expect("servidor em loopback");
    let com_perda = thread::spawn(move || {
        let mut cliente = ClienteRede::novo_com_descarte(endereco, TICKS, 5).expect("cliente");
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    let normal = cliente_em_thread(endereco, false);
    rodar_servidor(&mut servidor);
    let com_perda = com_perda.join().expect("thread do cliente com perda");
    let normal = normal.join().expect("thread do cliente normal");
    assert!(com_perda.replay_pedidos > 0, "{com_perda:?}");
    assert!(com_perda.convergiu(), "{com_perda:?}");
    assert_eq!(com_perda.ticks, TICKS, "{com_perda:?}");
    assert!(normal.convergiu(), "{normal:?}");
    assert_eq!(normal.ticks, TICKS, "{normal:?}");
}

#[test]
fn duas_partidas_consecutivas_uma_com_cliente_modificado() {
    // Parcela de rede do aceite MVP GDD §16.4: duas partidas consecutivas,
    // a segunda com um cliente modificado. O critério completo do §16.4
    // (ex.: captura de ilha sem pré-condição) segue fora desta fatia.
    // Partida 1: dois clientes normais.
    let (mut servidor, endereco) = ServidorRede::novo(2, TICKS).expect("servidor em loopback");
    let clientes = [
        cliente_em_thread(endereco, false),
        cliente_em_thread(endereco, false),
    ];
    rodar_servidor(&mut servidor);
    for cliente in clientes {
        let resultado = cliente.join().expect("thread do cliente");
        assert!(resultado.convergiu(), "{resultado:?}");
        assert_eq!(resultado.ticks, TICKS, "{resultado:?}");
        assert!(resultado.comandos_aplicados > 0, "{resultado:?}");
    }
    // Partida 2: um cliente modificado envia uma ação inexistente.
    let (mut servidor, endereco) = ServidorRede::novo(2, TICKS).expect("servidor em loopback");
    let modificado = cliente_em_thread(endereco, true);
    let normal = cliente_em_thread(endereco, false);
    rodar_servidor(&mut servidor);
    let modificado = modificado.join().expect("thread do cliente modificado");
    let normal = normal.join().expect("thread do cliente normal");
    assert!(modificado.forjado_enviado, "{modificado:?}");
    let esperada = insurgencia_sim::CodigoRecusa::AcaoDesconhecida.to_string();
    assert!(modificado.recusas.contains(&esperada), "{modificado:?}");
    assert_eq!(modificado.forjados_replicados, 0, "{modificado:?}");
    assert!(modificado.convergiu(), "{modificado:?}");
    assert!(normal.convergiu(), "{normal:?}");
    assert_eq!(normal.ticks, TICKS, "{normal:?}");
    assert!(normal.comandos_aplicados > 0, "{normal:?}");
}

#[test]
fn captura_forjada_recusada_e_ilha_neutra() {
    // Aceite MVP GDD §16.4: cliente modificado pede captura de ilha sem
    // pré-condição; o servidor recusa e nada replica. Limitação registrada:
    // o mundo da fatia de rede é Mundo::new() sem ilhas semeadas, então a
    // neutralidade é estrutural (guarda), não prova de captura possível.
    let (mut servidor, endereco) = ServidorRede::novo(2, TICKS).expect("servidor em loopback");
    let modificado = thread::spawn(move || {
        let mut cliente =
            ClienteRede::novo_com_acao_forjada(endereco, TICKS, "sinalizar_alavanca", None)
                .expect("cliente em loopback");
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    let normal = cliente_em_thread(endereco, false);
    rodar_servidor(&mut servidor);
    let modificado = modificado.join().expect("thread do cliente modificado");
    let normal = normal.join().expect("thread do cliente normal");
    let esperada = insurgencia_sim::CodigoRecusa::AlavancaForaDeAlcance.to_string();
    assert!(modificado.forjado_enviado, "{modificado:?}");
    assert!(modificado.recusas.contains(&esperada), "{modificado:?}");
    assert_eq!(modificado.forjados_replicados, 0, "{modificado:?}");
    assert!(modificado.convergiu(), "{modificado:?}");
    assert!(normal.convergiu(), "{normal:?}");
    assert!(normal.comandos_aplicados > 0, "{normal:?}");
    // Guarda estrutural: este cenário usa o mundo vazio (a semeadura é
    // opt-in; o mundo-semente é exercitado em `mundo_semeado_...`).
    assert!(
        servidor.ilhas_capturadas().is_empty(),
        "{:?}",
        servidor.ilhas_capturadas()
    );
}

#[test]
fn mundo_semeado_captura_forjada_nao_avanca() {
    // Com o mundo-semente do protótipo nas duas pontas, a tentativa forjada
    // de captura acerta a alavanca 2 (fora da ordem esperada): não captura
    // nem avança a sequência, e o espelho converge.
    let (mut servidor, endereco) = ServidorRede::novo(2, TICKS).expect("servidor em loopback");
    servidor.semear();
    let modificado = thread::spawn(move || {
        let mut cliente =
            ClienteRede::novo_com_acao_forjada(endereco, TICKS, "sinalizar_alavanca", None)
                .expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    let normal = thread::spawn(move || {
        let mut cliente = ClienteRede::novo(endereco, TICKS, false).expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    rodar_servidor(&mut servidor);
    let modificado = modificado.join().expect("thread do cliente modificado");
    let normal = normal.join().expect("thread do cliente normal");
    assert!(modificado.forjado_enviado, "{modificado:?}");
    // A tentativa foi processada (replicada), não recusada na fronteira: com
    // ilhas reais o spawn está ao alcance da alavanca 2, fora da ordem.
    assert_eq!(modificado.forjados_replicados, 1, "{modificado:?}");
    assert!(modificado.comandos_aplicados > 0, "{modificado:?}");
    assert!(modificado.convergiu(), "{modificado:?}");
    assert!(normal.convergiu(), "{normal:?}");
    let progresso = servidor.progresso_alavancas();
    assert!(!progresso.is_empty(), "mundo semeado deve ter desafios");
    assert!(progresso.iter().all(|(_, p)| *p == 0), "{progresso:?}");
    assert!(
        servidor.ilhas_capturadas().is_empty(),
        "{:?}",
        servidor.ilhas_capturadas()
    );
}

/// Ticks do aceite de coleta: 4 s, o bastante para um crédito legítimo de 3 s.
const TICKS_ACEITE: i64 = 120;

#[test]
fn ponto_coleta_forjado_recusado_sem_credito() {
    // GDD §16.4: cliente que inventa Materiais sem passar pelo ponto é recusado.
    let (mut servidor, endereco) =
        ServidorRede::novo(2, TICKS_ACEITE).expect("servidor em loopback");
    servidor.semear();
    let ponto = insurgencia_sim::POSICAO_PONTO_COLETA;
    let forjado = thread::spawn(move || {
        let mut cliente = ClienteRede::novo_com_acao_forjada(
            endereco,
            TICKS_ACEITE,
            "coletar_ponto",
            Some(ponto),
        )
        .expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    let normal = thread::spawn(move || {
        let mut cliente =
            ClienteRede::novo(endereco, TICKS_ACEITE, false).expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    rodar_servidor(&mut servidor);
    let forjado = forjado.join().expect("thread do cliente forjado");
    let normal = normal.join().expect("thread do cliente normal");
    let esperada = insurgencia_sim::CodigoRecusa::DestinoInvalido.to_string();
    assert!(forjado.forjado_enviado, "{forjado:?}");
    assert!(forjado.recusas.contains(&esperada), "{forjado:?}");
    assert_eq!(forjado.forjados_replicados, 0, "{forjado:?}");
    assert!(forjado.convergiu(), "{forjado:?}");
    assert!(normal.convergiu(), "{normal:?}");
    for peer in [forjado.id, normal.id] {
        assert_eq!(
            servidor.materiais(peer),
            0,
            "peer {peer} nao pode receber credito"
        );
    }
}

/// Ticks do teste de coleta legitima: cobre rota, coleta e dois ciclos de credito.
const TICKS_ROTA: i64 = 330;

#[test]
fn coleta_legitima_por_roteiro_credita_materiais() {
    // Rota de 6 waypoints (<= 1,0 m cada) ate o ponto em (-4, 4), coleta
    // legitima e credito de Materiais ao coletor (GDD §16.4).
    let (mut servidor, endereco) = ServidorRede::novo(2, TICKS_ROTA).expect("servidor em loopback");
    servidor.semear();
    let waypoints = [
        (-0.7, 0.7),
        (-1.4, 1.4),
        (-2.1, 2.1),
        (-2.8, 2.8),
        (-3.5, 3.5),
        (-4.0, 4.0),
    ];
    let mut roteiro = Vec::new();
    let mut tick = 5;
    for destino in &waypoints {
        roteiro.push(PassoRoteiro {
            tick,
            acao: "mover".to_string(),
            destino: Some(*destino),
        });
        tick += 10;
    }
    roteiro.push(PassoRoteiro {
        tick: tick + 15,
        acao: "coletar_ponto".to_string(),
        destino: Some(insurgencia_sim::POSICAO_PONTO_COLETA),
    });
    let coletor = thread::spawn(move || {
        let mut cliente = ClienteRede::novo_com_roteiro(endereco, TICKS_ROTA, roteiro)
            .expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    let outro = thread::spawn(move || {
        let mut cliente =
            ClienteRede::novo(endereco, TICKS_ROTA, false).expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    rodar_servidor(&mut servidor);
    let coletor = coletor.join().expect("thread do coletor");
    let outro = outro.join().expect("thread do outro cliente");
    assert!(coletor.convergiu(), "{coletor:?}");
    assert!(outro.convergiu(), "{outro:?}");
    assert_ne!(outro.id, 0, "{outro:?}");
    // A rota chegou ao destino planejado: se os passos fossem enviados fora do
    // tick, a validacao de 1,0 m recusaria waypoints e o fim nao seria este.
    assert!(
        (coletor.posicao_final.0 + 4.0).abs() < 1e-6
            && (coletor.posicao_final.1 - 4.0).abs() < 1e-6,
        "{coletor:?}"
    );
    // Dois ciclos de 3 s provam o credito sustentado, nao um unico credito.
    assert!(
        servidor.materiais(coletor.id) >= 10,
        "coletor sem credito: {}",
        servidor.materiais(coletor.id)
    );
    assert_eq!(servidor.materiais(outro.id), 0, "{outro:?}");
}

/// Ticks do teste de captura da Ilha Topo: rota de 7 waypoints e 3 sinais.
const TICKS_TOPO: i64 = 150;

/// Atalho para um passo de roteiro.
fn passo(tick: i64, acao: &str, destino: Option<(f64, f64)>) -> PassoRoteiro {
    PassoRoteiro {
        tick,
        acao: acao.to_string(),
        destino,
    }
}

#[test]
fn captura_legitima_da_ilha_topo_pela_rede() {
    // GDD §16.4: a sequencia correta das tres alavancas captura a ilha no servidor.
    let (mut servidor, endereco) = ServidorRede::novo(2, TICKS_TOPO).expect("servidor em loopback");
    servidor.semear();
    let roteiro = vec![
        passo(5, "mover", Some((-0.5, -0.67))),
        passo(15, "mover", Some((-1.0, -1.33))),
        passo(25, "mover", Some((-1.5, -2.0))),
        passo(40, "sinalizar_alavanca", None),
        passo(50, "mover", Some((-0.75, -1.5))),
        passo(60, "mover", Some((0.0, -1.0))),
        passo(75, "sinalizar_alavanca", None),
        passo(85, "mover", Some((0.75, -1.5))),
        passo(95, "mover", Some((1.5, -2.0))),
        passo(110, "sinalizar_alavanca", None),
    ];
    let ativador = thread::spawn(move || {
        let mut cliente = ClienteRede::novo_com_roteiro(endereco, TICKS_TOPO, roteiro)
            .expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    let outro = thread::spawn(move || {
        let mut cliente =
            ClienteRede::novo(endereco, TICKS_TOPO, false).expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    rodar_servidor(&mut servidor);
    let ativador = ativador.join().expect("thread do ativador");
    let outro = outro.join().expect("thread do outro cliente");
    assert!(ativador.convergiu(), "{ativador:?}");
    assert!(outro.convergiu(), "{outro:?}");
    assert!(
        servidor.ilhas_capturadas().contains(&1),
        "{:?}",
        servidor.ilhas_capturadas()
    );
    assert!(
        servidor.progresso_alavancas().contains(&(1, 3)),
        "{:?}",
        servidor.progresso_alavancas()
    );
}

#[test]
fn dois_peers_distintos_iniciam_sincronia() {
    // GDD §16.4 (Ilha Meio): no MVP, dois jogadores distintos em 5 s iniciam.
    let (mut servidor, endereco) = ServidorRede::novo(2, TICKS).expect("servidor em loopback");
    let clientes: Vec<_> = (0..2)
        .map(|_| {
            thread::spawn(move || {
                let roteiro = vec![passo(5, "sinalizar_sincronia", None)];
                let mut cliente = ClienteRede::novo_com_roteiro(endereco, TICKS, roteiro)
                    .expect("cliente em loopback");
                loop {
                    if let Some(resultado) = cliente.passo() {
                        return resultado;
                    }
                    thread::sleep(Duration::from_millis(1));
                }
            })
        })
        .collect();
    rodar_servidor(&mut servidor);
    for cliente in clientes {
        let resultado = cliente.join().expect("thread do cliente");
        assert!(resultado.convergiu(), "{resultado:?}");
    }
    assert_eq!(servidor.sincronias_iniciadas(), 1);
}

#[test]
fn terceiro_peer_nao_inicia_segunda_sincronia() {
    // Depois do desafio iniciado pelos dois primeiros, o terceiro sinal só abre
    // uma janela nova sozinho (não há segundo desafio).
    let (mut servidor, endereco) = ServidorRede::novo(3, TICKS).expect("servidor em loopback");
    let roteiros = [
        vec![passo(5, "sinalizar_sincronia", None)],
        vec![passo(5, "sinalizar_sincronia", None)],
        vec![passo(10, "sinalizar_sincronia", None)],
    ];
    let clientes: Vec<_> = roteiros
        .into_iter()
        .map(|roteiro| {
            thread::spawn(move || {
                let mut cliente = ClienteRede::novo_com_roteiro(endereco, TICKS, roteiro)
                    .expect("cliente em loopback");
                loop {
                    if let Some(resultado) = cliente.passo() {
                        return resultado;
                    }
                    thread::sleep(Duration::from_millis(1));
                }
            })
        })
        .collect();
    rodar_servidor(&mut servidor);
    for cliente in clientes {
        let resultado = cliente.join().expect("thread do cliente");
        assert!(resultado.convergiu(), "{resultado:?}");
    }
    assert_eq!(servidor.sincronias_iniciadas(), 1);
}

#[test]
fn um_unico_peer_nao_inicia_sincronia() {
    // GDD §16.4: um único jogador não captura a Ilha Meio, mesmo repetindo.
    let (mut servidor, endereco) = ServidorRede::novo(1, TICKS).expect("servidor em loopback");
    let roteiro = vec![
        passo(5, "sinalizar_sincronia", None),
        passo(15, "sinalizar_sincronia", None),
        passo(25, "sinalizar_sincronia", None),
    ];
    let cliente = thread::spawn(move || {
        let mut cliente =
            ClienteRede::novo_com_roteiro(endereco, TICKS, roteiro).expect("cliente em loopback");
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    rodar_servidor(&mut servidor);
    let resultado = cliente.join().expect("thread do cliente");
    assert!(resultado.convergiu(), "{resultado:?}");
    assert_eq!(servidor.sincronias_iniciadas(), 0);
}

/// Ticks do teste de entrada pingada: orcamento de ~10,7 s (sinais, memoria e gas).
const TICKS_GAS: i64 = 320;

#[test]
fn entrada_pingada_aplica_gas_na_rede() {
    // GDD §16.4: entrada fora da janela de 5 s nao captura e a proxima
    // sinalizacao aplica gas lacrimogeneo (8/s, expulsao apos 3 s).
    let (mut servidor, endereco) = ServidorRede::novo(2, TICKS_GAS).expect("servidor em loopback");
    let roteiros = [
        vec![passo(5, "sinalizar_sincronia", None)],
        vec![passo(200, "sinalizar_sincronia", None)],
    ];
    let clientes: Vec<_> = roteiros
        .into_iter()
        .map(|roteiro| {
            thread::spawn(move || {
                let mut cliente = ClienteRede::novo_com_roteiro(endereco, TICKS_GAS, roteiro)
                    .expect("cliente em loopback");
                loop {
                    if let Some(resultado) = cliente.passo() {
                        return resultado;
                    }
                    thread::sleep(Duration::from_millis(1));
                }
            })
        })
        .collect();
    rodar_servidor(&mut servidor);
    let mut ids = Vec::new();
    for cliente in clientes {
        let resultado = cliente.join().expect("thread do cliente");
        assert!(resultado.convergiu(), "{resultado:?}");
        ids.push(resultado.id);
    }
    assert_eq!(
        servidor.sincronias_iniciadas(),
        0,
        "entrada pingada nao captura"
    );
    for peer in ids {
        assert!(servidor.vida(peer) > 0, "peer {peer} ausente");
        assert!(
            servidor.vida(peer) < insurgencia_sim::VIDA_MAXIMA,
            "peer {peer} sem gas: {}",
            servidor.vida(peer)
        );
    }
}

/// Ticks do teste de esgotamento: 3 ciclos + tentativa recusada na recarga.
const TICKS_ESGOTA: i64 = 520;

#[test]
fn ponto_esgota_e_recusa_durante_recarga() {
    // GDD §16.4: o ponto esgota apos 3 ciclos; a duracao exata da recarga e
    // provada em `crates/sim/tests/simulacao.rs`. Aqui a rede prova o estoque
    // esgotado e a recusa da coleta enquanto recarrega.
    let (mut servidor, endereco) =
        ServidorRede::novo(2, TICKS_ESGOTA).expect("servidor em loopback");
    servidor.semear();
    let waypoints = [
        (-0.7, 0.7),
        (-1.4, 1.4),
        (-2.1, 2.1),
        (-2.8, 2.8),
        (-3.5, 3.5),
        (-4.0, 4.0),
    ];
    let mut roteiro = Vec::new();
    let mut tick = 5;
    for destino in &waypoints {
        roteiro.push(passo(tick, "mover", Some(*destino)));
        tick += 10;
    }
    roteiro.push(passo(
        tick + 15,
        "coletar_ponto",
        Some(insurgencia_sim::POSICAO_PONTO_COLETA),
    ));
    roteiro.push(passo(
        450,
        "coletar_ponto",
        Some(insurgencia_sim::POSICAO_PONTO_COLETA),
    ));
    let coletor = thread::spawn(move || {
        let mut cliente = ClienteRede::novo_com_roteiro(endereco, TICKS_ESGOTA, roteiro)
            .expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    let outro = thread::spawn(move || {
        let mut cliente =
            ClienteRede::novo(endereco, TICKS_ESGOTA, false).expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    rodar_servidor(&mut servidor);
    let coletor = coletor.join().expect("thread do coletor");
    let outro = outro.join().expect("thread do outro cliente");
    assert!(coletor.convergiu(), "{coletor:?}");
    assert!(outro.convergiu(), "{outro:?}");
    // A tentativa na recarga foi de fato processada e recusada.
    assert!(
        coletor
            .recusas
            .contains(&insurgencia_sim::CodigoRecusa::PontoDeColetaEsgotado.to_string()),
        "{coletor:?}"
    );
    let estoque = insurgencia_sim::MATERIAIS_POR_CICLO_PONTO
        * i64::from(insurgencia_sim::CICLOS_ESTOQUE_PONTO);
    assert_eq!(
        servidor.materiais(coletor.id),
        estoque,
        "3 ciclos, sem 4o credito"
    );
    let (ciclos, recarga) = servidor.ponto_coleta(1).expect("ponto 1 existe");
    assert_eq!(ciclos, 0, "estoque esgotado");
    assert!(recarga > 0, "recarga em andamento: {recarga}");
    assert_eq!(servidor.materiais(outro.id), 0, "{outro:?}");
}

/// Ticks do teste de recarga completa: 3 ciclos + recarga + 4o ciclo.
const TICKS_RECARGA_COMPLETA: i64 = 1300;

#[test]
fn recarga_completa_permite_quarto_ciclo() {
    // GDD §16.4: 3 ciclos esgotam o ponto, a recarga de 20 s o repõe e um novo
    // ciclo credita de novo. O limite de passos derivado do alvo é o que deixa
    // a partida longa completar no espelho.
    let (mut servidor, endereco) =
        ServidorRede::novo(2, TICKS_RECARGA_COMPLETA).expect("servidor em loopback");
    servidor.semear();
    let waypoints = [
        (-0.7, 0.7),
        (-1.4, 1.4),
        (-2.1, 2.1),
        (-2.8, 2.8),
        (-3.5, 3.5),
        (-4.0, 4.0),
    ];
    let mut roteiro = Vec::new();
    let mut tick = 5;
    for destino in &waypoints {
        roteiro.push(passo(tick, "mover", Some(*destino)));
        tick += 10;
    }
    roteiro.push(passo(
        tick + 15,
        "coletar_ponto",
        Some(insurgencia_sim::POSICAO_PONTO_COLETA),
    ));
    roteiro.push(passo(
        1000,
        "coletar_ponto",
        Some(insurgencia_sim::POSICAO_PONTO_COLETA),
    ));
    let coletor = thread::spawn(move || {
        let mut cliente = ClienteRede::novo_com_roteiro(endereco, TICKS_RECARGA_COMPLETA, roteiro)
            .expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    let outro = thread::spawn(move || {
        let mut cliente = ClienteRede::novo(endereco, TICKS_RECARGA_COMPLETA, false)
            .expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    rodar_servidor(&mut servidor);
    let coletor = coletor.join().expect("thread do coletor");
    let outro = outro.join().expect("thread do outro cliente");
    assert!(coletor.convergiu(), "{coletor:?}");
    assert!(outro.convergiu(), "{outro:?}");
    assert!(
        servidor.materiais(coletor.id) >= 20,
        "sem 4o ciclo: {}",
        servidor.materiais(coletor.id)
    );
    assert_eq!(servidor.materiais(outro.id), 0, "{outro:?}");
}

/// Ticks do teste do No: nivel 3 (~1800) + canalizacao de 20 s + folga.
const TICKS_NO: i64 = 2600;

#[test]
fn conversao_de_no_apos_nivel_na_rede() {
    // GDD §6.2/§16.4: so Propaganda canalizada de 20 s converte um No;
    // cada No convertido remove 30 de Resistencia Ideologica. O nivel 3
    // (exigido por propaganda_no) vem do tempo de partida, viabilizado
    // pelo limite de passos derivado (112).
    let (mut servidor, endereco) = ServidorRede::novo(2, TICKS_NO).expect("servidor em loopback");
    servidor.semear();
    let roteiro = vec![
        passo(5, "mover", Some((0.5, 0.0))),
        passo(1810, "propaganda_no", Some((0.5, 0.0))),
    ];
    let canalizador = thread::spawn(move || {
        let mut cliente = ClienteRede::novo_com_roteiro(endereco, TICKS_NO, roteiro)
            .expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    let outro = thread::spawn(move || {
        let mut cliente =
            ClienteRede::novo(endereco, TICKS_NO, false).expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    rodar_servidor(&mut servidor);
    let canalizador = canalizador.join().expect("thread do canalizador");
    let outro = outro.join().expect("thread do outro cliente");
    assert!(canalizador.divergiu.is_none(), "{canalizador:?}");
    assert!(outro.divergiu.is_none(), "{outro:?}");
    assert_eq!(
        servidor.resistencia_ideologica(),
        insurgencia_sim::RESISTENCIA_INICIAL - 30,
        "um No convertido remove 30: {:?}",
        servidor.nos_estado()
    );
    assert!(
        servidor
            .nos_estado()
            .iter()
            .any(|(id, _, convertido)| *id == 1 && *convertido),
        "{:?}",
        servidor.nos_estado()
    );
}

#[test]
fn espectador_espelha_sem_enviar_comandos() {
    // Fase 2: o cliente jogável precisa de um modo somente-recepção.
    let (mut servidor, endereco) = ServidorRede::novo(1, TICKS).expect("servidor em loopback");
    let espectador = thread::spawn(move || {
        let mut cliente =
            ClienteRede::novo_espectador(endereco, TICKS).expect("cliente em loopback");
        loop {
            if let Some(resultado) = cliente.passo() {
                return (resultado, cliente.mundo().tick);
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    rodar_servidor(&mut servidor);
    let (resultado, ticks) = espectador.join().expect("thread do espectador");
    assert!(resultado.convergiu(), "{resultado:?}");
    assert_ne!(resultado.id, 0, "{resultado:?}");
    assert_eq!(
        resultado.comandos_aplicados, 0,
        "espectador nao envia comandos"
    );
    assert_eq!(ticks, TICKS);
}

/// Ticks do teste de vitoria: nivel 3 + 3 canais de 20 s + pulso.
const TICKS_VITORIA: i64 = 4000;

/// Rota canônica da vitória na rede (nível 3 e os 3 Nós em sequência).
fn roteiro_vitoria() -> Vec<PassoRoteiro> {
    vec![
        passo(5, "mover", Some((0.5, 0.0))),
        passo(1810, "propaganda_no", Some((0.5, 0.0))),
        passo(2482, "mover", Some((1.0, 0.0))),
        passo(2492, "mover", Some((1.5, 0.0))),
        passo(2532, "propaganda_no", Some((1.5, 0.0))),
        passo(3202, "mover", Some((2.0, 0.0))),
        passo(3212, "mover", Some((2.5, 0.0))),
        passo(3252, "propaganda_no", Some((2.5, 0.0))),
    ]
}

#[test]
fn vitoria_completa_na_rede() {
    // GDD §6.2: 3 Nos convertidos removem 90; o pulso final tira os 10
    // restantes e o servidor declara a vitoria.
    let (mut servidor, endereco) =
        ServidorRede::novo(2, TICKS_VITORIA).expect("servidor em loopback");
    servidor.semear();
    let roteiro = roteiro_vitoria();
    let ativador = thread::spawn(move || {
        let mut cliente = ClienteRede::novo_com_roteiro(endereco, TICKS_VITORIA, roteiro)
            .expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    let outro = thread::spawn(move || {
        let mut cliente =
            ClienteRede::novo(endereco, TICKS_VITORIA, false).expect("cliente em loopback");
        cliente.semear();
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    rodar_servidor(&mut servidor);
    let ativador = ativador.join().expect("thread do ativador");
    let outro = outro.join().expect("thread do outro cliente");
    assert!(ativador.convergiu(), "{ativador:?}");
    assert!(outro.convergiu(), "{outro:?}");
    assert!(servidor.vitoria(), "{:?}", servidor.nos_estado());
    assert_eq!(servidor.resistencia_ideologica(), 0);
}

#[test]
fn fila_de_comandos_dirige_a_rede() {
    // Fase 3: a entrada externa entrega comandos ao cliente de rede.
    let (mut servidor, endereco) = ServidorRede::novo(1, TICKS).expect("servidor em loopback");
    let fila = insurgencia_rede::rede::FilaComandos::nova();
    let _ = fila.enviar("mover", Some((0.5, 0.3)));
    let _ = fila.enviar("mover", Some((0.5, 0.4)));
    let fila_thread = fila.clone();
    let cliente = thread::spawn(move || {
        let mut cliente =
            ClienteRede::novo_com_fila(endereco, TICKS, fila_thread).expect("cliente em loopback");
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });
    rodar_servidor(&mut servidor);
    let resultado = cliente.join().expect("thread do cliente");
    assert!(resultado.convergiu(), "{resultado:?}");
    // O mover padrão oscilaria em x; a ordem da fila termina em (0.5, 0.4)
    // (se invertida, terminaria em (0.5, 0.3)).
    assert!(
        (resultado.posicao_final.0 - 0.5).abs() < 1e-9
            && (resultado.posicao_final.1 - 0.4).abs() < 1e-9,
        "{resultado:?}"
    );
}

#[test]
fn espectador_compartilhado_com_fila_dirige_o_servidor() {
    // Fase 3: a fila da entrada externa chega ao servidor pela thread do espelho.
    let (mut servidor, endereco) = ServidorRede::novo(1, TICKS).expect("servidor em loopback");
    let fila = insurgencia_rede::rede::FilaComandos::nova();
    let _ = fila.enviar("mover", Some((0.5, 0.3)));
    let espectador =
        insurgencia_rede::espectador::EspectadorCompartilhado::novo_com_fila(endereco, TICKS, fila)
            .expect("espectador em loopback");
    rodar_servidor(&mut servidor);
    let espelho = espectador.aguardar().expect("espelho disponivel");
    let posicao = espelho
        .jogadores
        .values()
        .next()
        .map(|jogador| jogador.posicao)
        .expect("jogador no espelho");
    assert_eq!(posicao, (0.5, 0.3));
}

#[test]
fn dois_jogadores_agem_na_rede() {
    // Dois clientes com rotas distintas: o servidor aplica cada comando ao
    // próprio peer, sem interferência (posições trocadas reprovariam).
    let (mut servidor, endereco) = ServidorRede::novo(2, TICKS).expect("servidor em loopback");
    servidor.semear();
    let jogar = |destino: (f64, f64)| {
        thread::spawn(move || {
            let roteiro = vec![passo(5, "mover", Some(destino))];
            let mut cliente =
                ClienteRede::novo_com_roteiro(endereco, TICKS, roteiro).expect("cliente");
            cliente.semear();
            loop {
                if let Some(resultado) = cliente.passo() {
                    return resultado;
                }
                thread::sleep(Duration::from_millis(1));
            }
        })
    };
    let a = jogar((0.5, 0.0));
    let b = jogar((0.0, 0.5));
    rodar_servidor(&mut servidor);
    let a = a.join().expect("thread a");
    let b = b.join().expect("thread b");
    assert!(a.convergiu(), "{a:?}");
    assert!(b.convergiu(), "{b:?}");
    assert!(
        (a.posicao_final.0 - 0.5).abs() < 1e-9 && a.posicao_final.1.abs() < 1e-9,
        "{a:?}"
    );
    assert!(
        b.posicao_final.0.abs() < 1e-9 && (b.posicao_final.1 - 0.5).abs() < 1e-9,
        "{b:?}"
    );
}

/// Aceite formal do GDD §16.6: duas partidas consecutivas, a segunda com um
/// cliente modificado. Custa ~5 min e fica fora do gate padrão; rode com
/// `cargo nextest run -p insurgencia-servidor -E 'test(aceite_duas_partidas)' --run-ignored only`.
#[test]
#[ignore = "aceite manual: duas partidas consecutivas de vitória (~5 min)"]
fn aceite_duas_partidas_consecutivas() {
    for (indice, modificado) in [false, true].into_iter().enumerate() {
        let (mut servidor, endereco) =
            ServidorRede::novo(2, TICKS_VITORIA).expect("servidor em loopback");
        servidor.semear();
        let ativador = thread::spawn(move || {
            let mut cliente =
                ClienteRede::novo_com_roteiro(endereco, TICKS_VITORIA, roteiro_vitoria())
                    .expect("cliente em loopback");
            cliente.semear();
            loop {
                if let Some(resultado) = cliente.passo() {
                    return resultado;
                }
                thread::sleep(Duration::from_millis(1));
            }
        });
        let outro = thread::spawn(move || {
            let mut cliente = if modificado {
                ClienteRede::novo_com_acao_forjada(
                    endereco,
                    TICKS_VITORIA,
                    "sinalizar_alavanca",
                    None,
                )
                .expect("cliente modificado em loopback")
            } else {
                ClienteRede::novo(endereco, TICKS_VITORIA, false).expect("cliente em loopback")
            };
            cliente.semear();
            loop {
                if let Some(resultado) = cliente.passo() {
                    return resultado;
                }
                thread::sleep(Duration::from_millis(1));
            }
        });
        rodar_servidor(&mut servidor);
        let ativador = ativador.join().expect("thread do ativador");
        let outro = outro.join().expect("thread do outro");
        assert!(
            ativador.divergiu.is_none(),
            "partida {indice}: {ativador:?}"
        );
        assert!(outro.divergiu.is_none(), "partida {indice}: {outro:?}");
        assert!(
            servidor.vitoria(),
            "partida {indice} sem vitoria: {:?}",
            servidor.nos_estado()
        );
    }
}

/// Endereço IPv4 não-loopback desta máquina, sem enviar tráfego.
fn endereco_lan() -> Option<std::net::IpAddr> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("1.1.1.1:80").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback()).then_some(ip)
}

#[test]
fn dois_clientes_convergem_fora_do_loopback() {
    let Some(ip) = endereco_lan() else {
        eprintln!("sem interface nao-loopback: cenario LAN nao executado");
        return;
    };
    // Servidor aceita tráfego em todas as interfaces; clientes usam o IP da LAN.
    let (mut servidor, endereco) =
        ServidorRede::novo_em("0.0.0.0:0".parse().expect("bind valido"), 2, TICKS)
            .expect("servidor em todas as interfaces");
    let destino = std::net::SocketAddr::new(ip, endereco.port());
    let clientes = [
        cliente_em_thread(destino, false),
        cliente_em_thread(destino, false),
    ];
    rodar_servidor(&mut servidor);
    for cliente in clientes {
        let resultado = cliente.join().expect("thread do cliente");
        assert!(resultado.convergiu(), "{resultado:?}");
        assert_eq!(resultado.ticks, TICKS, "{resultado:?}");
        assert!(resultado.comandos_aplicados > 0, "{resultado:?}");
        assert!(resultado.deslocamento_maximo > 0.0, "{resultado:?}");
    }
}

#[test]
fn servidor_recusa_endereco_ocupado() {
    let ocupado = std::net::UdpSocket::bind("127.0.0.1:0").expect("porta ocupada");
    let endereco = ocupado.local_addr().expect("endereco");
    assert!(ServidorRede::novo_em(endereco, 2, TICKS).is_err());
}

/// Sobe um cliente que apresenta `token` e devolve o resultado.
fn cliente_token_em_thread(
    servidor: std::net::SocketAddr,
    token: &str,
) -> thread::JoinHandle<ResultadoCliente> {
    let token = token.to_string();
    thread::spawn(move || {
        let mut cliente =
            ClienteRede::novo_com_token(servidor, TICKS, false, &token).expect("cliente com token");
        loop {
            if let Some(resultado) = cliente.passo() {
                return resultado;
            }
            thread::sleep(Duration::from_millis(1));
        }
    })
}

#[test]
fn dois_clientes_com_token_convergem() {
    let (mut servidor, endereco) = ServidorRede::novo_em_com_token(
        "127.0.0.1:0".parse().expect("bind valido"),
        2,
        TICKS,
        Some("segredo"),
    )
    .expect("servidor com token");
    let clientes = [
        cliente_token_em_thread(endereco, "segredo"),
        cliente_token_em_thread(endereco, "segredo"),
    ];
    rodar_servidor(&mut servidor);
    for cliente in clientes {
        let resultado = cliente.join().expect("thread do cliente");
        assert_eq!(resultado.autenticado, Some(true), "{resultado:?}");
        assert!(resultado.convergiu(), "{resultado:?}");
        assert_eq!(resultado.ticks, TICKS, "{resultado:?}");
    }
}

#[test]
fn cliente_com_token_errado_e_recusado() {
    let (mut servidor, endereco) = ServidorRede::novo_em_com_token(
        "127.0.0.1:0".parse().expect("bind valido"),
        1,
        TICKS,
        Some("segredo"),
    )
    .expect("servidor com token");
    let errado = cliente_token_em_thread(endereco, "errado");
    // O servidor não ticka sem autenticação: roda passos limitados e descarta.
    for _ in 0..500 {
        let _ = servidor.passo();
        thread::sleep(Duration::from_millis(1));
    }
    let resultado = errado.join().expect("thread do cliente");
    assert_eq!(resultado.autenticado, Some(false), "{resultado:?}");
    assert_eq!(resultado.id, 0, "{resultado:?}");
    assert!(!resultado.convergiu(), "{resultado:?}");
}

#[test]
fn cliente_entra_no_meio_da_partida_e_converge() {
    let (mut servidor, endereco) = ServidorRede::novo_em_com_limites(
        "127.0.0.1:0".parse().expect("bind valido"),
        2,
        3,
        TICKS,
        None,
    )
    .expect("servidor com entrada tardia");
    let primeiro = cliente_em_thread(endereco, false);
    let segundo = cliente_em_thread(endereco, false);
    // Deixa a partida começar antes do terceiro entrar (tolerante a carga).
    let mut passos = 0;
    while servidor.ticks_enviados() < 2 && passos < 1000 {
        let _ = servidor.passo();
        passos += 1;
        thread::sleep(Duration::from_millis(1));
    }
    // A partida já está em curso quando o terceiro entra.
    assert!(
        servidor.ticks_enviados() >= 2,
        "a partida deve estar em curso"
    );
    let tardio = cliente_em_thread(endereco, false);
    rodar_servidor(&mut servidor);
    for cliente in [primeiro, segundo, tardio] {
        let resultado = cliente.join().expect("thread do cliente");
        assert!(resultado.convergiu(), "{resultado:?}");
        assert_eq!(resultado.ticks, TICKS, "{resultado:?}");
    }
}

#[test]
fn servidor_recusa_limites_invalidos() {
    let endereco = "127.0.0.1:0".parse().expect("endereco");
    assert!(ServidorRede::novo_em_com_limites(endereco, 0, 2, TICKS, None).is_err());
    assert!(ServidorRede::novo_em_com_limites(endereco, 3, 2, TICKS, None).is_err());
    assert!(ServidorRede::novo_em_com_limites(endereco, 2, 2, 0, None).is_err());
    assert!(ServidorRede::novo_em_com_limites(endereco, 2, 2, 100_000, None).is_err());
}

#[test]
fn historico_cobre_o_limite_de_partida() {
    assert_eq!(
        i64::try_from(insurgencia_servidor::rede::HISTORICO_TICKS).expect("cabe em i64"),
        insurgencia_sim::TICKS_LIMITE_PARTIDA
    );
}

#[test]
fn espectador_compartilhado_espelha_em_thread() {
    // Fase 2: o cliente jogável lê o espelho da rede publicado por uma thread.
    let (mut servidor, endereco) = ServidorRede::novo(1, TICKS).expect("servidor em loopback");
    let espectador = insurgencia_rede::espectador::EspectadorCompartilhado::novo(endereco, TICKS)
        .expect("espectador em loopback");
    rodar_servidor(&mut servidor);
    // O `BemVindo` atribui a identidade pelo link; o getter expõe o id (spec 141).
    let mut id = 0;
    for _ in 0..1000 {
        id = espectador.id();
        if id > 0 {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(id, 1);
    // A thread termina sozinha ao atingir o alvo: sem corrida com o encerramento.
    let espelho = espectador.aguardar().expect("espelho disponivel");
    assert_eq!(espelho.tick, TICKS);
}
