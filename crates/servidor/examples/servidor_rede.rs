//! Servidor de rede em loopback/LAN para prova manual (spec 100).
//!
//! Uso: `cargo run -p insurgencia-servidor --example servidor_rede -- [ticks] [jogadores] [endereco]`

use std::error::Error;
use std::time::Duration;

use insurgencia_servidor::rede::ServidorRede;

fn main() -> Result<(), Box<dyn Error>> {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let ticks: i64 = argumentos.first().map_or(Ok(120), |valor| valor.parse())?;
    let jogadores: u64 = argumentos.get(1).map_or(Ok(2), |valor| valor.parse())?;
    let endereco = argumentos
        .get(2)
        .map_or("0.0.0.0:0", String::as_str)
        .parse()?;
    let (mut servidor, ligado) = ServidorRede::novo_em(endereco, jogadores, ticks)?;
    servidor.semear();
    println!("SERVIDOR {ligado}");
    while servidor.passo() {
        std::thread::sleep(Duration::from_millis(1));
    }
    println!("FIM {}", servidor.ticks_enviados());
    Ok(())
}
