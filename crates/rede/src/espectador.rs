//! Espectador de rede em thread com espelho compartilhado.
//!
//! O cliente jogável (fase 2 do plano `fatia-jogavel-rede`) precisa ler o
//! estado do servidor sem bloquear o loop de render. A thread roda o
//! [`ClienteRede`] somente-recepção (o `App` Bevy não é `Send`, então ele é
//! construído dentro da thread) e publica o espelho; o cliente Bevy lê sob lock.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use insurgencia_sim::Mundo;

use crate::rede::{ClienteRede, ErroRede};

/// Espectador de rede rodando em thread, com o espelho acessível ao cliente.
pub struct EspectadorCompartilhado {
    mundo: Arc<Mutex<Mundo>>,
    encerrar: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl EspectadorCompartilhado {
    /// Conecta em `servidor` e inicia a thread de espelhamento até
    /// `ticks_alvo` (use `i64::MAX` para acompanhar a partida inteira).
    ///
    /// # Errors
    ///
    /// Retorna [`ErroRede`] se o endereço de loopback for inválido.
    pub fn novo(servidor: SocketAddr, ticks_alvo: i64) -> Result<Self, ErroRede> {
        let mundo = Arc::new(Mutex::new(Mundo::new()));
        let encerrar = Arc::new(AtomicBool::new(false));
        let mundo_thread = Arc::clone(&mundo);
        let encerrar_thread = Arc::clone(&encerrar);
        let (pronto, aviso) = mpsc::channel();
        let handle = thread::spawn(move || {
            let Ok(mut cliente) = ClienteRede::novo_espectador(servidor, ticks_alvo) else {
                pronto.send(false).ok();
                return;
            };
            pronto.send(true).ok();
            loop {
                let terminou = cliente.passo().is_some();
                if let Ok(mut destino) = mundo_thread.lock() {
                    *destino = cliente.mundo().clone();
                }
                if terminou || encerrar_thread.load(Ordering::Relaxed) {
                    break;
                }
                thread::sleep(Duration::from_millis(1));
            }
        });
        if matches!(aviso.recv(), Ok(true)) {
            Ok(Self {
                mundo,
                encerrar,
                handle: Some(handle),
            })
        } else {
            handle.join().ok();
            Err(ErroRede::EnderecoAusente)
        }
    }

    /// Espelho mais recente (clone consistente sob lock).
    #[must_use]
    pub fn espelho(&self) -> Option<Mundo> {
        self.mundo.lock().ok().map(|mundo| mundo.clone())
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
