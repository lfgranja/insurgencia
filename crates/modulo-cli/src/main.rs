#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

//! `insurgencia-modulo`: autoria de Módulos de conteúdo (`novo`, `selar`).

use std::path::Path;
use std::process::ExitCode;

use insurgencia_modulo_cli::{novo, selar, ErroModulo};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(erro) => {
            eprintln!("{erro}");
            ExitCode::from(2)
        }
    }
}

fn executar(args: &[String]) -> Result<(), ErroModulo> {
    match args.first().map(String::as_str) {
        Some("novo") => {
            let dir = args
                .get(1)
                .ok_or_else(|| ErroModulo::Uso("novo <DIR> --id <module_id>".to_string()))?;
            let id = args
                .iter()
                .position(|arg| arg == "--id")
                .and_then(|indice| args.get(indice + 1))
                .ok_or_else(|| ErroModulo::Uso("novo <DIR> --id <module_id>".to_string()))?;
            let modulo = novo(Path::new(dir), id)?;
            println!("MODULO {} criado em {dir}", modulo.module_id);
            Ok(())
        }
        Some("selar") => {
            let dir = args
                .get(1)
                .ok_or_else(|| ErroModulo::Uso("selar <DIR>".to_string()))?;
            let modulo = selar(Path::new(dir))?;
            println!(
                "MODULO {} selado: {}",
                modulo.module_id, modulo.content_hash
            );
            Ok(())
        }
        _ => Err(ErroModulo::Uso(
            "novo <DIR> --id <module_id> | selar <DIR>".to_string(),
        )),
    }
}
