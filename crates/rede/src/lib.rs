#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

//! Camada de rede compartilhada da Insurgência: protocolo (e, nas fases
//! seguintes, a conexão cliente/servidor).
//!
//! O `sim` continua dono das regras: esta camada apenas transporta comandos
//! validados e snapshots determinísticos.

pub mod espectador;
pub mod protocolo;
pub mod rede;
