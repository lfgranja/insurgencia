//! Cliente de rede para prova manual (spec 100).
//!
//! Uso: `cargo run -p insurgencia-servidor --example cliente_rede -- <endereco> [ticks]`

use std::error::Error;
use std::time::Duration;

use insurgencia_servidor::rede::ClienteRede;

fn main() -> Result<(), Box<dyn Error>> {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let destino = argumentos
        .first()
        .ok_or("informe o endereco do servidor")?
        .parse()?;
    let ticks: i64 = argumentos.get(1).map_or(Ok(120), |valor| valor.parse())?;
    let mut cliente = ClienteRede::novo(destino, ticks, false)?;
    loop {
        if let Some(resultado) = cliente.passo() {
            println!(
                "CLIENTE id={} ticks={} divergiu={:?} convergiu={}",
                resultado.id,
                resultado.ticks,
                resultado.divergiu,
                resultado.convergiu()
            );
            if !resultado.convergiu() {
                std::process::exit(1);
            }
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}
