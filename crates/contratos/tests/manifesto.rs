#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

use insurgencia_contratos::manifesto::{
    conferir, conferir_modulo, validar_formato, validar_modulo, ErroCompatibilidade,
    ManifestoCompatibilidade, REGRAS_AUSENTES,
};
use insurgencia_contratos::{
    MODULO_ID, PROTOCOL_VERSION, REJEICAO_HASH, REJEICAO_MANIFESTO, REJEICAO_MODULO,
    REJEICAO_VERSAO,
};
use serde_json::{json, Value};

const CONTEUDO_HASH: &str = "b2c11e6d84ac9db0ff4698343a3d47132e34f5e54d2f5b7f54c0d6374d4cd746";

fn manifesto_original() -> Value {
    json!({
        "manifest_version": "1.0.0",
        "protocol_version": PROTOCOL_VERSION,
        "module_id": MODULO_ID,
        "content_hash": CONTEUDO_HASH,
        "checked_at": "2026-11-19T00:00:00Z",
        "tool_version": "4.7.2.stable.official",
    })
}

fn codigo_falha(resultado: Result<ManifestoCompatibilidade, ErroCompatibilidade>) -> &'static str {
    match resultado {
        Err(erro) => erro.codigo(),
        Ok(_) => panic!("era esperada uma recusa de compatibilidade"),
    }
}

#[test]
fn manifesto_original_aceito() {
    let json = manifesto_original().to_string();
    let resultado = conferir(&json, MODULO_ID, PROTOCOL_VERSION, Some(CONTEUDO_HASH));
    let manifesto = match resultado {
        Ok(manifesto) => manifesto,
        Err(erro) => panic!("manifesto original deveria ser aceito: {erro}"),
    };

    assert_eq!(manifesto.manifest_version, "1.0.0");
    assert_eq!(manifesto.protocol_version, PROTOCOL_VERSION);
    assert_eq!(manifesto.module_id, MODULO_ID);
    assert_eq!(manifesto.content_hash, CONTEUDO_HASH);
    assert_eq!(manifesto.checked_at, "2026-11-19T00:00:00Z");
    assert_eq!(manifesto.tool_version, "4.7.2.stable.official");
}

#[test]
fn manifesto_ausente_recusado() {
    assert_eq!(
        codigo_falha(conferir(
            "",
            MODULO_ID,
            PROTOCOL_VERSION,
            Some(CONTEUDO_HASH)
        )),
        REJEICAO_MANIFESTO
    );
    assert_eq!(
        codigo_falha(conferir(
            "{}",
            MODULO_ID,
            PROTOCOL_VERSION,
            Some(CONTEUDO_HASH)
        )),
        "MANIFEST_INVALID"
    );
    assert!(matches!(
        validar_formato("null"),
        Err(ErroCompatibilidade::ManifestoInvalido)
    ));

    let mut hash_curto = manifesto_original();
    hash_curto["content_hash"] =
        json!("000000000000000000000000000000000000000000000000000000000000000");
    assert_eq!(
        codigo_falha(conferir(
            &hash_curto.to_string(),
            MODULO_ID,
            PROTOCOL_VERSION,
            Some(CONTEUDO_HASH)
        )),
        REJEICAO_MANIFESTO
    );
}

#[test]
fn campo_checked_at_removido_recusado() {
    let incompleto = json!({
        "manifest_version": "1.0.0",
        "protocol_version": PROTOCOL_VERSION,
        "module_id": MODULO_ID,
        "content_hash": CONTEUDO_HASH,
        "tool_version": "4.7.2.stable.official",
    });
    assert_eq!(
        codigo_falha(conferir(
            &incompleto.to_string(),
            MODULO_ID,
            PROTOCOL_VERSION,
            Some(CONTEUDO_HASH)
        )),
        REJEICAO_MANIFESTO
    );
}

#[test]
fn divergencia_de_versao_falha() {
    let mut divergente = manifesto_original();
    divergente["protocol_version"] = json!(u32::from(PROTOCOL_VERSION) + 1);
    assert_eq!(
        codigo_falha(conferir(
            &divergente.to_string(),
            MODULO_ID,
            PROTOCOL_VERSION,
            Some(CONTEUDO_HASH)
        )),
        REJEICAO_VERSAO
    );

    // Versão é verificada antes do módulo: prevalece mesmo com module_id divergente.
    divergente["module_id"] = json!("");
    assert_eq!(
        codigo_falha(conferir(
            &divergente.to_string(),
            MODULO_ID,
            PROTOCOL_VERSION,
            Some(CONTEUDO_HASH)
        )),
        REJEICAO_VERSAO
    );
}

