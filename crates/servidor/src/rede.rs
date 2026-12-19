//! Servidor autoritativo e cliente de teste sobre Lightyear UDP em loopback.
//!
//! Fronteira (spec 100): só `127.0.0.1`, sem porta pública, sem lobby, contas
//! ou token de produção. A identidade do peer vem do link, nunca do payload.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::time::Duration;

use bevy::prelude::*;
use insurgencia_sim::{Comando, Mundo, ValidacaoComandos};
use lightyear::prelude::client::{ClientPlugins, *};
use lightyear::prelude::endpoint::*;
use lightyear::prelude::server::{ServerPlugins, *};
use lightyear::prelude::*;

use crate::protocolo::{
    codificar_cliente, codificar_servidor, decodificar_cliente, decodificar_servidor, ComandoWire,
    ErroProtocolo, MensagemCliente, MensagemServidor, Snapshot,
};

/// Duração nominal de um tick (30 Hz), usada pelos apps Lightyear.
pub const DURACAO_TICK: Duration = Duration::from_millis(33);

/// Teto de comandos aceitos por peer em um tick (condição CL-7).
pub const TETO_COMANDOS_POR_PEER: usize = 4;

/// Erros da fatia de rede em loopback.
#[derive(Debug, thiserror::Error)]
pub enum ErroRede {
    /// Falha de codificação/decodificação do protocolo.
    #[error("protocolo: {0}")]
    Protocolo(#[from] ErroProtocolo),
    /// O endereço de loopback literal não pôde ser interpretado.
    #[error("endereco de loopback invalido")]
    EnderecoInvalido,
    /// O endpoint não expôs o endereço ligado após o bind.
    #[error("endereco de rede ausente apos o bind")]
    EnderecoAusente,
}

fn app_base() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy_state::app::StatesPlugin));
    app
}

fn endereco_loopback() -> Result<SocketAddr, ErroRede> {
    "127.0.0.1:0"
        .parse()
        .map_err(|_| ErroRede::EnderecoInvalido)
}

// ---------------------------------------------------------------------------
// Servidor
// ---------------------------------------------------------------------------

/// Estado autoritativo do servidor de teste.
#[derive(Resource)]
struct EstadoServidor {
    mundo: Mundo,
    jogadores_esperados: u64,
    ticks_alvo: i64,
    ticks_enviados: i64,
    proximo_id: u64,
    peers: BTreeMap<Entity, u64>,
    pendentes: Vec<Comando>,
    encerrado: bool,
}

/// Atribui identidade, recebe e valida comandos, avança o tick e replica o
/// snapshot em um passo determinístico.
#[expect(
    clippy::type_complexity,
    reason = "consulta de link do servidor em um passo unico"
)]
fn passo_servidor(
    mut estado: ResMut<EstadoServidor>,
    mut links: Query<(Entity, &mut Link), (With<ClientOf>, With<Connected>)>,
) {
    if estado.encerrado {
        return;
    }
    // 1) identidade vem do transporte: o servidor atribui o peer_id ao link.
    for (entidade, mut link) in links.iter_mut() {
        if estado.peers.contains_key(&entidade) || estado.proximo_id >= estado.jogadores_esperados {
            continue;
        }
        estado.proximo_id += 1;
        let id = estado.proximo_id;
        estado.mundo.adicionar_jogador(id);
        estado.peers.insert(entidade, id);
        if let Ok(bytes) = codificar_servidor(&MensagemServidor::BemVindo { id }) {
            link.send.push(bytes.into());
        }
    }
    // 2) comandos são validados pelo sim e limitados por peer (CL-7).
    for (entidade, mut link) in links.iter_mut() {
        let Some(&peer) = estado.peers.get(&entidade) else {
            continue;
        };
        let recebidos: Vec<Vec<u8>> = link.recv.drain().map(|payload| payload.to_vec()).collect();
        let mut aceitos = 0usize;
        for bytes in recebidos {
            if aceitos >= TETO_COMANDOS_POR_PEER {
                break;
            }
            let Ok(MensagemCliente::Comando {
                acao,
                seq,
                request_id,
                destino,
            }) = decodificar_cliente(&bytes)
            else {
                continue;
            };
            if ValidacaoComandos::validar(&estado.mundo, peer, &acao, seq, request_id, destino)
                .is_err()
            {
                continue;
            }
            estado.pendentes.push(Comando {
                peer_id: peer,
                acao,
                seq,
                request_id,
                destino,
            });
            aceitos += 1;
        }
    }
    // 3) só começa o tick quando o elenco esperado está conectado.
    let conectados = u64::try_from(estado.peers.len()).unwrap_or(u64::MAX);
    if conectados < estado.jogadores_esperados {
        return;
    }
    // Ordem determinística independente da chegada dos datagramas.
    estado
        .pendentes
        .sort_by_key(|comando| (comando.peer_id, comando.seq));
    let comandos: Vec<Comando> = std::mem::take(&mut estado.pendentes);
    let replicados: Vec<ComandoWire> = comandos.iter().map(ComandoWire::do_comando).collect();
    for comando in comandos {
        estado.mundo.agendar_comando(comando);
    }
    estado.mundo.avancar_tick();
    let snapshot = Snapshot::do_mundo(&estado.mundo);
    let Ok(bytes) = codificar_servidor(&MensagemServidor::Tick {
        snapshot,
        comandos: replicados,
    }) else {
        estado.encerrado = true;
        return;
    };
    for (_, mut link) in links.iter_mut() {
        link.send.push(bytes.clone().into());
    }
    estado.ticks_enviados += 1;
    if estado.ticks_enviados >= estado.ticks_alvo {
        estado.encerrado = true;
    }
}

