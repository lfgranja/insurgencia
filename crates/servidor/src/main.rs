#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

//! Servidor headless determinístico do Núcleo Insurgência.
//!
//! Lê comandos da `stdin`, alimenta o `insurgencia-sim` e emite o hash canônico
//! do estado a cada tick, sem relógio, rede, aleatoriedade ou janela.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::io::{self, BufRead, BufWriter, Write};
use std::process::ExitCode;

use insurgencia_sim::{
    acao_exige_destino, CodigoRecusa, Comando, Mundo, ValidacaoComandos, ACOES_PERMITIDAS,
};

/// Comando validado na fronteira da `stdin`, antes do agendamento no `Mundo`.
#[derive(Clone, Debug, PartialEq)]
struct LinhaComando {
    /// Identificador do par que enviou o comando.
    peer_id: u64,
    /// Ação solicitada.
    acao: String,
    /// Sequencial monotônico do comando.
    seq: i64,
    /// Identificador de requisição monotônico do comando.
    request_id: i64,
    /// Destino opcional, exigido por ações que dependem de posição.
    destino: Option<(f64, f64)>,
}

/// Analisa os argumentos da linha de comando.
///
/// Formas aceitas: `--ticks N` e `--ticks N --modulo DIR` (nesta ordem).
///
/// # Errors
///
/// Retorna uma mensagem estável quando a forma não é uma das aceitas ou
/// quando `N` não é um inteiro positivo.
fn analisar_argumentos(args: &[String]) -> Result<(usize, Option<String>), String> {
    let formato = |args: &[String]| {
        args.len() >= 2
            && args[0] == "--ticks"
            && (args.len() == 2 || (args.len() == 4 && args[2] == "--modulo"))
    };
    if !formato(args) {
        return Err("uso: insurgencia-servidor --ticks N (N > 0) [--modulo DIR]".to_string());
    }
    let ticks: usize = args[1]
        .parse()
        .map_err(|_| "argumento --ticks inválido: N deve ser positivo".to_string())?;
    if ticks == 0 {
        return Err("argumento --ticks inválido: N deve ser maior que zero".to_string());
    }
    let modulo = if args.len() == 4 {
        if args[3].is_empty() {
            return Err("argumento --modulo inválido: DIR não pode ser vazio".to_string());
        }
        Some(args[3].clone())
    } else {
        None
    };
    Ok((ticks, modulo))
}

/// Carrega um Módulo externo do diretório `dir`, lendo `module.json` e o
/// arquivo de regras declarado, e imprime o relatório estável em `stderr`.
///
/// O arquivo de regras é resolvido dentro do diretório canônico do Módulo:
/// symlink ou caminho que escape dele é recusado.
///
/// # Errors
///
/// Retorna uma mensagem estável quando o `module.json` não pode ser lido ou
/// quando o contrato recusa o Módulo (hash, versão, formato, regras).
fn carregar_modulo_externo(dir: &str) -> Result<(), String> {
    let caminho = std::path::Path::new(dir);
    let json = std::fs::read_to_string(caminho.join("module.json"))
        .map_err(|erro| format!("modulo: falha ao ler module.json: {erro}"))?;
    let raiz = std::fs::canonicalize(caminho)
        .map_err(|erro| format!("modulo: falha ao canonicalizar diretório: {erro}"))?;
    let modulo = insurgencia_sim::carregar_modulo(&json, |regras| {
        let alvo = std::fs::canonicalize(raiz.join(regras))?;
        if !alvo.starts_with(&raiz) {
            return Err(std::io::Error::other("regras fora do diretório do Módulo"));
        }
        std::fs::read(alvo)
    })
    .map_err(|erro| format!("modulo: {}", insurgencia_sim::codigo_erro_modulo(&erro)))?;
    eprintln!(
        "modulo: {} contrato={} protocolo={} arquivos={} hash=ok",
        escapar(&modulo.module_id),
        escapar(&modulo.contract_version),
        modulo.protocol_version,
        modulo.content_files.len()
    );
    Ok(())
}

/// Escapa caracteres de controle de texto vindo do Módulo (não confiável).
fn escapar(texto: &str) -> String {
    texto.chars().flat_map(char::escape_default).collect()
}

/// Analisa uma coordenada `f64` finita.
///
/// # Errors
///
/// Retorna uma mensagem com o número da linha quando o texto não representa
/// um número finito.
fn analisar_coordenada(texto: &str, campo: &str, numero: usize) -> Result<f64, String> {
    let valor: f64 = texto
        .parse()
        .map_err(|_| format!("linha {numero}: {campo} inválido"))?;
    if valor.is_finite() {
        Ok(valor)
    } else {
        Err(format!("linha {numero}: {campo} inválido"))
    }
}

