//! Servidor autoritativo e cliente de teste sobre Lightyear UDP em loopback.
//!
//! Fronteira (spec 100): por padrão só `127.0.0.1`; `novo_em` aceita LAN
//! confiável (bind configurável), sem exposição pública, lobby, contas ou
//! token de produção. A identidade do peer vem do link, nunca do payload.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bevy::prelude::*;
use insurgencia_sim::{
    semear_espelho_local, CodigoRecusa, Comando, Mundo, ResultadoPartida, ValidacaoComandos,
};
use lightyear::prelude::client::{ClientPlugins, *};
use lightyear::prelude::endpoint::*;
use lightyear::prelude::server::{ServerPlugins, *};
use lightyear::prelude::*;

use crate::protocolo::{
    codificar_cliente, codificar_servidor, decodificar_cliente, decodificar_servidor, prova_token,
    ComandoWire, ErroProtocolo, MensagemCliente, MensagemServidor, Snapshot, VERSAO_REDE,
};

/// Código estável da recusa de autenticação.
pub const RECUSA_AUTENTICACAO: &str = "autenticacao invalida";

/// Recusa do handshake quando o cliente apresenta hash de Módulo diferente do
/// esperado pelo servidor (`[HIPÓTESE]`/spec 142).
pub const RECUSA_MODULO_DIVERGENTE: &str = "modulo divergente";

/// Duração nominal de um tick (30 Hz), usada pelos apps Lightyear e pela
/// cadência do servidor.
pub const DURACAO_TICK: Duration = Duration::from_nanos(33_333_333);

/// Teto de comandos aceitos por peer em um tick (condição CL-7).
pub const TETO_COMANDOS_POR_PEER: usize = 4;

/// Ticks guardados para reenvio após perda e entrada tardia (20 min a 30 Hz,
/// o limite de partida): memória cresce com a partida no protótipo.
pub const HISTORICO_TICKS: usize = 36_000;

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
    /// O endereço pedido não pôde ser ligado (ocupado ou inválido).
    #[error("endereco de rede indisponivel")]
    EnderecoIndisponivel,
    /// Limites de jogadores ou de ticks incoerentes com o histórico.
    #[error("limites do servidor invalidos")]
    LimitesInvalidos,
}

fn app_base() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy_state::app::StatesPlugin));
    app
}

/// `true` quando o histórico do servidor ainda cobre o tick `de` pedido.
fn replay_cobre(de: i64, mais_antigo: Option<i64>) -> bool {
    mais_antigo.is_some_and(|tick| de >= tick)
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
    /// Teto de conexões aceitas (entrada tardia permitida até ele).
    jogadores_maximos: u64,
    ticks_alvo: i64,
    ticks_enviados: i64,
    proximo_id: u64,
    peers: BTreeMap<Entity, u64>,
    pendentes: Vec<Comando>,
    /// Últimos `(seq, request_id)` aceitos no intervalo entre ticks, por peer:
    /// fecha a janela de replay dentro do mesmo tick.
    lote: BTreeMap<u64, (i64, i64)>,
    /// Ticks já replicados, para reenvio sob pedido e entrada tardia
    /// (janela de partida, ver [`HISTORICO_TICKS`]).
    historico: VecDeque<(Snapshot, Vec<ComandoWire>)>,
    ultimo_tick: Option<Instant>,
    encerrado: bool,
    /// Token exigido dos clientes; `None` mantém a rede aberta (loopback).
    token: Option<String>,
    /// `content_hash` do Módulo exigido na `Ola`; `None` aceita qualquer hash
    /// (ou ausência) para compatibilidade com a rede aberta (spec 142).
    hash_modulo: Option<String>,
    /// Nonce do desafio pendente por link.
    desafios: BTreeMap<Entity, u64>,
    /// Links que falharam a autenticação e são ignorados.
    recusados: BTreeSet<Entity>,
    /// Contador de desafios emitidos.
    contador_desafios: u64,
}

/// Nonce único por desafio (contador) misturado ao relógio do servidor.
///
/// Não é aleatório nem secreto: a segurança vem do token, não do nonce; a
/// unicidade por conexão impede reutilizar uma prova antiga (`[HIPÓTESE]`).
fn nonce_desafio(contador: u64) -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duracao| {
            u64::try_from(duracao.as_nanos()).unwrap_or(u64::MAX)
        });
    nanos ^ contador.wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// Atribui identidade ao link, respeitando o teto de jogadores.
#[expect(
    clippy::type_complexity,
    reason = "consulta de link do servidor reutilizada na atribuicao"
)]
fn atribuir_peer(
    estado: &mut EstadoServidor,
    links: &mut Query<(Entity, &mut Link), (With<ClientOf>, With<Connected>)>,
    entidade: Entity,
) {
    let conectados = u64::try_from(estado.peers.len()).unwrap_or(u64::MAX);
    if conectados >= estado.jogadores_maximos {
        responder(
            links,
            entidade,
            &MensagemServidor::Recusa {
                codigo: CodigoRecusa::PeerNaoAutorizado.to_string(),
            },
        );
        return;
    }
    estado.proximo_id += 1;
    let id = estado.proximo_id;
    estado.mundo.adicionar_jogador(id);
    estado.peers.insert(entidade, id);
    responder(links, entidade, &MensagemServidor::BemVindo { id });
    // Entrada tardia: o espelho novo recebe o histórico completo antes dos
    // ticks ao vivo (o cliente aplica em ordem estrita e confere o hash).
    if estado.mundo.tick > 0 {
        if let Ok((_, mut link)) = links.get_mut(entidade) {
            for (snapshot, comandos) in &estado.historico {
                if let Ok(bytes) = codificar_servidor(&MensagemServidor::Tick {
                    snapshot: snapshot.clone(),
                    comandos: comandos.clone(),
                }) {
                    link.send.push(bytes.into());
                }
            }
        }
    }
}