/// Servidor autoritativo em loopback para a fatia mínima.
pub struct ServidorRede {
    app: App,
}

impl ServidorRede {
    /// Sobe o servidor em `127.0.0.1:0` e devolve o endereço ligado.
    ///
    /// Espera `jogadores_esperados` conexões antes de começar a tickar e
    /// encerra depois de `ticks_alvo` ticks replicados.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço de loopback for inválido ou não
    /// estiver disponível após o bind.
    pub fn novo(jogadores_esperados: u64, ticks_alvo: i64) -> Result<(Self, SocketAddr), ErroRede> {
        let mut app = app_base();
        app.add_plugins(ServerPlugins {
            tick_duration: DURACAO_TICK,
        });
        app.insert_resource(EstadoServidor {
            mundo: Mundo::new(),
            jogadores_esperados,
            ticks_alvo,
            ticks_enviados: 0,
            proximo_id: 0,
            peers: BTreeMap::new(),
            pendentes: Vec::new(),
            encerrado: false,
        });
        let endereco = endereco_loopback()?;
        let entidade = app
            .world_mut()
            .spawn((RawServer, UdpEndpoint::default(), LocalAddr(endereco)))
            .id();
        app.world_mut().trigger(LinkStart { entity: entidade });
        let ligado = app
            .world()
            .get::<LocalAddr>(entidade)
            .map(|addr| addr.0)
            .ok_or(ErroRede::EnderecoAusente)?;
        app.add_systems(Update, passo_servidor);
        Ok((Self { app }, ligado))
    }

    /// Avança um passo; `false` quando o servidor encerrou.
    pub fn passo(&mut self) -> bool {
        self.app.update();
        !self.app.world().resource::<EstadoServidor>().encerrado
    }

    /// Ticks já replicados.
    #[must_use]
    pub fn ticks_enviados(&self) -> i64 {
        self.app.world().resource::<EstadoServidor>().ticks_enviados
    }
}

// ---------------------------------------------------------------------------
// Cliente de teste
// ---------------------------------------------------------------------------

/// Estado do cliente de teste.
#[derive(Resource)]
struct EstadoCliente {
    id: Option<u64>,
    mundo: Mundo,
    ticks_alvo: i64,
    ticks: i64,
    ultimo_tick: i64,
    seq: i64,
    enviado_em: i64,
    passos: u64,
    limite_passos: u64,
    divergiu: Option<i64>,
    forjado: bool,
    forjados_replicados: usize,
    ola_enviada: bool,
}