/// Analisa uma linha da `stdin` em um comando, ignorando linhas em branco.
///
/// # Errors
///
/// Retorna uma mensagem estável com o número da linha, 1-based, quando a
/// aridade, os números ou o nome da ação são inválidos.
fn analisar_linha(linha: &str, numero: usize) -> Result<Option<LinhaComando>, String> {
    let partes: Vec<&str> = linha.split_whitespace().collect();
    if partes.is_empty() {
        return Ok(None);
    }
    let erro = |mensagem: &str| format!("linha {numero}: {mensagem}");
    if partes.len() != 4 && partes.len() != 6 {
        return Err(erro("esperado 'peer_id acao seq request_id [x y]'"));
    }
    let peer_id: u64 = partes[0].parse().map_err(|_| erro("peer_id inválido"))?;
    let acao = partes[1];
    if !ACOES_PERMITIDAS.contains(&acao) {
        return Err(erro(&format!("ação desconhecida: {acao}")));
    }
    let seq: i64 = partes[2].parse().map_err(|_| erro("seq inválido"))?;
    let request_id: i64 = partes[3].parse().map_err(|_| erro("request_id inválido"))?;
    let exige_destino = acao_exige_destino(acao);
    let destino = match (exige_destino, partes.len()) {
        (true, 6) => {
            let x = analisar_coordenada(partes[4], "x", numero)?;
            let y = analisar_coordenada(partes[5], "y", numero)?;
            Some((x, y))
        }
        (true, _) => return Err(erro("ação exige coordenadas x e y")),
        (false, 4) => None,
        (false, _) => return Err(erro("ação não aceita coordenadas")),
    };
    Ok(Some(LinhaComando {
        peer_id,
        acao: acao.to_string(),
        seq,
        request_id,
        destino,
    }))
}

/// Lê toda a `stdin` e analisa os comandos na ordem das linhas.
///
/// # Errors
///
/// Retorna uma mensagem estável se a leitura falhar ou se alguma linha for
/// inválida; nenhum comando é entregue ao `Mundo` nesse caso. Cada comando
/// conserva o número da linha, 1-based, para a recusa da validação.
fn ler_comandos() -> Result<Vec<(usize, LinhaComando)>, String> {
    let entrada = io::stdin();
    let mut comandos = Vec::new();
    for (indice, linha) in entrada.lock().lines().enumerate() {
        let linha = linha.map_err(|erro| format!("falha ao ler stdin: {erro}"))?;
        if let Some(comando) = analisar_linha(&linha, indice + 1)? {
            comandos.push((indice + 1, comando));
        }
    }
    Ok(comandos)
}

/// Valida um comando com o núcleo antes do agendamento, usando a visão local
/// de `seq`/`request_id` do lote para detectar replays entre comandos da mesma
/// linha do tempo. O estado do `Mundo` é restaurado antes de retornar.
///
/// # Errors
///
/// Retorna `linha N: <CodigoRecusa>` quando o núcleo recusa o comando ou o par
/// não está presente no mundo; nenhum comando é agendado nesse caso.
fn validar_comando(
    mundo: &mut Mundo,
    monotonicos: &BTreeMap<u64, (i64, i64)>,
    numero: usize,
    comando: &LinhaComando,
) -> Result<(), String> {
    let original = mundo
        .jogadores
        .get(&comando.peer_id)
        .map(|jogador| (jogador.seq, jogador.request_id))
        .ok_or_else(|| format!("linha {numero}: {}", CodigoRecusa::PeerNaoAutorizado))?;
    let base = match monotonicos.get(&comando.peer_id) {
        Some(&valores) => valores,
        None => original,
    };
    if let Some(jogador) = mundo.jogadores.get_mut(&comando.peer_id) {
        jogador.seq = base.0;
        jogador.request_id = base.1;
    }
    let resultado = ValidacaoComandos::validar(
        mundo,
        comando.peer_id,
        &comando.acao,
        comando.seq,
        comando.request_id,
        comando.destino,
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&comando.peer_id) {
        jogador.seq = original.0;
        jogador.request_id = original.1;
    }
    resultado.map_err(|codigo| format!("linha {numero}: {codigo}"))
}