/// Envia uma mensagem ao link `entidade`, se ele estiver conectado.
#[expect(
    clippy::type_complexity,
    reason = "consulta de link do servidor reutilizada pelos respondedores"
)]
fn responder(
    links: &mut Query<(Entity, &mut Link), (With<ClientOf>, With<Connected>)>,
    entidade: Entity,
    mensagem: &MensagemServidor,
) {
    if let Ok(bytes) = codificar_servidor(mensagem) {
        if let Ok((_, mut link)) = links.get_mut(entidade) {
            link.send.push(bytes.into());
        }
    }
}

/// Atribui identidade, recebe e valida comandos, avança o tick a 30 Hz e
/// replica o snapshot em um passo determinístico.
#[expect(
    clippy::type_complexity,
    clippy::too_many_lines,
    reason = "consulta de link e passo unico do servidor (identidade, comandos, tick)"
)]
fn passo_servidor(
    mut estado: ResMut<EstadoServidor>,
    mut links: Query<(Entity, &mut Link), (With<ClientOf>, With<Connected>)>,
) {
    if estado.encerrado {
        return;
    }
    // 1) esvazia as filas de recepção uma única vez por passo.
    let mut lotes: Vec<(Entity, Vec<Vec<u8>>)> = Vec::new();
    for (entidade, mut link) in links.iter_mut() {
        let bytes: Vec<Vec<u8>> = link.recv.drain().map(|payload| payload.to_vec()).collect();
        if !bytes.is_empty() {
            lotes.push((entidade, bytes));
        }
    }
    // 2) identidade e comandos.
    for (entidade, bytes) in lotes {
        if estado.recusados.contains(&entidade) {
            continue;
        }
        for payload in bytes {
            if estado.recusados.contains(&entidade) {
                break;
            }
            let Ok(mensagem) = decodificar_cliente(&payload) else {
                continue;
            };
            let peer = estado.peers.get(&entidade).copied();
            match mensagem {
                MensagemCliente::Ola {
                    versao,
                    hash_modulo,
                } => {
                    if peer.is_some() {
                        continue;
                    }
                    if versao != VERSAO_REDE {
                        responder(
                            &mut links,
                            entidade,
                            &MensagemServidor::Recusa {
                                codigo: "versao de rede incompativel".to_string(),
                            },
                        );
                        continue;
                    }
                    // Handshake de Módulo (spec 142): o servidor só aceita o
                    // link quando o hash esperado coincide com o apresentado.
                    let modulo_ok = estado
                        .hash_modulo
                        .as_deref()
                        .is_none_or(|esperado| hash_modulo.as_deref() == Some(esperado));
                    if !modulo_ok {
                        estado.recusados.insert(entidade);
                        responder(
                            &mut links,
                            entidade,
                            &MensagemServidor::Recusa {
                                codigo: RECUSA_MODULO_DIVERGENTE.to_string(),
                            },
                        );
                        continue;
                    }
                    if estado.token.is_some() {
                        // Exige prova de posse do token antes da identidade.
                        if !estado.desafios.contains_key(&entidade) {
                            estado.contador_desafios += 1;
                            let nonce = nonce_desafio(estado.contador_desafios);
                            estado.desafios.insert(entidade, nonce);
                            responder(&mut links, entidade, &MensagemServidor::Desafio { nonce });
                        }
                        continue;
                    }
                    atribuir_peer(&mut estado, &mut links, entidade);
                }
                MensagemCliente::Autenticacao { prova } => {
                    if peer.is_some() {
                        continue;
                    }
                    let Some(nonce) = estado.desafios.get(&entidade).copied() else {
                        continue;
                    };
                    let valido = estado
                        .token
                        .as_deref()
                        .is_some_and(|token| prova == prova_token(token, nonce));
                    if valido {
                        estado.desafios.remove(&entidade);
                        atribuir_peer(&mut estado, &mut links, entidade);
                    } else {
                        estado.recusados.insert(entidade);
                        responder(
                            &mut links,
                            entidade,
                            &MensagemServidor::Recusa {
                                codigo: RECUSA_AUTENTICACAO.to_string(),
                            },
                        );
                    }
                }
                MensagemCliente::PedirReplay { de } => {
                    if peer.is_none() {
                        responder(
                            &mut links,
                            entidade,
                            &MensagemServidor::Recusa {
                                codigo: CodigoRecusa::PeerNaoAutorizado.to_string(),
                            },
                        );
                        continue;
                    }
                    let mais_antigo = estado.historico.front().map(|(snapshot, _)| snapshot.tick);
                    if !replay_cobre(de, mais_antigo) {
                        responder(
                            &mut links,
                            entidade,
                            &MensagemServidor::Recusa {
                                codigo: "historico indisponivel".to_string(),
                            },
                        );
                        continue;
                    }
                    let mensagens: Vec<Vec<u8>> = estado
                        .historico
                        .iter()
                        .filter(|(snapshot, _)| snapshot.tick >= de)
                        .filter_map(|(snapshot, comandos)| {
                            codificar_servidor(&MensagemServidor::Tick {
                                snapshot: snapshot.clone(),
                                comandos: comandos.clone(),
                            })
                            .ok()
                        })
                        .collect();
                    if mensagens.is_empty() {
                        responder(
                            &mut links,
                            entidade,
                            &MensagemServidor::Recusa {
                                codigo: "historico indisponivel".to_string(),
                            },
                        );
                        continue;
                    }
                    if let Ok((_, mut link)) = links.get_mut(entidade) {
                        for bytes in mensagens {
                            link.send.push(bytes.into());
                        }
                    }
                }
                MensagemCliente::Comando {
                    acao,
                    seq,
                    request_id,
                    destino,
                } => {
                    let Some(peer) = peer else {
                        responder(
                            &mut links,
                            entidade,
                            &MensagemServidor::Recusa {
                                codigo: CodigoRecusa::PeerNaoAutorizado.to_string(),
                            },
                        );
                        continue;
                    };
                    let aceitos = estado
                        .pendentes
                        .iter()
                        .filter(|comando| comando.peer_id == peer)
                        .count();
                    if aceitos >= TETO_COMANDOS_POR_PEER {
                        responder(
                            &mut links,
                            entidade,
                            &MensagemServidor::Recusa {
                                codigo: CodigoRecusa::AcaoBloqueada.to_string(),
                            },
                        );
                        continue;
                    }
                    let recusa = ValidacaoComandos::validar(
                        &estado.mundo,
                        peer,
                        &acao,
                        seq,
                        request_id,
                        destino,
                    )
                    .err()
                    .or_else(|| {
                        let ultimo = estado.lote.get(&peer).copied().or_else(|| {
                            estado
                                .mundo
                                .jogadores
                                .get(&peer)
                                .map(|jogador| (jogador.seq, jogador.request_id))
                        });
                        match ultimo {
                            Some((ultimo_seq, ultimo_request))
                                if seq <= ultimo_seq || request_id <= ultimo_request =>
                            {
                                Some(CodigoRecusa::SeqOuRequestReplay)
                            }
                            _ => None,
                        }
                    });
                    if let Some(codigo) = recusa {
                        responder(
                            &mut links,
                            entidade,
                            &MensagemServidor::Recusa {
                                codigo: codigo.to_string(),
                            },
                        );
                        continue;
                    }
                    estado.lote.insert(peer, (seq, request_id));
                    estado.pendentes.push(Comando {
                        peer_id: peer,
                        acao,
                        seq,
                        request_id,
                        destino,
                    });
                }
            }
        }
    }
    // 3) tick a 30 Hz, só com o elenco esperado conectado.
    let conectados = u64::try_from(estado.peers.len()).unwrap_or(u64::MAX);
    if conectados < estado.jogadores_esperados {
        return;
    }
    let agora = Instant::now();
    if estado
        .ultimo_tick
        .is_some_and(|anterior| agora.duration_since(anterior) < DURACAO_TICK)
    {
        return;
    }
    estado.ultimo_tick = Some(agora);
    // Ordem determinística por identidade e sequencial, independente da
    // chegada dos datagramas (a identidade segue a ordem de conexão).
    estado
        .pendentes
        .sort_by_key(|comando| (comando.peer_id, comando.seq));
    let comandos: Vec<Comando> = std::mem::take(&mut estado.pendentes);
    estado.lote.clear();
    let replicados: Vec<ComandoWire> = comandos.iter().map(ComandoWire::do_comando).collect();
    for comando in comandos {
        estado.mundo.agendar_comando(comando);
    }
    estado.mundo.avancar_tick();
    let snapshot = Snapshot::do_mundo(&estado.mundo);
    let Ok(bytes) = codificar_servidor(&MensagemServidor::Tick {
        snapshot: snapshot.clone(),
        comandos: replicados.clone(),
    }) else {
        estado.encerrado = true;
        return;
    };
    for (entidade, mut link) in links.iter_mut() {
        if estado.peers.contains_key(&entidade) {
            link.send.push(bytes.clone().into());
        }
    }
    estado.historico.push_back((snapshot, replicados));
    if estado.historico.len() > HISTORICO_TICKS {
        estado.historico.pop_front();
    }
    estado.ticks_enviados += 1;
    if estado.ticks_enviados >= estado.ticks_alvo {
        estado.encerrado = true;
    }
}

