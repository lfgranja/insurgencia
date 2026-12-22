#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

//! `insurgencia-modulo`: autoria de Módulos de conteúdo (`novo`, `selar`).

use std::path::Path;
use std::process::ExitCode;

use insurgencia_modulo_cli::{novo, selar, validar, ErroModulo};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(erro) => {
            eprintln!("{erro}");
            if matches!(erro, ErroModulo::Invalido(_)) {
                ExitCode::from(1)
            } else {
                ExitCode::from(2)
            }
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
        Some("validar") => {
            let dir = args
                .get(1)
                .ok_or_else(|| ErroModulo::Uso("validar <DIR> [--json]".to_string()))?;
            let json = args.iter().any(|arg| arg == "--json");
            let resultado = validar(Path::new(dir))?;
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "valid": resultado.valido(),
                        "module_id": resultado.module_id,
                        "content_hash": resultado.content_hash,
                        "rules_hash": resultado.hash_regras,
                        "error": resultado.erro,
                    })
                );
            } else if resultado.valido() {
                println!(
                    "MODULO {} valido: {}",
                    resultado.module_id, resultado.content_hash
                );
            }
            if resultado.valido() {
                Ok(())
            } else {
                Err(ErroModulo::Invalido(
                    resultado
                        .erro
                        .clone()
                        .unwrap_or_else(|| "hash divergente".to_string()),
                ))
            }
        }
        _ => Err(ErroModulo::Uso(
            "novo <DIR> --id <module_id> | selar <DIR> | validar <DIR> [--json]".to_string(),
        )),
    }
}
