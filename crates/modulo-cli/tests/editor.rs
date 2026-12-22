#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

//! Testes de integração da ferramenta de Módulos (`novo`/`selar`).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use insurgencia_contratos::manifesto::conferir_modulo;
use insurgencia_contratos::PROTOCOL_VERSION;
use insurgencia_modulo_cli::{novo, selar, selo_conteudo, ErroModulo};

static CONTADOR: AtomicU64 = AtomicU64::new(0);

fn dir_temporario(nome: &str) -> PathBuf {
    let unico = CONTADOR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "insurgencia-modulo-cli-{}-{unico}-{nome}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn hash_das_regras(dir: &Path) -> String {
    let regras = fs::read(dir.join("regras.cfg")).expect("regras.cfg");
    selo_conteudo(&regras).0
}

#[test]
fn novo_cria_modulo_valido_e_selado() {
    let dir = dir_temporario("novo");
    let modulo = novo(&dir, "insurgencia.teste").expect("novo");
    assert_eq!(modulo.module_id, "insurgencia.teste");
    for arquivo in ["module.json", "regras.cfg", "mapa.json", "personagens.json"] {
        assert!(dir.join(arquivo).is_file(), "{arquivo} ausente");
    }
    let texto = fs::read_to_string(dir.join("module.json")).expect("module.json");
    let hash = hash_das_regras(&dir);
    let conferido = conferir_modulo(&texto, PROTOCOL_VERSION, Some(&hash)).expect("confere");
    assert_eq!(conferido.content_hash, hash);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn selar_recalcula_apos_mudanca_de_regras() {
    let dir = dir_temporario("selar");
    let inicial = novo(&dir, "insurgencia.teste").expect("novo");
    let mut regras = fs::read_to_string(dir.join("regras.cfg")).expect("regras.cfg");
    regras.push_str("sync_window_seconds = 5.0\n");
    fs::write(dir.join("regras.cfg"), &regras).expect("grava regras");
    let selado = selar(&dir).expect("selar");
    assert_ne!(selado.content_hash, inicial.content_hash);
    assert_eq!(selado.content_hash, hash_das_regras(&dir));
    let texto = fs::read_to_string(dir.join("module.json")).expect("module.json");
    let valor: serde_json::Value = serde_json::from_str(&texto).expect("json");
    assert_eq!(valor["content_bytes"], regras.len());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn selar_preserva_campos_desconhecidos() {
    let dir = dir_temporario("preserva");
    novo(&dir, "insurgencia.teste").expect("novo");
    let caminho = dir.join("module.json");
    let mut valor: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&caminho).expect("module.json")).expect("json");
    valor["autor"] = serde_json::json!("comunidade");
    fs::write(
        &caminho,
        serde_json::to_string_pretty(&valor).expect("json"),
    )
    .expect("grava");
    selar(&dir).expect("selar");
    let depois: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&caminho).expect("module.json")).expect("json");
    assert_eq!(depois["autor"], "comunidade");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn selar_modulo_de_exemplo_mantem_o_hash() {
    let origem = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../modulos/exemplo");
    let dir = dir_temporario("exemplo");
    fs::create_dir_all(&dir).expect("dir");
    for arquivo in ["module.json", "regras.cfg"] {
        fs::copy(origem.join(arquivo), dir.join(arquivo)).expect("copia");
    }
    let antes = hash_das_regras(&dir);
    let modulo = selar(&dir).expect("selar exemplo");
    assert_eq!(modulo.content_hash, antes);
    assert_eq!(modulo.module_id, "insurgencia.exemplo");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn selar_recusa_diretorio_sem_manifesto() {
    let dir = dir_temporario("vazio");
    fs::create_dir_all(&dir).expect("dir");
    assert!(matches!(selar(&dir), Err(ErroModulo::Io(_))));
    let _ = fs::remove_dir_all(&dir);
}