/// Servidor autoritativo da fatia mínima (loopback por padrão, LAN via `novo_em`).
pub struct ServidorRede {
    app: App,
}

impl ServidorRede {
    /// Sobe o servidor em `127.0.0.1:0` e devolve o endereço ligado.
    ///
    /// Espera `jogadores_esperados` conexões antes de começar a tickar e
    /// encerra depois de `ticks_alvo` ticks replicados, a 30 Hz.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço de loopback for inválido ou não
    /// estiver disponível após o bind.
    pub fn novo(jogadores_esperados: u64, ticks_alvo: i64) -> Result<(Self, SocketAddr), ErroRede> {
        Self::novo_em(endereco_loopback()?, jogadores_esperados, ticks_alvo)
    }

    /// Sobe o servidor em `endereco` (por exemplo `0.0.0.0:0` para aceitar
    /// tráfego da LAN) e devolve o endereço ligado.
    ///
    /// Espera `jogadores_esperados` conexões antes de começar a tickar e
    /// encerra depois de `ticks_alvo` ticks replicados, a 30 Hz.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço não estiver disponível após o bind.
    pub fn novo_em(
        endereco: SocketAddr,
        jogadores_esperados: u64,
        ticks_alvo: i64,
    ) -> Result<(Self, SocketAddr), ErroRede> {
        Self::novo_em_com_token(endereco, jogadores_esperados, ticks_alvo, None)
    }