#[test]
fn divergencia_de_hash_falha() {
    let hash_errado = "0000000000000000000000000000000000000000000000000000000000000000";
    let mut divergente = manifesto_original();
    divergente["content_hash"] = json!(hash_errado);
    assert_eq!(
        codigo_falha(conferir(
            &divergente.to_string(),
            MODULO_ID,
            PROTOCOL_VERSION,
            Some(CONTEUDO_HASH)
        )),
        REJEICAO_HASH
    );
}

#[test]
fn modulo_ausente_falha() {
    let mut sem_modulo = manifesto_original();
    sem_modulo["module_id"] = json!("");
    assert_eq!(
        codigo_falha(conferir(
            &sem_modulo.to_string(),
            MODULO_ID,
            PROTOCOL_VERSION,
            Some(CONTEUDO_HASH)
        )),
        REJEICAO_MODULO
    );
}

#[test]
fn arquivo_de_regras_ausente_falha() {
    assert_eq!(REGRAS_AUSENTES, "REGRAS_AUSENTES");
    let json = manifesto_original().to_string();
    assert_eq!(
        codigo_falha(conferir(&json, MODULO_ID, PROTOCOL_VERSION, None)),
        REGRAS_AUSENTES
    );
}

/// `module.json` mínimo válido do Módulo externo.
const MODULO_JSON: &str = r#"{
    "contract_version": "1.0.0",
    "module_id": "insurgencia.exemplo",
    "display_name": "Módulo de exemplo",
    "protocol_version": 1,
    "content_hash": "b2c11e6d84ac9db0ff4698343a3d47132e34f5e54d2f5b7f54c0d6374d4cd746",
    "content_files": ["module.json", "regras.cfg"],
    "rules": "regras.cfg"
}"#;

#[test]
fn modulo_externo_valido_e_aceito() {
    let modulo = validar_modulo(MODULO_JSON).expect("módulo válido");
    assert_eq!(modulo.module_id, "insurgencia.exemplo");
    assert_eq!(modulo.protocol_version, PROTOCOL_VERSION);
    assert_eq!(modulo.rules, "regras.cfg");
    assert_eq!(modulo.content_files.len(), 2);
}

#[test]
fn modulo_externo_recusa_formato_e_campos_obrigatorios() {
    for invalido in [
        "não é json",
        "[]",
        r#"{"module_id": "x"}"#,
        r#"{"contract_version": "1.0.0", "module_id": "x", "display_name": "x", "protocol_version": "um", "content_hash": "h", "content_files": [], "rules": "r"}"#,
        r#"{"contract_version": "1.0.0", "module_id": "x", "display_name": "x", "protocol_version": 300, "content_hash": "h", "content_files": [], "rules": "r"}"#,
        r#"{"contract_version": "1.0.0", "module_id": "x", "display_name": "x", "protocol_version": 1, "content_hash": "h", "content_files": [1], "rules": "r"}"#,
    ] {
        assert_eq!(
            validar_modulo(invalido),
            Err(ErroCompatibilidade::ManifestoInvalido),
            "caso: {invalido}"
        );
    }
}

#[test]
fn modulo_externo_recusa_rules_que_nao_e_nome_de_arquivo() {
    // O servidor lê as regras com `diretório.join(rules)`: qualquer caminho
    // que escape do diretório do Módulo é recusado na validação.
    for rules in [
        "",
        "/etc/hostname",
        "../regras.cfg",
        "sub/regras.cfg",
        ".",
        "..",
    ] {
        let json = MODULO_JSON.replace(
            "\"rules\": \"regras.cfg\"",
            &format!("\"rules\": \"{rules}\""),
        );
        assert_eq!(
            validar_modulo(&json),
            Err(ErroCompatibilidade::ManifestoInvalido),
            "rules: {rules:?}"
        );
    }
}

#[test]
fn modulo_externo_confere_versao_e_hash() {
    let hash = "b2c11e6d84ac9db0ff4698343a3d47132e34f5e54d2f5b7f54c0d6374d4cd746";
    assert_eq!(
        conferir_modulo(MODULO_JSON, PROTOCOL_VERSION + 1, Some(hash)),
        Err(ErroCompatibilidade::VersaoProtocoloDivergente)
    );
    assert_eq!(
        conferir_modulo(MODULO_JSON, PROTOCOL_VERSION, None),
        Err(ErroCompatibilidade::RegrasAusentes)
    );
    assert_eq!(
        conferir_modulo(MODULO_JSON, PROTOCOL_VERSION, Some("outro")),
        Err(ErroCompatibilidade::HashModuloDivergente)
    );
    // Hash malformado é recusado antes da presença das regras (`None`).
    let malformado = MODULO_JSON.replace(hash, "abc");
    assert_eq!(
        conferir_modulo(&malformado, PROTOCOL_VERSION, None),
        Err(ErroCompatibilidade::ManifestoInvalido)
    );
    assert!(conferir_modulo(MODULO_JSON, PROTOCOL_VERSION, Some(hash)).is_ok());
}