/// Envia comandos e aplica os ticks autoritativos no espelho.
fn passo_cliente(mut estado: ResMut<EstadoCliente>, mut links: Query<&mut Link, With<Linked>>) {
    estado.passos += 1;
    if !estado.ola_enviada {
        let ola = MensagemCliente::Ola {
            versao: crate::protocolo::VERSAO_REDE,
        };
        if let Ok(bytes) = codificar_cliente(&ola) {
            for mut link in links.iter_mut() {
                link.send.push(bytes.clone().into());
                estado.ola_enviada = true;
            }
        }
    }
    if let Some(id) = estado.id {
        if estado.mundo.tick % 10 == 0 && estado.mundo.tick != estado.enviado_em {
            estado.enviado_em = estado.mundo.tick;
            estado.seq += 1;
            let posicao = estado
                .mundo
                .jogadores
                .get(&id)
                .map_or((0.0, 0.0), |jogador| jogador.posicao);
            let destino = if posicao.0 < 0.5 {
                (1.0, 0.0)
            } else {
                (0.0, 0.0)
            };
            let acao = if estado.forjado && estado.seq == 1 {
                "nao_existe".to_string()
            } else {
                "mover".to_string()
            };
            let mensagem = MensagemCliente::Comando {
                acao,
                seq: estado.seq,
                request_id: estado.seq,
                destino: Some(destino),
            };
            if let Ok(bytes) = codificar_cliente(&mensagem) {
                for mut link in links.iter_mut() {
                    link.send.push(bytes.clone().into());
                }
            }
        }
    }
    let mut recebidas: Vec<Vec<u8>> = Vec::new();
    for mut link in links.iter_mut() {
        recebidas.extend(link.recv.drain().map(|payload| payload.to_vec()));
    }
    for bytes in recebidas {
        let Ok(mensagem) = decodificar_servidor(&bytes) else {
            continue;
        };
        match mensagem {
            MensagemServidor::BemVindo { id } => estado.id = Some(id),
            MensagemServidor::Tick { snapshot, comandos } => {
                if snapshot.tick <= estado.ultimo_tick {
                    continue;
                }
                estado.ultimo_tick = snapshot.tick;
                for &id in snapshot.jogadores.keys() {
                    if !estado.mundo.jogadores.contains_key(&id) {
                        estado.mundo.adicionar_jogador(id);
                    }
                }
                for wire in &comandos {
                    if wire.acao == "nao_existe" {
                        estado.forjados_replicados += 1;
                    }
                    estado.mundo.agendar_comando(wire.para_comando());
                }
                estado.mundo.avancar_tick();
                estado.ticks += 1;
                if estado.mundo.hash_estado() != snapshot.hash && estado.divergiu.is_none() {
                    estado.divergiu = Some(snapshot.tick);
                }
            }
        }
    }
}

/// Resultado observado de um cliente de teste.
#[derive(Clone, Debug)]
pub struct ResultadoCliente {
    /// `peer_id` atribuído pelo servidor (zero se nunca recebeu identidade).
    pub id: u64,
    /// Ticks aplicados no espelho.
    pub ticks: i64,
    /// Primeiro tick divergente, se houve.
    pub divergiu: Option<i64>,
    /// Comandos forjados que o servidor replicou (deve ser zero).
    pub forjados_replicados: usize,
}

impl ResultadoCliente {
    /// `true` quando aplicou ticks e nunca divergiu.
    #[must_use]
    pub fn convergiu(&self) -> bool {
        self.divergiu.is_none() && self.ticks > 0
    }
}

/// Cliente de teste em loopback.
pub struct ClienteRede {
    app: App,
}

impl ClienteRede {
    /// Cria um cliente loopback que aplica `ticks_alvo` snapshots.
    ///
    /// Com `forjado`, o primeiro comando usa uma ação inexistente.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço de loopback for inválido.
    pub fn novo(servidor: SocketAddr, ticks_alvo: i64, forjado: bool) -> Result<Self, ErroRede> {
        let mut app = app_base();
        app.add_plugins(ClientPlugins {
            tick_duration: DURACAO_TICK,
        });
        app.insert_resource(EstadoCliente {
            id: None,
            mundo: Mundo::new(),
            ticks_alvo,
            ticks: 0,
            ultimo_tick: 0,
            seq: 0,
            enviado_em: -1,
            passos: 0,
            limite_passos: 20_000,
            divergiu: None,
            forjado,
            forjados_replicados: 0,
            ola_enviada: false,
        });
        let endereco = endereco_loopback()?;
        let entidade = app
            .world_mut()
            .spawn((
                RawClient,
                UdpIo::default(),
                LocalAddr(endereco),
                PeerAddr(servidor),
            ))
            .id();
        app.world_mut().trigger(LinkStart { entity: entidade });
        app.add_systems(Update, passo_cliente);
        Ok(Self { app })
    }

    /// Avança um passo; `Some` quando o cliente terminou (alvo ou limite).
    pub fn passo(&mut self) -> Option<ResultadoCliente> {
        self.app.update();
        let estado = self.app.world().resource::<EstadoCliente>();
        if estado.ticks < estado.ticks_alvo && estado.passos < estado.limite_passos {
            return None;
        }
        Some(ResultadoCliente {
            id: estado.id.unwrap_or(0),
            ticks: estado.ticks,
            divergiu: estado.divergiu,
            forjados_replicados: estado.forjados_replicados,
        })
    }
}