    /// Sobe o servidor exigindo o `token` dos clientes (`None` mantém aberto).
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço não estiver disponível após o bind.
    pub fn novo_em_com_token(
        endereco: SocketAddr,
        jogadores_esperados: u64,
        ticks_alvo: i64,
        token: Option<&str>,
    ) -> Result<(Self, SocketAddr), ErroRede> {
        Self::novo_em_com_limites(
            endereco,
            jogadores_esperados,
            jogadores_esperados,
            ticks_alvo,
            token,
        )
    }

    /// Sobe o servidor aceitando entrada tardia: começa a tickar com
    /// `jogadores_para_iniciar` conexões e aceita até `jogadores_maximos`;
    /// quem chega depois recebe o histórico completo.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço não estiver disponível após o bind.
    pub fn novo_em_com_limites(
        endereco: SocketAddr,
        jogadores_para_iniciar: u64,
        jogadores_maximos: u64,
        ticks_alvo: i64,
        token: Option<&str>,
    ) -> Result<(Self, SocketAddr), ErroRede> {
        // O histórico precisa cobrir a partida inteira para a entrada tardia.
        if jogadores_para_iniciar == 0
            || jogadores_para_iniciar > jogadores_maximos
            || ticks_alvo <= 0
            || ticks_alvo > i64::try_from(HISTORICO_TICKS).unwrap_or(i64::MAX)
        {
            return Err(ErroRede::LimitesInvalidos);
        }
        // Sonda: um bind falho no transporte vira erro de observer (panic),
        // então falhamos cedo com um Err tipado. Corrida residual aceita.
        std::net::UdpSocket::bind(endereco).map_err(|_| ErroRede::EnderecoIndisponivel)?;
        let mut app = app_base();
        app.add_plugins(ServerPlugins {
            tick_duration: DURACAO_TICK,
        });
        app.insert_resource(EstadoServidor {
            mundo: Mundo::new(),
            jogadores_esperados: jogadores_para_iniciar,
            jogadores_maximos,
            ticks_alvo,
            ticks_enviados: 0,
            proximo_id: 0,
            peers: BTreeMap::new(),
            pendentes: Vec::new(),
            lote: BTreeMap::new(),
            historico: VecDeque::new(),
            ultimo_tick: None,
            encerrado: false,
            token: token.map(str::to_string),
            hash_modulo: None,
            desafios: BTreeMap::new(),
            recusados: BTreeSet::new(),
            contador_desafios: 0,
        });
        let entidade = app
            .world_mut()
            .spawn((RawServer, UdpEndpoint::default(), LocalAddr(endereco)))
            .id();
        app.world_mut().trigger(LinkStart { entity: entidade });
        // O bind é registrado por comando: processa um update e exige o
        // marcador `Linked` (um bind falho só é logado pelo transporte).
        app.update();
        let ligado = if app.world().get::<Linked>(entidade).is_some() {
            app.world().get::<LocalAddr>(entidade).map(|addr| addr.0)
        } else {
            None
        }
        .ok_or(ErroRede::EnderecoAusente)?;
        app.add_systems(Update, passo_servidor);
        Ok((Self { app }, ligado))
    }