/// Executa o ciclo headless completo, da argumentação ao hash final.
///
/// # Errors
///
/// Propaga falhas de argumentos, de leitura da `stdin`, de validação e de
/// escrita na `stdout`.
fn executar() -> Result<(), String> {
    let args = env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_| "argumento inválido: texto não UTF-8".to_string())
        })
        .collect::<Result<Vec<String>, String>>()?;
    let (ticks, modulo) = analisar_argumentos(&args)?;
    if let Some(dir) = modulo.as_deref() {
        carregar_modulo_externo(dir)?;
    }
    let comandos = ler_comandos()?;
    let mut mundo = Mundo::new();

    let peers: BTreeSet<u64> = comandos
        .iter()
        .map(|(_, comando)| comando.peer_id)
        .collect();
    for peer_id in peers {
        mundo.adicionar_jogador(peer_id);
    }
    let mut monotonicos: BTreeMap<u64, (i64, i64)> = BTreeMap::new();
    for (numero, comando) in comandos {
        validar_comando(&mut mundo, &monotonicos, numero, &comando)?;
        monotonicos.insert(comando.peer_id, (comando.seq, comando.request_id));
        mundo.agendar_comando(Comando {
            peer_id: comando.peer_id,
            acao: comando.acao,
            seq: comando.seq,
            request_id: comando.request_id,
            destino: comando.destino,
        });
    }

    let stdout = io::stdout();
    let mut saida = BufWriter::new(stdout.lock());
    for tick in 0..ticks {
        writeln!(saida, "{tick}\t{}", mundo.hash_estado())
            .map_err(|erro| format!("falha ao escrever stdout: {erro}"))?;
        mundo.avancar_tick();
    }
    saida
        .flush()
        .map_err(|erro| format!("falha ao escrever stdout: {erro}"))?;
    Ok(())
}

fn main() -> ExitCode {
    match executar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(mensagem) => {
            eprintln!("{mensagem}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod testes {
    use super::{analisar_argumentos, analisar_linha, LinhaComando};

    #[test]
    fn argumentos_validos() {
        let args = vec!["--ticks".to_string(), "3".to_string()];
        assert_eq!(analisar_argumentos(&args), Ok((3, None)));
        let com_modulo = vec![
            "--ticks".to_string(),
            "2".to_string(),
            "--modulo".to_string(),
            "modulos/exemplo".to_string(),
        ];
        assert_eq!(
            analisar_argumentos(&com_modulo),
            Ok((2, Some("modulos/exemplo".to_string())))
        );
        let modulo_fora_de_ordem = vec![
            "--modulo".to_string(),
            "modulos/exemplo".to_string(),
            "--ticks".to_string(),
            "2".to_string(),
        ];
        assert!(analisar_argumentos(&modulo_fora_de_ordem).is_err());
    }

    #[test]
    fn argumentos_invalidos() {
        let ausente: Vec<String> = Vec::new();
        assert!(analisar_argumentos(&ausente).is_err());
        let zero = vec!["--ticks".to_string(), "0".to_string()];
        assert!(analisar_argumentos(&zero).is_err());
        let negativo = vec!["--ticks".to_string(), "-1".to_string()];
        assert!(analisar_argumentos(&negativo).is_err());
        let nao_inteiro = vec!["--ticks".to_string(), "abc".to_string()];
        assert!(analisar_argumentos(&nao_inteiro).is_err());
        let extra = vec!["--ticks".to_string(), "1".to_string(), "extra".to_string()];
        assert!(analisar_argumentos(&extra).is_err());
        let desconhecido = vec!["--ticks=1".to_string()];
        assert!(analisar_argumentos(&desconhecido).is_err());
    }

    #[test]
    fn linha_valida_com_coordenadas() {
        let esperado = Ok(Some(LinhaComando {
            peer_id: 7,
            acao: "mover".to_string(),
            seq: 1,
            request_id: 2,
            destino: Some((3.5, -4.0)),
        }));
        assert_eq!(analisar_linha("7 mover 1 2 3.5 -4", 1), esperado);
    }

    #[test]
    fn linha_valida_sem_coordenadas() {
        let esperado = Ok(Some(LinhaComando {
            peer_id: 8,
            acao: "sinalizar_sincronia".to_string(),
            seq: 4,
            request_id: 5,
            destino: None,
        }));
        assert_eq!(analisar_linha("8 sinalizar_sincronia 4 5", 2), esperado);
    }

    #[test]
    fn linha_em_branco_ignorada() {
        assert_eq!(analisar_linha(" \t  ", 1), Ok(None));
    }

    #[test]
    fn linhas_invalidas() {
        assert!(analisar_linha("7 voar 1 2", 1).is_err());
        assert!(analisar_linha("x mover 1 2 3 4", 1).is_err());
        assert!(analisar_linha("7 mover a 2 3 4", 1).is_err());
        assert!(analisar_linha("7 mover 1 2", 1).is_err());
        assert!(analisar_linha("7 coletar_materiais 1 2 3", 1).is_err());
        assert!(analisar_linha("7 sinalizar_sincronia 1 2 3 4", 1).is_err());
        assert!(analisar_linha("7 mover 1 2 3 4 5", 1).is_err());
        assert!(analisar_linha("7 mover 1 2 NaN 4", 1).is_err());
        assert!(analisar_linha("7 mover 1 2 inf 4", 1).is_err());
    }
}
