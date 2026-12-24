//! Protocolo mínimo da fatia de rede em loopback (spec 100).
//!
//! Todo estado trafega em ordem determinística (`BTreeMap`) e a identidade do
//! peer nunca viaja no payload: o servidor atribui o `peer_id` pelo link e o
//! cliente só obedece.

use std::collections::BTreeMap;

use insurgencia_sim::{Comando, Jogador, Mundo};
use serde::{Deserialize, Serialize};

/// Versão do protocolo de rede desta fatia.
pub const VERSAO_REDE: u8 = 2;

/// Estado observável de um jogador no snapshot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JogadorSnapshot {
    /// Posição no plano `(x, y)`.
    pub posicao: (f64, f64),
    /// Vida restante.
    pub vida: i64,
    /// Fôlego restante.
    pub folego: i64,
    /// Último `seq` aceito.
    pub seq: i64,
    /// Último `request_id` aceito.
    pub request_id: i64,
}

impl JogadorSnapshot {
    fn do_jogador(jogador: &Jogador) -> Self {
        Self {
            posicao: jogador.posicao,
            vida: jogador.vida,
            folego: jogador.folego,
            seq: jogador.seq,
            request_id: jogador.request_id,
        }
    }
}

/// Snapshot autoritativo de um tick.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    /// Tick do mundo depois de `avancar_tick`.
    pub tick: i64,
    /// Hash canônico do `Mundo` nesse tick.
    pub hash: String,
    /// Reserva de Ouro do time.
    pub ouro: i64,
    /// Jogadores por `peer_id`, em ordem determinística.
    pub jogadores: BTreeMap<u64, JogadorSnapshot>,
}

impl Snapshot {
    /// Extrai o snapshot observável de `mundo`.
    #[must_use]
    pub fn do_mundo(mundo: &Mundo) -> Self {
        Self {
            tick: mundo.tick,
            hash: mundo.hash_estado(),
            ouro: mundo.ouro,
            jogadores: mundo
                .jogadores
                .iter()
                .map(|(&peer_id, jogador)| (peer_id, JogadorSnapshot::do_jogador(jogador)))
                .collect(),
        }
    }
}

/// Comando replicado com o `peer_id` já atribuído pelo servidor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ComandoWire {
    /// Par que originou o comando, atribuído pelo servidor.
    pub peer_id: u64,
    /// Ação solicitada.
    pub acao: String,
    /// Sequencial monotônico.
    pub seq: i64,
    /// Identificador de requisição monotônico.
    pub request_id: i64,
    /// Destino opcional.
    pub destino: Option<(f64, f64)>,
}

impl ComandoWire {
    /// Converte um comando do `sim` na forma de fio.
    #[must_use]
    pub fn do_comando(comando: &Comando) -> Self {
        Self {
            peer_id: comando.peer_id,
            acao: comando.acao.clone(),
            seq: comando.seq,
            request_id: comando.request_id,
            destino: comando.destino,
        }
    }

    /// Reconstrói o comando do `sim` no cliente.
    #[must_use]
    pub fn para_comando(&self) -> Comando {
        Comando {
            peer_id: self.peer_id,
            acao: self.acao.clone(),
            seq: self.seq,
            request_id: self.request_id,
            destino: self.destino,
        }
    }
}

/// Mensagens do servidor para o cliente.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum MensagemServidor {
    /// Desafio de autenticação enviado antes de atribuir identidade.
    Desafio {
        /// Nonce da conexão; a prova o vincula ao token.
        nonce: u64,
    },
    /// Identidade atribuída pelo transporte (nunca pedida pelo payload).
    BemVindo {
        /// `peer_id` do jogador neste link.
        id: u64,
    },
    /// Recusa estável de um pedido do cliente.
    Recusa {
        /// Código textual estável da recusa.
        codigo: String,
    },
    /// Tick autoritativo com os comandos aceitos, em ordem fixa.
    Tick {
        /// Estado autoritativo do tick.
        snapshot: Snapshot,
        /// Comandos aceitos no tick, na ordem de aplicação.
        comandos: Vec<ComandoWire>,
    },
}

/// Mensagens do cliente para o servidor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum MensagemCliente {
    /// Saudação inicial: cria o link no endpoint antes de haver identidade.
    ///
    /// `hash_modulo` é o `content_hash` do Módulo carregado pelo cliente
    /// (`None` quando joga sem Módulo); o servidor só aceita o link quando o
    /// hash esperado coincide (spec 142).
    Ola {
        /// Versão do protocolo do cliente.
        versao: u8,
        /// Hash do Módulo apresentado pelo cliente; ausente em clientes antigos.
        #[serde(default)]
        hash_modulo: Option<String>,
    },
    /// Pedido de reenvio dos ticks a partir de `de` (após perda detectada).
    PedirReplay {
        /// Primeiro tick ausente no espelho do cliente.
        de: i64,
    },
    /// Prova de posse do token do servidor sobre o nonce do desafio.
    Autenticacao {
        /// Prova derivada do token e do nonce.
        prova: String,
    },
    /// Pedido de ação; o `peer_id` é o do transporte.
    Comando {
        /// Ação solicitada.
        acao: String,
        /// Sequencial monotônico do cliente.
        seq: i64,
        /// Identificador de requisição monotônico.
        request_id: i64,
        /// Destino opcional.
        destino: Option<(f64, f64)>,
    },
}