    /// Exige que os clientes apresentem o hash de Módulo `hash` na `Ola`
    /// (`None` desliga a exigência; chame antes de aceitar links).
    pub fn exigir_hash_modulo(&mut self, hash: Option<String>) {
        self.app
            .world_mut()
            .resource_mut::<EstadoServidor>()
            .hash_modulo = hash;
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

    /// Semeia o mundo do protótipo (4 ilhas, 1 Súdito, 3 Nós, 3 alavancas da
    /// Ilha Topo, 1 ponto de coleta) antes do primeiro tick.
    pub fn semear(&mut self) {
        let mut estado = self.app.world_mut().resource_mut::<EstadoServidor>();
        debug_assert_eq!(estado.mundo.tick, 0, "semear exige tick zero");
        semear_espelho_local(&mut estado.mundo);
    }

    /// Progresso das sequências de alavanca por ilha, ordenado por ilha.
    #[must_use]
    pub fn progresso_alavancas(&self) -> Vec<(u64, usize)> {
        self.app
            .world()
            .resource::<EstadoServidor>()
            .mundo
            .desafios_alavanca
            .values()
            .map(|desafio| (desafio.ilha_id, desafio.progresso))
            .collect()
    }

    /// Materiais de um peer no mundo autoritativo (zero se ausente).
    #[must_use]
    pub fn materiais(&self, peer_id: u64) -> i64 {
        self.app
            .world()
            .resource::<EstadoServidor>()
            .mundo
            .jogadores
            .get(&peer_id)
            .map_or(0, |jogador| jogador.materiais)
    }

    /// Sincronias iniciadas no mundo autoritativo (janela cooperativa).
    #[must_use]
    pub fn sincronias_iniciadas(&self) -> u64 {
        self.app
            .world()
            .resource::<EstadoServidor>()
            .mundo
            .sincronias_iniciadas
    }

    /// Vida de um peer no mundo autoritativo (zero se ausente).
    #[must_use]
    pub fn vida(&self, peer_id: u64) -> i64 {
        self.app
            .world()
            .resource::<EstadoServidor>()
            .mundo
            .jogadores
            .get(&peer_id)
            .map_or(0, |jogador| jogador.vida)
    }

    /// Estoque e recarga de um ponto de coleta `(ciclos_restantes, recarga_ticks)`.
    #[must_use]
    pub fn ponto_coleta(&self, id: u64) -> Option<(u8, i64)> {
        self.app
            .world()
            .resource::<EstadoServidor>()
            .mundo
            .pontos_coleta
            .get(&id)
            .map(|ponto| (ponto.ciclos_restantes, ponto.recarga_ticks))
    }

    /// Resistência Ideológica restante da Ilha Central.
    #[must_use]
    pub fn resistencia_ideologica(&self) -> i64 {
        self.app
            .world()
            .resource::<EstadoServidor>()
            .mundo
            .resistencia_ideologica
    }

    /// Vitória declarada pelo servidor autoritativo.
    #[must_use]
    pub fn vitoria(&self) -> bool {
        matches!(
            self.app
                .world()
                .resource::<EstadoServidor>()
                .mundo
                .resultado,
            Some(ResultadoPartida::Vitoria)
        )
    }

    /// Estado dos Nós de Controle `(id, propaganda_ticks, convertido)`.
    #[must_use]
    pub fn nos_estado(&self) -> Vec<(u64, i64, bool)> {
        self.app
            .world()
            .resource::<EstadoServidor>()
            .mundo
            .nos
            .values()
            .map(|no| (no.id, no.propaganda_ticks, no.convertido))
            .collect()
    }

    /// Ilhas de alavanca capturadas no mundo autoritativo (vazio quando neutras).
    #[must_use]
    pub fn ilhas_capturadas(&self) -> Vec<u64> {
        self.app
            .world()
            .resource::<EstadoServidor>()
            .mundo
            .desafios_alavanca
            .values()
            .filter(|desafio| desafio.capturada)
            .map(|desafio| desafio.ilha_id)
            .collect()
    }
}

// ---------------------------------------------------------------------------
// Cliente de teste
// ---------------------------------------------------------------------------

/// Estado do cliente de teste.
#[derive(Resource)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "flags independentes do cliente de teste, sem estado mutuamente exclusivo"
)]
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
    terminou: bool,
    forjado: Option<(String, Option<(f64, f64)>)>,
    forjado_enviado: bool,
    forjado_seq: Option<i64>,
    roteiro: Vec<PassoRoteiro>,
    roteiro_idx: usize,
    /// Fila externa de comandos, quando o cliente é dirigido por fora.
    fila: Option<FilaComandos>,
    /// Espectador: nunca envia comandos, só espelha.
    sem_comandos: bool,
    forjados_replicados: usize,
    comandos_aplicados: usize,
    recusas: Vec<String>,
    deslocamento_maximo: f64,
    ola_enviada: bool,
    pendentes: BTreeMap<i64, (Snapshot, Vec<ComandoWire>)>,
    descartar_tick: Option<i64>,
    /// Token apresentado ao servidor, quando exigido.
    token: Option<String>,
    /// Hash do Módulo apresentado na `Ola` (spec 142); `None` joga sem Módulo.
    hash_modulo: Option<String>,
    /// Resultado da autenticação: `None` pendente/sem desafio, `Some(true)` aceito.
    autenticado: Option<bool>,
    /// Chegou um desafio de autenticação.
    desafiado: bool,
    replay_pedido_em: u64,
    replay_pedidos: usize,
}

