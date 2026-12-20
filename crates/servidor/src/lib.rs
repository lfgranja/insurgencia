#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

//! Servidor autoritativo e cliente de teste da fatia mínima de rede em
//! loopback (spec 100).
//!
//! O `sim` continua dono das regras: este crate apenas transporta comandos
//! validados e snapshots determinísticos por Lightyear UDP. O servidor escuta
//! em `127.0.0.1` por padrão e aceita LAN confiável via `ServidorRede::novo_em`.

pub use insurgencia_rede::protocolo;
pub mod rede;
