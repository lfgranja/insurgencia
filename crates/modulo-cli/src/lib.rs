#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

//! Ferramentas de autoria de Módulos de conteúdo do Núcleo Insurgência.
//!
//! `novo` cria um Módulo mínimo válido; `selar` recalcula `content_hash` e
//! `content_bytes` a partir do arquivo de regras e confere o resultado contra
//! o contrato (`conferir_modulo`), sem serviço externo.

use std::fs;
use std::path::Path;

use insurgencia_contratos::manifesto::{
    conferir_modulo, validar_modulo, ErroCompatibilidade, ModuloExterno,
};
use insurgencia_contratos::PROTOCOL_VERSION;
use sha2::{Digest, Sha256};

/// Versão do contrato do Módulo gravada por `novo`.
pub const CONTRACT_VERSION: &str = "1.0.0";

/// Nome do arquivo de regras padrão de um Módulo novo.
pub const REGRAS_PADRAO: &str = "regras.cfg";

/// Erros da ferramenta de Módulos.
#[derive(Debug, thiserror::Error)]
pub enum ErroModulo {
    /// Falha de I/O no diretório do Módulo.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    /// `module.json` ausente, mal-formado ou incompatível com o contrato.
    #[error("manifesto: {0}")]
    Manifesto(#[from] ErroCompatibilidade),
    /// JSON mal-formado ao reescrever o manifesto.
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    /// Uso incorreto da linha de comando.
    #[error("uso: {0}")]
    Uso(String),
}

/// Calcula `(sha256 hexadecimal, bytes)` de um conteúdo.
#[must_use]
pub fn selo_conteudo(conteudo: &[u8]) -> (String, u64) {
    let bytes = u64::try_from(conteudo.len()).unwrap_or(u64::MAX);
    (format!("{:x}", Sha256::digest(conteudo)), bytes)
}

/// Cria em `dir` um Módulo mínimo válido com o identificador `module_id`.
///
/// Gera `regras.cfg` (cabeçalho mínimo), `mapa.json` (`{}`),
/// `personagens.json` (`[]`) e `module.json` já selado.
///
/// # Errors
/// Devolve [`ErroModulo::Uso`] com `module_id` vazio ou [`ErroModulo::Io`]
/// quando o diretório ou os arquivos não puderem ser criados.
pub fn novo(dir: &Path, module_id: &str) -> Result<ModuloExterno, ErroModulo> {
    if module_id.trim().is_empty() {
        return Err(ErroModulo::Uso("module_id nao pode ser vazio".to_string()));
    }
    fs::create_dir_all(dir)?;
    let regras = format!(
        "; Regras do Módulo {module_id} - Núcleo MIT, sem serviço externo obrigatório.\n"
    );
    fs::write(dir.join(REGRAS_PADRAO), &regras)?;
    fs::write(dir.join("mapa.json"), "{}\n")?;
    fs::write(dir.join("personagens.json"), "[]\n")?;
    let (hash, bytes) = selo_conteudo(regras.as_bytes());
    let manifesto = serde_json::json!({
        "contract_version": CONTRACT_VERSION,
        "module_id": module_id,
        "display_name": module_id,
        "protocol_version": PROTOCOL_VERSION,
        "content_hash": hash,
        "content_bytes": bytes,
        "content_files": ["module.json", "mapa.json", "personagens.json", REGRAS_PADRAO],
        "map": "mapa.json",
        "characters": "personagens.json",
        "rules": REGRAS_PADRAO,
        "assets": [],
    });
    let texto = serde_json::to_string_pretty(&manifesto)? + "\n";
    let conferido = conferir_modulo(&texto, PROTOCOL_VERSION, Some(&hash))?;
    fs::write(dir.join("module.json"), texto)?;
    Ok(conferido)
}

/// Recalcula `content_hash`/`content_bytes` de `dir/module.json` a partir do
/// arquivo de regras e confere pelo contrato antes de gravar.
///
/// Preserva os demais campos do manifesto (inclusive desconhecidos) e grava as
/// chaves em ordem canônica (`BTreeMap`).
///
/// # Errors
/// Devolve [`ErroModulo::Io`] se o manifesto ou as regras faltarem,
/// [`ErroModulo::Manifesto`] se o contrato recusar o manifesto ou o hash e
/// [`ErroModulo::Json`] se o manifesto não for JSON.
pub fn selar(dir: &Path) -> Result<ModuloExterno, ErroModulo> {
    let caminho = dir.join("module.json");
    let texto = fs::read_to_string(&caminho)?;
    let modulo = validar_modulo(&texto)?;
    let regras = fs::read(dir.join(&modulo.rules))?;
    let (hash, bytes) = selo_conteudo(&regras);
    let mut valor: serde_json::Value = serde_json::from_str(&texto)?;
    let objeto = valor
        .as_object_mut()
        .ok_or(ErroModulo::Uso("module.json nao e um objeto".to_string()))?;
    objeto.insert("content_hash".to_string(), serde_json::json!(hash));
    objeto.insert("content_bytes".to_string(), serde_json::json!(bytes));
    let novo_texto = serde_json::to_string_pretty(&valor)? + "\n";
    let conferido = conferir_modulo(&novo_texto, PROTOCOL_VERSION, Some(&hash))?;
    fs::write(&caminho, novo_texto)?;
    Ok(conferido)
}