/// Envia comandos e aplica os ticks autoritativos no espelho.
#[expect(
    clippy::too_many_lines,
    reason = "envio, buffer fora de ordem, drenagem e pedido de replay num passo unico"
)]
fn passo_cliente(mut estado: ResMut<EstadoCliente>, mut links: Query<&mut Link, With<Linked>>) {
    estado.passos += 1;
    if !estado.ola_enviada {
        let ola = MensagemCliente::Ola {
            versao: VERSAO_REDE,
            hash_modulo: estado.hash_modulo.clone(),
        };
        if let Ok(bytes) = codificar_cliente(&ola) {
            for mut link in links.iter_mut() {
                link.send.push(bytes.clone().into());
                estado.ola_enviada = true;
            }
        }
    }
    if let Some(id) = estado.id {
        let acao = if estado.sem_comandos || !estado.pendentes.is_empty() {
            None
        } else if let Some((forjada, destino)) =
            estado.forjado.clone().filter(|_| !estado.forjado_enviado)
        {
            estado.forjado_enviado = true;
            estado.seq += 1;
            estado.forjado_seq = Some(estado.seq);
            Some((forjada, estado.seq, destino))
        } else if let Some(passo) = estado
            .roteiro
            .get(estado.roteiro_idx)
            .filter(|passo| estado.mundo.tick >= passo.tick)
            .cloned()
        {
            estado.roteiro_idx += 1;
            estado.seq += 1;
            Some((passo.acao, estado.seq, passo.destino))
        } else if let Some((acao_fila, destino_fila)) =
            estado.fila.as_ref().and_then(FilaComandos::proximo)
        {
            estado.seq += 1;
            Some((acao_fila, estado.seq, destino_fila))
        } else if estado.roteiro.is_empty()
            && estado.fila.is_none()
            && estado.mundo.tick % 10 == 0
            && estado.mundo.tick != estado.enviado_em
        {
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
            Some(("mover".to_string(), estado.seq, Some(destino)))
        } else {
            None
        };
        if let Some((acao, seq, destino)) = acao {
            let mensagem = MensagemCliente::Comando {
                acao,
                seq,
                request_id: seq,
                destino,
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
        if estado.terminou {
            break;
        }
        let Ok(mensagem) = decodificar_servidor(&bytes) else {
            continue;
        };
        match mensagem {
            MensagemServidor::Desafio { nonce } => {
                estado.desafiado = true;
                let prova = estado
                    .token
                    .as_deref()
                    .map_or_else(String::new, |token| prova_token(token, nonce));
                let resposta = MensagemCliente::Autenticacao { prova };
                if let Ok(bytes) = codificar_cliente(&resposta) {
                    for mut link in links.iter_mut() {
                        link.send.push(bytes.clone().into());
                    }
                }
            }
            MensagemServidor::BemVindo { id } => {
                estado.id = Some(id);
                if estado.desafiado {
                    estado.autenticado = Some(true);
                }
            }
            MensagemServidor::Recusa { codigo } => {
                if codigo == RECUSA_AUTENTICACAO && estado.autenticado.is_none() {
                    estado.autenticado = Some(false);
                    estado.terminou = true;
                } else if codigo == RECUSA_MODULO_DIVERGENTE {
                    estado.recusas.push(codigo);
                    estado.terminou = true;
                } else {
                    estado.recusas.push(codigo);
                }
            }
            MensagemServidor::Tick { snapshot, comandos } => {
                if snapshot.tick <= estado.ultimo_tick {
                    continue;
                }
                // Perda simulada, usada pelo teste de replay.
                if estado.descartar_tick == Some(snapshot.tick) {
                    estado.descartar_tick = None;
                    continue;
                }
                estado.pendentes.insert(snapshot.tick, (snapshot, comandos));
                // Aplica em ordem estrita: um buraco espera o replay.
                loop {
                    let proximo = estado.ultimo_tick + 1;
                    let Some((snapshot, comandos)) = estado.pendentes.remove(&proximo) else {
                        break;
                    };
                    estado.ultimo_tick = snapshot.tick;
                    for &id in snapshot.jogadores.keys() {
                        if !estado.mundo.jogadores.contains_key(&id) {
                            estado.mundo.adicionar_jogador(id);
                        }
                    }
                    estado.comandos_aplicados += comandos.len();
                    for wire in &comandos {
                        // Casa peer e seq do comando forjado: o nome da ação
                        // sozinho confundiria tráfego legítimo com forja.
                        if estado.forjado_seq == Some(wire.seq) && estado.id == Some(wire.peer_id) {
                            estado.forjados_replicados += 1;
                        }
                        estado.mundo.agendar_comando(wire.para_comando());
                    }
                    estado.mundo.avancar_tick();
                    estado.ticks += 1;
                    if let Some(id) = estado.id {
                        if let Some(jogador) = estado.mundo.jogadores.get(&id) {
                            let distancia = jogador.posicao.0.hypot(jogador.posicao.1);
                            estado.deslocamento_maximo = estado.deslocamento_maximo.max(distancia);
                        }
                    }
                    if estado.mundo.hash_estado() != snapshot.hash {
                        estado.divergiu = Some(snapshot.tick);
                        // FR-100-5: reporta e encerra, nunca segue em silêncio.
                        estado.terminou = true;
                        break;
                    }
                }
            }
        }
    }
    // Buraco na sequência: pede reenvio ao servidor (com folga para o replay).
    if !estado.terminou
        && !estado.pendentes.is_empty()
        && estado.passos.saturating_sub(estado.replay_pedido_em) > 30
    {
        estado.replay_pedido_em = estado.passos;
        estado.replay_pedidos += 1;
        let de = estado.ultimo_tick + 1;
        let pedido = MensagemCliente::PedirReplay { de };
        if let Ok(bytes) = codificar_cliente(&pedido) {
            if let Some(mut link) = links.iter_mut().next() {
                link.send.push(bytes.into());
            }
        }
    }
}

/// Fila de comandos entregues de fora da thread ao cliente de rede.
///
/// `Send + Sync` e clonável: a entrada do cliente jogável (outra thread) enfileira
/// e o cliente de rede consome um comando por frame.
/// Comando enfileirado: `(acao, destino)`.
pub type ComandoFila = (String, Option<(f64, f64)>);

#[derive(Clone, Default)]
pub struct FilaComandos {
    comandos: Arc<Mutex<VecDeque<ComandoFila>>>,
}

impl FilaComandos {
    /// Cria uma fila vazia.
    #[must_use]
    pub fn nova() -> Self {
        Self::default()
    }

    /// Enfileira um comando (`acao` e destino opcional).
    ///
    /// Devolve `false` quando o lock está envenenado e o comando não entrou.
    #[must_use]
    pub fn enviar(&self, acao: &str, destino: Option<(f64, f64)>) -> bool {
        self.comandos.lock().is_ok_and(|mut fila| {
            fila.push_back((acao.to_string(), destino));
            true
        })
    }

    /// Retira o próximo comando pendente, na ordem de envio.
    #[must_use]
    pub fn proximo(&self) -> Option<ComandoFila> {
        self.comandos.lock().ok()?.pop_front()
    }
}

/// Passo de roteiro do cliente de teste: envia `acao` quando o espelho
/// alcança `tick`.
#[derive(Clone, Debug, PartialEq)]
pub struct PassoRoteiro {
    /// Tick do espelho a partir do qual o passo é enviado.
    pub tick: i64,
    /// Ação a enviar.
    pub acao: String,
    /// Destino opcional da ação.
    pub destino: Option<(f64, f64)>,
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
    /// Comandos replicados aplicados no espelho.
    pub comandos_aplicados: usize,
    /// Recusas estáveis recebidas do servidor, na ordem de chegada.
    pub recusas: Vec<String>,
    /// Comando forjado chegou a ser enviado.
    pub forjado_enviado: bool,
    /// Posição final do próprio jogador no espelho.
    pub posicao_final: (f64, f64),
    /// Maior deslocamento observado do próprio jogador.
    pub deslocamento_maximo: f64,
    /// Pedidos de replay enviados ao servidor.
    pub replay_pedidos: usize,
    /// Autenticação: `None` não houve desafio, `Some(false)` recusada.
    pub autenticado: Option<bool>,
    /// `true` quando todos os ticks alvo foram aplicados.
    pub completo: bool,
}

impl ResultadoCliente {
    /// `true` quando aplicou todos os ticks alvo e nunca divergiu.
    #[must_use]
    pub fn convergiu(&self) -> bool {
        self.completo && self.divergiu.is_none()
    }
}

/// Cliente de teste em loopback.
pub struct ClienteRede {
    app: App,
}

impl ClienteRede {
    /// Cria um cliente loopback que aplica `ticks_alvo` snapshots.
    ///
    /// Com `forjado`, envia uma ação inexistente antes do primeiro comando.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço de loopback for inválido.
    pub fn novo(servidor: SocketAddr, ticks_alvo: i64, forjado: bool) -> Result<Self, ErroRede> {
        let forjado = forjado.then(|| ("nao_existe".to_string(), None));
        Self::construir(servidor, ticks_alvo, forjado, None, None, Vec::new(), None)
    }

    /// Cria um cliente dirigido por `fila`: consome um comando por frame e
    /// desativa o mover padrão.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço de loopback for inválido.
    pub fn novo_com_fila(
        servidor: SocketAddr,
        ticks_alvo: i64,
        fila: FilaComandos,
    ) -> Result<Self, ErroRede> {
        Self::construir(
            servidor,
            ticks_alvo,
            None,
            None,
            None,
            Vec::new(),
            Some(fila),
        )
    }

    /// Define o hash de Módulo apresentado na `Ola` (spec 142). Deve ser
    /// chamado antes do primeiro [`Self::passo`].
    pub fn definir_hash_modulo(&mut self, hash: Option<String>) {
        self.app
            .world_mut()
            .resource_mut::<EstadoCliente>()
            .hash_modulo = hash;
    }

    /// Semeia o mundo-semente do protótipo no espelho antes do primeiro tick.
    pub fn semear(&mut self) {
        let mut estado = self.app.world_mut().resource_mut::<EstadoCliente>();
        debug_assert_eq!(estado.mundo.tick, 0, "semear exige tick zero");
        semear_espelho_local(&mut estado.mundo);
    }

    /// Cria um cliente somente-recepção: conecta, espelha e nunca envia
    /// comandos de jogo (o handshake de identidade continua). É a peça de rede
    /// do cliente jogável (fase 2).
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço de loopback for inválido.
    pub fn novo_espectador(servidor: SocketAddr, ticks_alvo: i64) -> Result<Self, ErroRede> {
        let mut cliente =
            Self::construir(servidor, ticks_alvo, None, None, None, Vec::new(), None)?;
        cliente
            .app
            .world_mut()
            .resource_mut::<EstadoCliente>()
            .sem_comandos = true;
        Ok(cliente)
    }

    /// Mundo espelhado pelo cliente (somente leitura).
    #[must_use]
    pub fn mundo(&self) -> &Mundo {
        &self.app.world().resource::<EstadoCliente>().mundo
    }

    /// Cria um cliente loopback que forja `acao` (com `destino` opcional) antes do
    /// primeiro comando.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço de loopback for inválido.
    pub fn novo_com_acao_forjada(
        servidor: SocketAddr,
        ticks_alvo: i64,
        acao: &str,
        destino: Option<(f64, f64)>,
    ) -> Result<Self, ErroRede> {
        Self::construir(
            servidor,
            ticks_alvo,
            Some((acao.to_string(), destino)),
            None,
            None,
            Vec::new(),
            None,
        )
    }

    /// Cria um cliente que apresenta `token` ao servidor.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço de loopback for inválido.
    pub fn novo_com_token(
        servidor: SocketAddr,
        ticks_alvo: i64,
        forjado: bool,
        token: &str,
    ) -> Result<Self, ErroRede> {
        let forjado = forjado.then(|| ("nao_existe".to_string(), None));
        Self::construir(
            servidor,
            ticks_alvo,
            forjado,
            None,
            Some(token.to_string()),
            Vec::new(),
            None,
        )
    }

    /// Cria um cliente que descarta o primeiro tick `descartar` (teste de replay).
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço de loopback for inválido.
    pub fn novo_com_descarte(
        servidor: SocketAddr,
        ticks_alvo: i64,
        descartar: i64,
    ) -> Result<Self, ErroRede> {
        Self::construir(
            servidor,
            ticks_alvo,
            None,
            Some(descartar),
            None,
            Vec::new(),
            None,
        )
    }

    /// Cria um cliente loopback que segue `roteiro`: cada passo é enviado uma
    /// única vez, em ordem, quando o tick do espelho o alcança. Com roteiro, o
    /// mover padrão é desativado.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço de loopback for inválido.
    pub fn novo_com_roteiro(
        servidor: SocketAddr,
        ticks_alvo: i64,
        roteiro: Vec<PassoRoteiro>,
    ) -> Result<Self, ErroRede> {
        debug_assert!(
            roteiro.windows(2).all(|par| par[0].tick <= par[1].tick),
            "roteiro ordenado por tick"
        );
        Self::construir(servidor, ticks_alvo, None, None, None, roteiro, None)
    }

    /// Constrói o cliente com as opções do teste.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço de loopback for inválido.
    fn construir(
        servidor: SocketAddr,
        ticks_alvo: i64,
        forjado: Option<(String, Option<(f64, f64)>)>,
        descartar_tick: Option<i64>,
        token: Option<String>,
        roteiro: Vec<PassoRoteiro>,
        fila: Option<FilaComandos>,
    ) -> Result<Self, ErroRede> {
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
            limite_passos: limite_passos_para(ticks_alvo),
            divergiu: None,
            terminou: false,
            forjado,
            forjado_enviado: false,
            forjado_seq: None,
            roteiro,
            roteiro_idx: 0,
            fila,
            sem_comandos: false,
            forjados_replicados: 0,
            comandos_aplicados: 0,
            recusas: Vec::new(),
            deslocamento_maximo: 0.0,
            ola_enviada: false,
            pendentes: BTreeMap::new(),
            descartar_tick,
            token,
            hash_modulo: None,
            autenticado: None,
            desafiado: false,
            replay_pedido_em: 0,
            replay_pedidos: 0,
        });
        // Loopback por padrão; fora dele, deixa o kernel escolher a origem.
        let endereco = if servidor.ip().is_loopback() {
            endereco_loopback()?
        } else {
            "0.0.0.0:0"
                .parse()
                .map_err(|_| ErroRede::EnderecoInvalido)?
        };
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

    /// Identidade atribuída pelo servidor ao link; `None` antes do `BemVindo`.
    #[must_use]
    pub fn id(&self) -> Option<u64> {
        self.app.world().resource::<EstadoCliente>().id
    }

    /// Avança um passo; `Some` quando o cliente terminou (alvo, divergência
    /// ou limite de passos).
    pub fn passo(&mut self) -> Option<ResultadoCliente> {
        self.app.update();
        let estado = self.app.world().resource::<EstadoCliente>();
        if !estado.terminou
            && estado.ticks < estado.ticks_alvo
            && estado.passos < estado.limite_passos
        {
            return None;
        }
        let posicao_final = estado
            .id
            .and_then(|id| estado.mundo.jogadores.get(&id))
            .map_or((0.0, 0.0), |jogador| jogador.posicao);
        Some(ResultadoCliente {
            id: estado.id.unwrap_or(0),
            ticks: estado.ticks,
            divergiu: estado.divergiu,
            forjados_replicados: estado.forjados_replicados,
            comandos_aplicados: estado.comandos_aplicados,
            recusas: estado.recusas.clone(),
            forjado_enviado: estado.forjado_enviado,
            posicao_final,
            deslocamento_maximo: estado.deslocamento_maximo,
            replay_pedidos: estado.replay_pedidos,
            autenticado: estado.autenticado,
            completo: estado.ticks >= estado.ticks_alvo,
        })
    }
}

/// Teto de updates do cliente para uma partida de `ticks_alvo` ticks.
///
/// Um tick a 30 Hz dura ~33 updates de 1 ms; a folga de 3x mais uma base para
/// handshake e ociosidade mantém a trava anti-loop proporcional, nunca fixa
/// (um teto fixo truncava em silêncio partidas acima de ~20 s). O alvo é
/// limitado a um milhão de ticks para a trava seguir finita.
fn limite_passos_para(ticks_alvo: i64) -> u64 {
    let ticks = u64::try_from(ticks_alvo.clamp(0, 1_000_000)).unwrap_or(0);
    20_000_u64.saturating_add(ticks.saturating_mul(100))
}

#[cfg(test)]
mod testes {
    use super::replay_cobre;

    #[test]
    fn replay_so_cobre_ticks_dentro_do_historico() {
        assert!(replay_cobre(10, Some(10)));
        assert!(replay_cobre(11, Some(10)));
        assert!(!replay_cobre(9, Some(10)));
        assert!(!replay_cobre(1, None));
    }

    #[test]
    fn limite_de_passos_acompanha_o_alvo() {
        assert_eq!(super::limite_passos_para(60), 26_000);
        assert_eq!(super::limite_passos_para(1400), 160_000);
        assert_eq!(super::limite_passos_para(-5), 20_000);
        assert_eq!(super::limite_passos_para(i64::MAX), 100_020_000);
    }
}