/// Prova de autenticação: SHA-256 hexadecimal de `token:nonce`.
///
/// O nonce muda a cada conexão, então uma prova antiga não é reutilizável.
#[must_use]
pub fn prova_token(token: &str, nonce: u64) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(format!("{token}:{nonce}").as_bytes());
    format!("{:x}", hasher.finalize())
}

/// Erro de codificação/decodificação do protocolo.
#[derive(Debug, thiserror::Error)]
pub enum ErroProtocolo {
    /// Falha de serialização JSON.
    #[error("serializacao do protocolo: {0}")]
    Serde(#[from] serde_json::Error),
}

/// Codifica uma mensagem do servidor.
///
/// # Errors
///
/// Retorna [`ErroProtocolo`] se a serialização falhar.
pub fn codificar_servidor(mensagem: &MensagemServidor) -> Result<Vec<u8>, ErroProtocolo> {
    Ok(serde_json::to_vec(mensagem)?)
}

/// Decodifica uma mensagem do servidor.
///
/// # Errors
///
/// Retorna [`ErroProtocolo`] se o payload não for uma mensagem válida.
pub fn decodificar_servidor(bytes: &[u8]) -> Result<MensagemServidor, ErroProtocolo> {
    Ok(serde_json::from_slice(bytes)?)
}

/// Codifica uma mensagem do cliente.
///
/// # Errors
///
/// Retorna [`ErroProtocolo`] se a serialização falhar.
pub fn codificar_cliente(mensagem: &MensagemCliente) -> Result<Vec<u8>, ErroProtocolo> {
    Ok(serde_json::to_vec(mensagem)?)
}

/// Decodifica uma mensagem do cliente.
///
/// # Errors
///
/// Retorna [`ErroProtocolo`] se o payload não for uma mensagem válida.
pub fn decodificar_cliente(bytes: &[u8]) -> Result<MensagemCliente, ErroProtocolo> {
    Ok(serde_json::from_slice(bytes)?)
}

#[cfg(test)]
mod testes {
    use super::{
        codificar_cliente, codificar_servidor, decodificar_cliente, decodificar_servidor,
        ComandoWire, MensagemCliente, MensagemServidor, Snapshot,
    };
    use insurgencia_sim::Mundo;

    #[test]
    fn snapshot_do_mundo_e_deterministico() {
        let mut mundo = Mundo::new();
        mundo.adicionar_jogador(1);
        mundo.adicionar_jogador(2);
        mundo.avancar_tick();
        let primeiro = Snapshot::do_mundo(&mundo);
        let segundo = Snapshot::do_mundo(&mundo);
        assert_eq!(primeiro, segundo);
        assert_eq!(primeiro.tick, mundo.tick);
        assert_eq!(primeiro.hash, mundo.hash_estado());
        assert_eq!(primeiro.jogadores.len(), 2);
    }

    #[test]
    fn mensagens_vao_e_voltam() {
        let servidor = MensagemServidor::Tick {
            snapshot: Snapshot::do_mundo(&Mundo::new()),
            comandos: vec![ComandoWire {
                peer_id: 7,
                acao: "mover".to_string(),
                seq: 1,
                request_id: 1,
                destino: Some((1.0, 0.0)),
            }],
        };
        let bytes = codificar_servidor(&servidor).expect("codifica");
        assert_eq!(decodificar_servidor(&bytes).expect("decodifica"), servidor);
        let cliente = MensagemCliente::Comando {
            acao: "mover".to_string(),
            seq: 2,
            request_id: 2,
            destino: None,
        };
        let bytes = codificar_cliente(&cliente).expect("codifica");
        assert_eq!(decodificar_cliente(&bytes).expect("decodifica"), cliente);
    }

    #[test]
    fn prova_do_token_depende_do_nonce() {
        let primeira = super::prova_token("segredo", 1);
        assert_eq!(primeira, super::prova_token("segredo", 1));
        assert_ne!(primeira, super::prova_token("segredo", 2));
        assert_ne!(primeira, super::prova_token("outro", 1));
    }

    #[test]
    fn payload_invalido_e_recusado() {
        assert!(decodificar_servidor(b"nao e json").is_err());
        assert!(decodificar_cliente(b"{}").is_err());
    }
}
