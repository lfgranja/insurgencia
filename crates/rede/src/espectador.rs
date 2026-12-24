//! Espectador de rede em thread com espelho compartilhado.
//!
//! O cliente jogável (fase 2 do plano `fatia-jogavel-rede`) precisa ler o
//! estado do servidor sem bloquear o loop de render. A thread roda o
//! [`ClienteRede`] somente-recepção (o `App` Bevy não é `Send`, então ele é
//! construído dentro da thread) e publica o espelho; o cliente Bevy lê sob lock.
//!
//! Protótipo: a leitura clona o `Mundo` inteiro e o laço dorme 1 ms; o plugin
//! Bevy dentro do app do cliente é a arquitetura final.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use insurgencia_sim::Mundo;

use crate::rede::{ClienteRede, ErroRede, FilaComandos};

/// Espectador de rede rodando em thread, com o espelho acessível ao cliente.
pub struct EspectadorCompartilhado {
    mundo: Arc<Mutex<Mundo>>,
    encerrar: Arc<AtomicBool>,
    /// Último `peer_id` atribuído pelo servidor ao link; zero antes do `BemVindo`.
    id: Arc<AtomicU64>,
    handle: Option<JoinHandle<()>>,
}

impl EspectadorCompartilhado {
    /// Conecta em `servidor` e inicia a thread de espelhamento até
    /// `ticks_alvo` (use `i64::MAX` para acompanhar a partida inteira).
    ///
    /// # Errors
    ///
    /// Retorna o [`ErroRede`] real da conexão (endereço inválido ou bind).
    pub fn novo(servidor: SocketAddr, ticks_alvo: i64) -> Result<Self, ErroRede> {
        Self::com_fila(servidor, ticks_alvo, None, None)
    }

    /// Como [`Self::novo`], mas o cliente de rede consome `fila`: a entrada
    /// externa (teclas do cliente jogável) dirige o servidor.
    ///
    /// # Errors
    ///
    /// Retorna o [`ErroRede`] real da conexão (endereço inválido ou bind).
    pub fn novo_com_fila(
        servidor: SocketAddr,
        ticks_alvo: i64,
        fila: FilaComandos,
    ) -> Result<Self, ErroRede> {
        Self::com_fila(servidor, ticks_alvo, Some(fila), None)
    }

    /// Como [`Self::novo_com_fila`], mas apresenta `hash_modulo` na `Ola`
    /// (spec 142); servidor com `exigir_hash_modulo` só aceita o link com o
    /// mesmo hash.
    ///
    /// # Errors
    ///
    /// Retorna o [`ErroRede`] real da conexão (endereço inválido ou bind).
    pub fn novo_com_fila_hash(
        servidor: SocketAddr,
        ticks_alvo: i64,
        fila: FilaComandos,
        hash_modulo: Option<String>,
    ) -> Result<Self, ErroRede> {
        Self::com_fila(servidor, ticks_alvo, Some(fila), hash_modulo)
    }

    fn com_fila(
        servidor: SocketAddr,
        ticks_alvo: i64,
        fila: Option<FilaComandos>,
        hash_modulo: Option<String>,
    ) -> Result<Self, ErroRede> {
        let mundo = Arc::new(Mutex::new(Mundo::new()));
        let encerrar = Arc::new(AtomicBool::new(false));
        let id = Arc::new(AtomicU64::new(0));
        let mundo_thread = Arc::clone(&mundo);
        let encerrar_thread = Arc::clone(&encerrar);
        let id_thread = Arc::clone(&id);
        let (pronto, aviso) = mpsc::channel::<Result<(), ErroRede>>();
        let handle = thread::spawn(move || {
            let conexao = match fila {
                Some(fila) => ClienteRede::novo_com_fila(servidor, ticks_alvo, fila),
                None => ClienteRede::novo_espectador(servidor, ticks_alvo),
            };
            let mut cliente = match conexao {
                Ok(cliente) => cliente,
                Err(erro) => {
                    pronto.send(Err(erro)).ok();
                    return;
                }
            };
            // Antes do primeiro `passo`: a `Ola` leva o hash do Módulo (spec 143).
            cliente.definir_hash_modulo(hash_modulo);
            pronto.send(Ok(())).ok();
            loop {
                let terminou = cliente.passo().is_some();
                // Publica o espelho antes do id: o cliente só troca `PeerLocal`
                // quando o snapshot já contém o jogador atribuído (spec 141).
                if let Ok(mut destino) = mundo_thread.lock() {
                    *destino = cliente.mundo().clone();
                }
                if let Some(atual) = cliente.id() {
                    id_thread.store(atual, Ordering::Relaxed);
                }
                if terminou || encerrar_thread.load(Ordering::Relaxed) {
                    break;
                }
                thread::sleep(Duration::from_millis(1));
            }
        });
        // A thread sempre envia (ou o remetente morre e `recv` retorna erro).
        match aviso.recv().unwrap_or(Err(ErroRede::EnderecoAusente)) {
            Ok(()) => Ok(Self {
                mundo,
                encerrar,
                id,
                handle: Some(handle),
            }),
            Err(erro) => {
                handle.join().ok();
                Err(erro)
            }
        }
    }

    /// `peer_id` atribuído pelo servidor ao link deste cliente (zero antes do
    /// primeiro `BemVindo`).
    #[must_use]
    pub fn id(&self) -> u64 {
        self.id.load(Ordering::Relaxed)
    }

    /// Espelho mais recente (clone consistente sob lock; `None` só com lock
    /// envenenado pela queda da thread).
    #[must_use]
    pub fn espelho(&self) -> Option<Mundo> {
        self.mundo.lock().ok().map(|mundo| mundo.clone())
    }

    /// Espera a thread terminar (alvo de ticks ou queda do link) e devolve o
    /// espelho final, sem corrida com [`Self::encerrar`].
    #[must_use]
    pub fn aguardar(mut self) -> Option<Mundo> {
        if let Some(handle) = self.handle.take() {
            handle.join().ok();
        }
        self.espelho()
    }

    /// Sinaliza a thread e espera o encerramento.
    pub fn encerrar(&mut self) {
        self.encerrar.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            handle.join().ok();
        }
    }
}

impl Drop for EspectadorCompartilhado {
    fn drop(&mut self) {
        self.encerrar();
    }
}
