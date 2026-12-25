#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

use insurgencia_sim::{
    acao_exige_destino, carregar_modulo, codigo_erro_modulo, Barreira, CodigoRecusa, Comando,
    ErroCompatibilidade, ErroModulo, Funcao, Mundo, Ponte, PosturaAgricola, ResultadoPartida,
    ValidacaoComandos, ABSORCAO_ESCUDO, ACOES_PERMITIDAS, ALCANCE_ANALISE_MATERIALISTA_M,
    ALCANCE_ARMADILHA_M, ALCANCE_ATAQUE_PNJ_M, ALCANCE_CARGA_M, ALCANCE_DELTA_M,
    ALCANCE_DISCURSO_M, ALCANCE_ESCUDO_M, ALCANCE_GREVE_M, ALCANCE_LINHA_DEFESA_M,
    ALCANCE_MONOPOLIO_M, ALCANCE_PLANO_M, ALCANCE_RECURSO_NATURAL_M, ALCANCE_RUMORES_M,
    ALCANCE_SABOTAGEM_M, BONUS_DANO_ANALISE_PERCENT, CICLOS_ESTOQUE_PONTO, CONTRIBUICAO_NO,
    CUSTO_ANALISE_MATERIALISTA, CUSTO_ARMADILHA_FOLEGO, CUSTO_ARMADILHA_MATERIAIS,
    CUSTO_ATAQUE_FOLEGO, CUSTO_BARREIRA_MATERIAIS, CUSTO_CARGA, CUSTO_COLETA_EFICIENTE_FOLEGO,
    CUSTO_CRITICO_FOLEGO, CUSTO_DISCURSO_FOLEGO, CUSTO_ESCUDO_FOLEGO, CUSTO_FERRAMENTAS_FOLEGO,
    CUSTO_FUGA_FOLEGO, CUSTO_GREVE, CUSTO_LINHA_DEFESA_FOLEGO, CUSTO_LINHA_DEFESA_MATERIAIS,
    CUSTO_MONOPOLIO_FOLEGO, CUSTO_MONOPOLIO_OURO, CUSTO_PLANO_FOLEGO, CUSTO_PONTE_MATERIAIS,
    CUSTO_REVOLTA_FOLEGO, CUSTO_REVOLTA_SUPRIMENTOS, CUSTO_RUMORES, CUSTO_SABOTAGEM_FOLEGO,
    CUSTO_SABOTAGEM_MATERIAIS, CUSTO_VANDALISMO_FOLEGO, DANO_ATAQUE, DANO_ATAQUE_PNJ,
    DANO_MAXIMO_NOS, DANO_VANDALISMO, DURACAO_MONOPOLIO_TICKS, EMPURRAO_CARGA_M,
    FATOR_LENTIDAO_FAMILIARIDADE, FATOR_MOVIMENTO_FAMILIARIDADE, FOLEGO_MAXIMO,
    LARGURA_CORREDOR_CARGA_M, MATERIAIS_POR_CICLO_PONTO, MAX_ARMADILHAS_POR_JOGADOR,
    MAX_BARREIRAS_POR_JOGADOR, MAX_ENFRAQUECIMENTO_NO, MAX_RECONQUISTAS, MULTIPLICADOR_DANO_ELITE,
    NIVEL_MAXIMO, OURO_MONOPOLIO_POR_SEGUNDO, PARAMILITARES_POR_REVOLTA,
    PONTOS_AUTOGESTAO_POR_DEFESA, PV_BARREIRA, PV_PARAMILITAR, PV_PNJ, PV_PNJ_ELITE, PV_PONTE,
    RAIO_ARMADILHA_M, RAIO_RUMORES_M, RECARGA_ANALISE_MATERIALISTA_TICKS, RECARGA_ARMADILHA_TICKS,
    RECARGA_ATAQUE_FORTE_TICKS, RECARGA_CARGA_TICKS, RECARGA_COLETA_EFICIENTE_TICKS,
    RECARGA_DISCURSO_TICKS, RECARGA_ESCUDO_TICKS, RECARGA_FERRAMENTAS_TICKS, RECARGA_FUGA_TICKS,
    RECARGA_GREVE_TICKS, RECARGA_MONOPOLIO_TICKS, RECARGA_PLANO_TICKS, RECARGA_REVOLTA_TICKS,
    RECARGA_RUMORES_TICKS, RECARGA_SABOTAGEM_TICKS, RECARGA_VANDALISMO_TICKS,
    REDUCAO_PNJ_POR_ENFRAQUECIMENTO, RESISTENCIA_CONTINUA_ESCUDO_PERCENT, RESISTENCIA_INICIAL,
    SINALIZADORES_SINCRONIA, TICKS_ANALISE_MATERIALISTA, TICKS_ARMAR_ARMADILHA, TICKS_ATAQUE_PNJ,
    TICKS_AUTOGESTAO_POR_PONTO, TICKS_BUFF_COLETA_EFICIENTE, TICKS_CANALIZACAO_ATAQUE_FORTE,
    TICKS_CICLO_PONTO_COLETA, TICKS_COLETA, TICKS_COMBATE, TICKS_CONSTRUCAO_BARREIRA,
    TICKS_CONSTRUCAO_PONTE, TICKS_CONTROLE_ILHA, TICKS_DURACAO_ARMADILHA, TICKS_DURACAO_BARREIRA,
    TICKS_DURACAO_ESCUDO, TICKS_DURACAO_LINHA_DEFESA, TICKS_DURACAO_PONTE, TICKS_FUGA_BASE,
    TICKS_FUGA_ESTRUTURA, TICKS_GAS_LACRIMOGENEO, TICKS_IMOBILIZACAO_ARMADILHA,
    TICKS_INATIVIDADE_NO, TICKS_INOPERANCIA_SABOTAGEM, TICKS_INOPERANTE, TICKS_JANELA_ALAVANCA,
    TICKS_JANELA_SINCRONIA, TICKS_LENTIDAO, TICKS_LENTIDAO_ENXADA, TICKS_LIMITE_ALAVANCA,
    TICKS_LIMITE_PARTIDA, TICKS_MEMORIA_ESCALONADA, TICKS_MORAL, TICKS_PARAMILITAR, TICKS_PLANO,
    TICKS_POR_NIVEL, TICKS_PROPAGANDA, TICKS_PROPAGANDA_NO, TICKS_RECARGA_PONTO_COLETA,
    TICKS_REGENERACAO_COMBATE, TICKS_REGENERACAO_FORA_COMBATE, TICKS_REINICIO_ALAVANCA,
    TICKS_RESILIENCIA_AURA, TICKS_RESILIENCIA_BASE, TICKS_REVELADO, TICKS_REVERSAO_SUDITO,
    TICKS_RUMORES, TICKS_RUMORES_ELITE, TICKS_SABOTAGEM, TICKS_SILENCIO_VANDALISMO,
    TOTAL_ALAVANCAS, TOTAL_PNJS_PADRAO, VIDA_MAXIMA,
};
use insurgencia_sim::{
    CUSTO_ESCAMBO_FOLEGO, CUSTO_ESCAMBO_OURO, ESCAMBO_MATERIAIS, ESCAMBO_SUPRIMENTOS,
    OURO_POR_ABATE_PNJ, RECARGA_ESCAMBO_TICKS,
};
use insurgencia_sim::{POSICAO_EXPULSAO_SINCRONIA, POSICAO_PONTO_COLETA};

/// Monta um `Mundo` com uma ilha e três alavancas bem separadas.
///
/// As posições ficam a 10 m de distância entre si, portanto sempre há uma única
/// alavanca dentro do alcance de 2 m quando o jogador está sobre uma delas.
fn mundo_com_alavancas() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_ilha(1);
    let posicoes = [(1, (0.0, 0.0)), (2, (10.0, 0.0)), (3, (20.0, 0.0))];
    assert_eq!(posicoes.len(), TOTAL_ALAVANCAS);
    for (id, posicao) in posicoes {
        mundo.adicionar_alavanca(id, 1, posicao);
    }
    mundo
}

/// Coloca o jogador 1 na posição informada.
fn posicionar(mundo: &mut Mundo, posicao: (f64, f64)) {
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.posicao = posicao;
    }
}

/// Monta um comando `sinalizar_alavanca` (sem destino).
#[must_use]
fn comando_sinalizar_alavanca(peer_id: u64, seq: i64, request_id: i64) -> Comando {
    Comando {
        peer_id,
        acao: "sinalizar_alavanca".to_string(),
        seq,
        request_id,
        destino: None,
    }
}

/// Valida e agenda um `sinalizar_alavanca` a partir da posição corrente.
fn agendar_sinalizar_alavanca(mundo: &mut Mundo, seq: i64, request_id: i64) {
    assert!(
        ValidacaoComandos::validar(mundo, 1, "sinalizar_alavanca", seq, request_id, None).is_ok()
    );
    mundo.agendar_comando(comando_sinalizar_alavanca(1, seq, request_id));
}

/// Eleva o nível do jogador ao mínimo exigido por uma ação (protótipo).
fn garantir_nivel(mundo: &mut Mundo, peer_id: u64, minimo: u8) {
    let Some(jogador) = mundo.jogadores.get_mut(&peer_id) else {
        return;
    };
    if jogador.nivel < minimo {
        jogador.nivel = minimo;
        jogador.nivel_ticks = 0;
    }
}

/// Monta um comando `mover` com os monotônicos já preenchidos.
#[must_use]
fn comando_mover(peer_id: u64, seq: i64, request_id: i64, destino: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "mover".to_string(),
        seq,
        request_id,
        destino: Some(destino),
    }
}

/// Monta um comando `coletar_materiais` com os monotônicos já preenchidos.
#[must_use]
fn comando_coleta(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "coletar_materiais".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda um `mover` somente após validá-lo contra o estado corrente.
fn agendar_mover(mundo: &mut Mundo, peer_id: u64, seq: i64, request_id: i64, destino: (f64, f64)) {
    assert!(
        ValidacaoComandos::validar(mundo, peer_id, "mover", seq, request_id, Some(destino)).is_ok()
    );
    mundo.agendar_comando(comando_mover(peer_id, seq, request_id, destino));
}

/// Agenda uma coleta somente após validá-la contra o estado corrente.
fn agendar_coleta(mundo: &mut Mundo, peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) {
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "coletar_materiais",
        seq,
        request_id,
        Some(ponto),
    )
    .is_ok());
    mundo.agendar_comando(comando_coleta(peer_id, seq, request_id, ponto));
}

/// Monta um comando `atacar_forte` com os monotônicos já preenchidos.
#[must_use]
fn comando_ataque(peer_id: u64, seq: i64, request_id: i64, destino: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "atacar_forte".to_string(),
        seq,
        request_id,
        destino: Some(destino),
    }
}

/// Agenda um ataque somente após validá-lo contra o estado corrente.
fn agendar_ataque(mundo: &mut Mundo, peer_id: u64, seq: i64, request_id: i64, destino: (f64, f64)) {
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "atacar_forte",
        seq,
        request_id,
        Some(destino),
    )
    .is_ok());
    mundo.agendar_comando(comando_ataque(peer_id, seq, request_id, destino));
}

/// Avança a canalização de `atacar_forte` até o dano ser aplicado.
///
/// O tick do comando já contou 1; faltam `TICKS_CANALIZACAO_ATAQUE_FORTE - 1`
/// ticks para completar a canalização (`[HIPÓTESE]`/GDD §16.4).
fn concluir_ataque_forte(mundo: &mut Mundo) {
    for _ in 1..TICKS_CANALIZACAO_ATAQUE_FORTE {
        mundo.avancar_tick();
    }
}

/// Monta um comando `atacar_pnj` com os monotônicos já preenchidos.
#[must_use]
fn comando_ataque_pnj(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "atacar_pnj".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Monta um mundo com jogador de nível 3 e um PNJ ativo na origem.
#[must_use]
fn mundo_para_analise() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 3);
    mundo.adicionar_pnj(1, (0.0, 0.0));
    mundo
}

/// Monta um comando `analise_materialista` com os monotônicos preenchidos.
#[must_use]
fn comando_analise(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "analise_materialista".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda uma análise somente após validá-la contra o estado corrente.
fn agendar_analise(mundo: &mut Mundo, peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) {
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "analise_materialista",
        seq,
        request_id,
        Some(ponto),
    )
    .is_ok());
    mundo.agendar_comando(comando_analise(peer_id, seq, request_id, ponto));
}

/// Monta um mundo com jogador de nível 3 e um PNJ ativo na origem.
#[must_use]
fn mundo_para_rumores() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 3);
    mundo.adicionar_pnj(1, (0.0, 0.0));
    mundo
}

/// Monta um comando `espalhar_rumores` com os monotônicos preenchidos.
#[must_use]
fn comando_rumores(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "espalhar_rumores".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda rumor somente após validá-lo contra o estado corrente.
fn agendar_rumores(mundo: &mut Mundo, peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) {
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "espalhar_rumores",
        seq,
        request_id,
        Some(ponto),
    )
    .is_ok());
    mundo.agendar_comando(comando_rumores(peer_id, seq, request_id, ponto));
}

/// Monta um mundo com jogador de nível 6 e um PNJ ativo a 1 m.
#[must_use]
fn mundo_para_greve() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 6);
    mundo.adicionar_pnj(1, (1.0, 0.0));
    mundo
}

/// Monta um comando `greve_geral` com os monotônicos preenchidos.
#[must_use]
fn comando_greve(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "greve_geral".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda greve somente após validá-la contra o estado corrente.
fn agendar_greve(mundo: &mut Mundo, peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) {
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "greve_geral",
        seq,
        request_id,
        Some(ponto),
    )
    .is_ok());
    mundo.agendar_comando(comando_greve(peer_id, seq, request_id, ponto));
}

/// Monta um comando `escudo` com os monotônicos preenchidos.
#[must_use]
fn comando_escudo(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "escudo".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda um escudo somente após validá-lo contra o estado corrente.
fn agendar_escudo(mundo: &mut Mundo, peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) {
    assert!(
        ValidacaoComandos::validar(mundo, peer_id, "escudo", seq, request_id, Some(ponto),).is_ok()
    );
    mundo.agendar_comando(comando_escudo(peer_id, seq, request_id, ponto));
}

#[test]
fn fases_prepare_skills_finish() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);

    assert_eq!(mundo.tick, 0);
    assert_eq!(mundo.epoch, 1);
    assert_eq!(mundo.match_id, 1);
    assert!(mundo.comandos_pendentes.is_empty());
    assert!(mundo.comandos_do_tick.is_empty());

    mundo.agendar_comando(comando_mover(1, 1, 1, (0.25, 0.0)));
    assert_eq!(mundo.comandos_pendentes.len(), 1);
    assert!(mundo.comandos_do_tick.is_empty());

    mundo.avancar_tick();

    assert_eq!(mundo.tick, 1);
    assert!(mundo.comandos_pendentes.is_empty());
    assert!(mundo.comandos_do_tick.is_empty());

    let jogador = &mundo.jogadores[&1];
    assert!((jogador.posicao.0 - 0.25).abs() < 1e-12);
    assert_eq!(jogador.seq, 1);
    assert_eq!(jogador.request_id, 1);
}

#[test]
fn movimento_aplica_destino() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(10);
    mundo.agendar_comando(comando_mover(10, 1, 1, (0.5, -0.25)));
    mundo.avancar_tick();

    let jogador = &mundo.jogadores[&10];
    assert!((jogador.posicao.0 - 0.5).abs() < 1e-12);
    assert!((jogador.posicao.1 + 0.25).abs() < 1e-12);
}

#[test]
fn replay_de_seq_e_request_id() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(2);
    mundo.agendar_comando(comando_mover(2, 5, 9, (0.0, 0.0)));
    mundo.avancar_tick();

    let replay_seq = ValidacaoComandos::validar(&mundo, 2, "mover", 5, 10, Some((0.1, 0.0)));
    assert_eq!(replay_seq, Err(CodigoRecusa::SeqOuRequestReplay));

    let replay_request = ValidacaoComandos::validar(&mundo, 2, "mover", 6, 9, Some((0.1, 0.0)));
    assert_eq!(replay_request, Err(CodigoRecusa::SeqOuRequestReplay));

    let aceito = ValidacaoComandos::validar(&mundo, 2, "mover", 6, 10, Some((0.1, 0.0)));
    assert!(aceito.is_ok());
}

#[test]
fn acao_desconhecida() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(3);

    let forjado = ValidacaoComandos::validar(&mundo, 3, "creditar_materiais", 1, 1, None);
    assert_eq!(forjado, Err(CodigoRecusa::AcaoDesconhecida));

    let desconhecida = ValidacaoComandos::validar(&mundo, 3, "voar", 1, 1, None);
    assert_eq!(desconhecida, Err(CodigoRecusa::AcaoDesconhecida));
}

#[test]
fn limite_de_movimento() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(4);

    let no_limite = ValidacaoComandos::validar(&mundo, 4, "mover", 1, 1, Some((0.6, 0.8)));
    assert!(no_limite.is_ok());

    let fora_do_limite = ValidacaoComandos::validar(&mundo, 4, "mover", 2, 2, Some((1.5, 0.0)));
    assert_eq!(fora_do_limite, Err(CodigoRecusa::MovimentoForaDoLimite));

    let sem_destino = ValidacaoComandos::validar(&mundo, 4, "mover", 3, 3, None);
    assert_eq!(sem_destino, Err(CodigoRecusa::DestinoInvalido));
}

#[test]
fn peer_nao_autorizado() {
    let mundo = Mundo::new();
    let resultado = ValidacaoComandos::validar(&mundo, 99, "mover", 1, 1, Some((0.0, 0.0)));
    assert_eq!(resultado, Err(CodigoRecusa::PeerNaoAutorizado));

    let mut mundo_com_outro = Mundo::new();
    mundo_com_outro.adicionar_jogador(1);
    let outro = ValidacaoComandos::validar(&mundo_com_outro, 99, "mover", 1, 1, Some((0.0, 0.0)));
    assert_eq!(outro, Err(CodigoRecusa::PeerNaoAutorizado));
}

#[test]
fn hash_deterministico() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(7);
    mundo.agendar_comando(comando_mover(7, 1, 1, (0.5, 0.5)));
    mundo.avancar_tick();

    let primeiro = mundo.hash_estado();
    let segundo = mundo.hash_estado();
    assert_eq!(primeiro, segundo);
    assert_eq!(primeiro.len(), 64);

    let mut outro = Mundo::new();
    outro.adicionar_jogador(7);
    outro.agendar_comando(comando_mover(7, 1, 1, (0.5, 0.5)));
    outro.avancar_tick();
    outro.avancar_tick();
    let diferente = outro.hash_estado();
    assert_ne!(diferente, primeiro);
}

#[test]
fn determinismo_de_duas_simulacoes_identicas() {
    let mut primeira = Mundo::new();
    let mut segunda = Mundo::new();

    for mundo in [&mut primeira, &mut segunda] {
        mundo.adicionar_jogador(1);
        mundo.adicionar_jogador(2);
        mundo.agendar_comando(comando_mover(1, 1, 1, (0.5, 0.0)));
        mundo.agendar_comando(comando_mover(2, 1, 1, (-0.25, 0.75)));
        for _ in 0..10 {
            mundo.avancar_tick();
        }
    }

    assert_eq!(primeira.hash_estado(), segunda.hash_estado());
}

#[test]
fn coleta_apos_180_ticks() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let ponto = (0.5, 0.25);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].coleta_ponto, None);

    for seq in 2..=TICKS_COLETA {
        agendar_coleta(&mut mundo, 1, seq, seq, ponto);
        mundo.avancar_tick();
    }
    let seq = 1 + TICKS_COLETA;

    {
        let jogador = &mundo.jogadores[&1];
        assert_eq!(jogador.coleta_ticks, TICKS_COLETA - 1);
        assert_eq!(jogador.coleta_ponto, Some(ponto));
        assert_eq!(jogador.materiais, 0);
        assert_eq!(jogador.suprimentos, 0);
    }

    agendar_coleta(&mut mundo, 1, seq, seq, ponto);
    mundo.avancar_tick();
    {
        let jogador = &mundo.jogadores[&1];
        assert_eq!(jogador.coleta_ticks, 0);
        assert_eq!(jogador.coleta_ponto, None);
        assert_eq!(jogador.materiais, 2);
        assert_eq!(jogador.suprimentos, 3);
    }

    // A conclusão libera o ponto; um novo comando reinicia o ciclo de 180 ticks.
    let proximo_seq = 2 + TICKS_COLETA;
    for seq in proximo_seq..(proximo_seq + TICKS_COLETA) {
        agendar_coleta(&mut mundo, 1, seq, seq, ponto);
        mundo.avancar_tick();
    }
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.coleta_ticks, 0);
    assert_eq!(jogador.coleta_ponto, None);
    assert_eq!(jogador.materiais, 4);
    assert_eq!(jogador.suprimentos, 6);
}

#[test]
fn dupla_coleta_no_mesmo_tick_nao_acelera_credito() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let ponto = (0.25, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    let mut seq = 2_i64;
    // Dois comandos válidos por tick não podem valer dois ticks de permanência.
    for tick in 0..(TICKS_COLETA - 1) {
        agendar_coleta(&mut mundo, 1, seq, seq, ponto);
        seq += 1;
        agendar_coleta(&mut mundo, 1, seq, seq, ponto);
        seq += 1;
        mundo.avancar_tick();
        let jogador = &mundo.jogadores[&1];
        assert_eq!(jogador.coleta_ticks, tick + 1, "progresso no tick {tick}");
        assert_eq!(jogador.materiais, 0, "credito antecipado no tick {tick}");
        assert_eq!(jogador.suprimentos, 0, "credito antecipado no tick {tick}");
    }

    agendar_coleta(&mut mundo, 1, seq, seq, ponto);
    seq += 1;
    agendar_coleta(&mut mundo, 1, seq, seq, ponto);
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.coleta_ticks, 0);
    assert_eq!(jogador.coleta_ponto, None);
    assert_eq!(jogador.materiais, 2);
    assert_eq!(jogador.suprimentos, 3);
    assert_eq!(jogador.seq, seq);
    assert_eq!(jogador.request_id, seq);
}

#[test]
fn saida_antes_zera() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let origem = (0.25, 0.0);
    let fora = (0.25, 0.5);
    agendar_mover(&mut mundo, 1, 1, 1, origem);
    mundo.avancar_tick();

    for seq in 2..(2 + 100) {
        agendar_coleta(&mut mundo, 1, seq, seq, origem);
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].coleta_ticks, 100);

    let mut seq = 2 + 100;

    agendar_mover(&mut mundo, 1, seq, seq, fora);
    mundo.avancar_tick();
    seq += 1;
    {
        let jogador = &mundo.jogadores[&1];
        assert_eq!(jogador.coleta_ticks, 0);
        assert_eq!(jogador.coleta_ponto, None);
        assert_eq!(jogador.materiais, 0);
        assert_eq!(jogador.suprimentos, 0);
    }

    agendar_mover(&mut mundo, 1, seq, seq, origem);
    mundo.avancar_tick();
    seq += 1;
    assert_eq!(mundo.jogadores[&1].coleta_ponto, None);

    for seq in seq..(seq + TICKS_COLETA) {
        agendar_coleta(&mut mundo, 1, seq, seq, origem);
        mundo.avancar_tick();
    }
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.coleta_ticks, 0);
    assert_eq!(jogador.coleta_ponto, None);
    assert_eq!(jogador.materiais, 2);
    assert_eq!(jogador.suprimentos, 3);
}

#[test]
fn saida_no_tick_179_nao_credita() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let origem = (0.5, 0.25);
    let fora = (0.25, 0.5);
    agendar_mover(&mut mundo, 1, 1, 1, origem);
    mundo.avancar_tick();

    // Comandos sustentam a canalização até restar um tick para o crédito.
    for seq in 2..TICKS_COLETA {
        agendar_coleta(&mut mundo, 1, seq, seq, origem);
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].coleta_ticks, TICKS_COLETA - 2);

    // Sem comando, o auto-avanço sustenta o tick 179 (TICKS_COLETA - 1).
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].coleta_ticks, TICKS_COLETA - 1);
    assert_eq!(mundo.jogadores[&1].materiais, 0);
    assert_eq!(mundo.jogadores[&1].suprimentos, 0);

    // A saída no tick 179 é aplicada antes do crédito automático.
    agendar_mover(&mut mundo, 1, TICKS_COLETA, TICKS_COLETA, fora);
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.posicao, fora);
    assert_eq!(jogador.coleta_ticks, 0);
    assert_eq!(jogador.coleta_ponto, None);
    assert_eq!(jogador.materiais, 0);
    assert_eq!(jogador.suprimentos, 0);
}

#[test]
fn recusa_sem_destino_e_fora_do_ponto() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    agendar_mover(&mut mundo, 1, 1, 1, (0.25, 0.0));
    mundo.avancar_tick();

    let sem_destino = ValidacaoComandos::validar(&mundo, 1, "coletar_materiais", 2, 2, None);
    assert_eq!(sem_destino, Err(CodigoRecusa::DestinoInvalido));

    let fora_do_ponto =
        ValidacaoComandos::validar(&mundo, 1, "coletar_materiais", 2, 2, Some((0.75, 0.0)));
    assert_eq!(fora_do_ponto, Err(CodigoRecusa::DestinoInvalido));

    let aceito =
        ValidacaoComandos::validar(&mundo, 1, "coletar_materiais", 2, 2, Some((0.25, 0.0)));
    assert!(aceito.is_ok());

    // Comandos recusados não devem mutar saldos nem progresso.
    for (seq, destino) in [(2_i64, None), (3_i64, Some((0.75_f64, 0.0)))] {
        mundo.agendar_comando(Comando {
            peer_id: 1,
            acao: "coletar_materiais".to_string(),
            seq,
            request_id: seq,
            destino,
        });
        mundo.avancar_tick();
    }

    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.materiais, 0);
    assert_eq!(jogador.suprimentos, 0);
    assert_eq!(jogador.coleta_ticks, 0);
    assert_eq!(jogador.coleta_ponto, None);
}

#[test]
fn hash_saldos_divergentes() {
    let mut com_saldo = Mundo::new();
    com_saldo.adicionar_jogador(1);
    let mut sem_saldo = Mundo::new();
    sem_saldo.adicionar_jogador(1);
    assert_eq!(com_saldo.hash_estado(), sem_saldo.hash_estado());

    if let Some(jogador) = com_saldo.jogadores.get_mut(&1) {
        jogador.materiais = 2;
        jogador.suprimentos = 3;
    }
    let com_materiais = com_saldo.hash_estado();
    assert_ne!(com_materiais, sem_saldo.hash_estado());
    assert_eq!(com_materiais.len(), 64);

    if let Some(jogador) = com_saldo.jogadores.get_mut(&1) {
        jogador.coleta_ticks = 179;
        jogador.coleta_ponto = Some((0.5, 0.0));
    }
    assert_ne!(com_saldo.hash_estado(), com_materiais);
}

#[test]
fn ausencia_consumo_parcial() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.materiais = 10;
        jogador.suprimentos = 7;
    }
    let ponto = (0.5, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    for seq in 2..=TICKS_COLETA {
        agendar_coleta(&mut mundo, 1, seq, seq, ponto);
        mundo.avancar_tick();
        let jogador = &mundo.jogadores[&1];
        assert_eq!(jogador.materiais, 10);
        assert_eq!(jogador.suprimentos, 7);
    }
    let seq = 1 + TICKS_COLETA;

    agendar_coleta(&mut mundo, 1, seq, seq, ponto);
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.materiais, 12);
    assert_eq!(jogador.suprimentos, 10);
    assert!(jogador.materiais >= 0);
    assert!(jogador.suprimentos >= 0);
}

#[test]
fn determinismo_coleta() {
    let mut primeira = Mundo::new();
    let mut segunda = Mundo::new();
    for mundo in [&mut primeira, &mut segunda] {
        mundo.adicionar_jogador(2);
        mundo.adicionar_jogador(1);
    }
    agendar_mover(&mut primeira, 1, 1, 1, (0.25, 0.0));
    agendar_mover(&mut primeira, 2, 1, 1, (0.0, 0.25));
    agendar_mover(&mut segunda, 2, 1, 1, (0.0, 0.25));
    agendar_mover(&mut segunda, 1, 1, 1, (0.25, 0.0));
    primeira.avancar_tick();
    segunda.avancar_tick();
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    for seq in 2..(2 + TICKS_COLETA) {
        agendar_coleta(&mut primeira, 1, seq, seq, (0.25, 0.0));
        agendar_coleta(&mut primeira, 2, seq, seq, (0.0, 0.25));
        agendar_coleta(&mut segunda, 2, seq, seq, (0.0, 0.25));
        agendar_coleta(&mut segunda, 1, seq, seq, (0.25, 0.0));
        primeira.avancar_tick();
        segunda.avancar_tick();
        assert_eq!(primeira.hash_estado(), segunda.hash_estado());
    }

    for peer_id in [1, 2] {
        let jogador = &primeira.jogadores[&peer_id];
        assert_eq!(jogador.materiais, 2);
        assert_eq!(jogador.suprimentos, 3);
        assert_eq!(jogador.coleta_ticks, 0);
    }
}

#[test]
fn coleta_continua_apos_um_unico_comando() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let ponto = (0.5, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    // Um único comando válido inicia a coleta; os demais ticks não enviam comandos.
    agendar_coleta(&mut mundo, 1, 2, 2, ponto);
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].coleta_ticks, 1);
    assert_eq!(mundo.jogadores[&1].coleta_ponto, Some(ponto));

    for ticks in 2..TICKS_COLETA {
        mundo.avancar_tick();
        let jogador = &mundo.jogadores[&1];
        assert_eq!(jogador.coleta_ticks, ticks, "progresso em {ticks} ticks");
        assert_eq!(jogador.coleta_ponto, Some(ponto));
        assert_eq!(jogador.materiais, 0);
        assert_eq!(jogador.suprimentos, 0);
    }

    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.coleta_ticks, 0);
    assert_eq!(jogador.coleta_ponto, None);
    assert_eq!(jogador.materiais, 2);
    assert_eq!(jogador.suprimentos, 3);
}

/// Monta um comando `construir_barreira` com os monotônicos já preenchidos.
#[must_use]
fn comando_barreira(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "construir_barreira".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda uma construção somente após validá-la contra o estado corrente.
fn agendar_barreira(mundo: &mut Mundo, peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) {
    garantir_nivel(mundo, peer_id, 2);
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "construir_barreira",
        seq,
        request_id,
        Some(ponto),
    )
    .is_ok());
    mundo.agendar_comando(comando_barreira(peer_id, seq, request_id, ponto));
}

/// Conclui uma barricada em `ponto`, começando em `seq_base`.
fn concluir_barreira(mundo: &mut Mundo, peer_id: u64, seq_base: i64, ponto: (f64, f64)) {
    for offset in 0..TICKS_CONSTRUCAO_BARREIRA {
        let seq = seq_base + offset;
        agendar_barreira(mundo, peer_id, seq, seq, ponto);
        mundo.avancar_tick();
    }
}

/// Define diretamente o saldo de materiais de um jogador.
fn definir_materiais(mundo: &mut Mundo, peer_id: u64, materiais: i64) {
    if let Some(jogador) = mundo.jogadores.get_mut(&peer_id) {
        jogador.materiais = materiais;
    }
}

/// Monta uma barreira direta para verificações de hash.
#[must_use]
fn barreira_teste(
    id: u64,
    dono: u64,
    posicao: (f64, f64),
    pv: i64,
    ticks_restantes: i64,
) -> Barreira {
    Barreira {
        id,
        dono,
        posicao,
        pv,
        ticks_restantes,
        defesa_ticks: 0,
    }
}

/// Monta um comando `construir_ponte` com os monotônicos já preenchidos.
#[must_use]
fn comando_ponte(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "construir_ponte".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda uma construção de ponte somente após validá-la contra o estado corrente.
fn agendar_ponte(mundo: &mut Mundo, peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) {
    garantir_nivel(mundo, peer_id, 2);
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "construir_ponte",
        seq,
        request_id,
        Some(ponto),
    )
    .is_ok());
    mundo.agendar_comando(comando_ponte(peer_id, seq, request_id, ponto));
}

/// Conclui uma ponte em `ponto`, começando em `seq_base`.
fn concluir_ponte(mundo: &mut Mundo, peer_id: u64, seq_base: i64, ponto: (f64, f64)) {
    for offset in 0..TICKS_CONSTRUCAO_PONTE {
        let seq = seq_base + offset;
        agendar_ponte(mundo, peer_id, seq, seq, ponto);
        mundo.avancar_tick();
    }
}

/// Monta uma ponte direta para verificações de hash.
#[must_use]
fn ponte_teste(id: u64, dono: u64, posicao: (f64, f64), pv: i64, ticks_restantes: i64) -> Ponte {
    Ponte {
        id,
        dono,
        posicao,
        pv,
        ticks_restantes,
    }
}

#[test]
fn barricada_apos_45_ticks_debita_20() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.25, 0.5);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    for offset in 0..(TICKS_CONSTRUCAO_BARREIRA - 1) {
        let seq = 2 + offset;
        agendar_barreira(&mut mundo, 1, seq, seq, ponto);
        mundo.avancar_tick();
        let jogador = &mundo.jogadores[&1];
        assert_eq!(jogador.construcao_ticks, 1 + offset, "tick {offset}");
        assert_eq!(jogador.construcao_ponto, Some(ponto));
        assert_eq!(jogador.materiais, 100);
        assert!(mundo.barreiras.is_empty());
    }

    let seq = 1 + TICKS_CONSTRUCAO_BARREIRA;
    agendar_barreira(&mut mundo, 1, seq, seq, ponto);
    mundo.avancar_tick();

    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.materiais, 100 - CUSTO_BARREIRA_MATERIAIS);
    assert_eq!(jogador.construcao_ticks, 0);
    assert_eq!(jogador.construcao_ponto, None);
    assert_eq!(mundo.barreiras.len(), 1);
    let barreira = &mundo.barreiras[&1];
    assert_eq!(barreira.id, 1);
    assert_eq!(barreira.dono, 1);
    assert_eq!(barreira.posicao, ponto);
    assert_eq!(barreira.pv, PV_BARREIRA);
    assert_eq!(barreira.ticks_restantes, TICKS_DURACAO_BARREIRA);
    assert_eq!(mundo.proxima_barreira_id, 2);
}

#[test]
fn barreira_bloqueia_passagem() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(2);
    reposicionar_jogador_carga(&mut mundo, 2, (2.6, 0.0));
    mundo.barreiras.insert(
        1,
        barreira_teste(1, 1, (1.0, 0.0), PV_BARREIRA, TICKS_DURACAO_BARREIRA),
    );

    // Entrar no raio de bloqueio (meia largura de 3 m): recusado.
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((1.6, 0.0))),
        Err(CodigoRecusa::CaminhoBloqueado)
    );
    // Rascar a borda: extremos fora do raio, mas o segmento cruza: recusado.
    reposicionar_jogador_carga(&mut mundo, 2, (2.49, 0.245));
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((2.49, -0.245))),
        Err(CodigoRecusa::CaminhoBloqueado)
    );
    // Rota ao redor, sem cruzar o raio: aceita.
    reposicionar_jogador_carga(&mut mundo, 2, (2.6, 0.0));
    assert!(ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((2.6, 1.0))).is_ok());
}

#[test]
fn barreira_permite_sair_mas_nao_reentrar() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    // O construtor cria a barricada sob si mesmo.
    reposicionar_jogador_carga(&mut mundo, 1, (1.0, 0.0));
    mundo.barreiras.insert(
        1,
        barreira_teste(1, 1, (1.0, 0.0), PV_BARREIRA, TICKS_DURACAO_BARREIRA),
    );

    // De dentro para fora: permitido (não prende o construtor).
    assert!(ValidacaoComandos::validar(&mundo, 1, "mover", 1, 1, Some((2.0, 0.0))).is_ok());
    // Depois de sair, voltar a entrar: recusado.
    reposicionar_jogador_carga(&mut mundo, 1, (2.6, 0.0));
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "mover", 1, 1, Some((1.6, 0.0))),
        Err(CodigoRecusa::CaminhoBloqueado)
    );
}

#[test]
fn construcao_continua_apos_um_unico_comando() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.25, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    // Uma única tecla B inicia a canalização; os 44 ticks seguintes são
    // automáticos, sem qualquer comando adicional na fila.
    agendar_barreira(&mut mundo, 1, 2, 2, ponto);
    for tick in 0..TICKS_CONSTRUCAO_BARREIRA {
        mundo.avancar_tick();
        assert!(mundo.comandos_pendentes.is_empty());
        assert!(mundo.comandos_do_tick.is_empty());
        assert_eq!(mundo.jogadores[&1].seq, 2, "tick {tick}");
        if tick < TICKS_CONSTRUCAO_BARREIRA - 1 {
            assert_eq!(
                mundo.jogadores[&1].construcao_ticks,
                tick + 1,
                "tick {tick}"
            );
            assert_eq!(mundo.jogadores[&1].construcao_ponto, Some(ponto));
            assert_eq!(mundo.jogadores[&1].materiais, 100);
            assert!(mundo.barreiras.is_empty(), "tick {tick}");
        }
    }

    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.materiais, 100 - CUSTO_BARREIRA_MATERIAIS);
    assert_eq!(jogador.construcao_ticks, 0);
    assert_eq!(jogador.construcao_ponto, None);
    assert_eq!(mundo.barreiras.len(), 1);
    assert_eq!(mundo.barreiras[&1].dono, 1);
    assert_eq!(mundo.barreiras[&1].posicao, ponto);
    assert_eq!(mundo.barreiras[&1].pv, PV_BARREIRA);
    assert_eq!(mundo.barreiras[&1].ticks_restantes, TICKS_DURACAO_BARREIRA);
}

#[test]
fn saldo_insuficiente_recusa_sem_debito() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 2);
    let insuficiente = CUSTO_BARREIRA_MATERIAIS - 1;
    definir_materiais(&mut mundo, 1, insuficiente);
    let ponto = (0.25, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    let recusado = ValidacaoComandos::validar(&mundo, 1, "construir_barreira", 2, 2, Some(ponto));
    assert_eq!(recusado, Err(CodigoRecusa::SaldoInsuficiente));
    assert_eq!(mundo.jogadores[&1].materiais, insuficiente);

    // Um comando forjado não inicia canalização nem debita.
    mundo.agendar_comando(comando_barreira(1, 2, 2, ponto));
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.construcao_ticks, 0);
    assert_eq!(jogador.construcao_ponto, None);
    assert_eq!(jogador.materiais, insuficiente);
    assert!(mundo.barreiras.is_empty());

    // O saldo é revalidado no tick de conclusão: sem débito e sem barreira.
    definir_materiais(&mut mundo, 1, CUSTO_BARREIRA_MATERIAIS);
    for offset in 0..(TICKS_CONSTRUCAO_BARREIRA - 1) {
        let seq = 3 + offset;
        agendar_barreira(&mut mundo, 1, seq, seq, ponto);
        mundo.avancar_tick();
    }
    assert_eq!(
        mundo.jogadores[&1].construcao_ticks,
        TICKS_CONSTRUCAO_BARREIRA - 1
    );
    definir_materiais(&mut mundo, 1, insuficiente);
    let seq = 3 + TICKS_CONSTRUCAO_BARREIRA;
    mundo.agendar_comando(comando_barreira(1, seq, seq, ponto));
    mundo.avancar_tick();

    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.materiais, insuficiente);
    assert_eq!(jogador.construcao_ticks, 0);
    assert_eq!(jogador.construcao_ponto, None);
    assert!(mundo.barreiras.is_empty());
}

#[test]
fn construcao_fora_do_ponto_recusada() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 2);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.25, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    let fora = ValidacaoComandos::validar(&mundo, 1, "construir_barreira", 2, 2, Some((0.75, 0.0)));
    assert_eq!(fora, Err(CodigoRecusa::DestinoInvalido));
    let sem_destino = ValidacaoComandos::validar(&mundo, 1, "construir_barreira", 2, 2, None);
    assert_eq!(sem_destino, Err(CodigoRecusa::DestinoInvalido));
    let aceito = ValidacaoComandos::validar(&mundo, 1, "construir_barreira", 2, 2, Some(ponto));
    assert!(aceito.is_ok());

    for (seq, destino) in [(2_i64, None), (3_i64, Some((0.75_f64, 0.0)))] {
        mundo.agendar_comando(Comando {
            peer_id: 1,
            acao: "construir_barreira".to_string(),
            seq,
            request_id: seq,
            destino,
        });
        mundo.avancar_tick();
    }

    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.materiais, 100);
    assert_eq!(jogador.construcao_ticks, 0);
    assert_eq!(jogador.construcao_ponto, None);
    assert!(mundo.barreiras.is_empty());
}

#[test]
fn barricada_200_pv_destruida_ao_200_dano() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.5, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();
    concluir_barreira(&mut mundo, 1, 2, ponto);

    assert_eq!(mundo.barreiras[&1].pv, PV_BARREIRA);
    assert!(!mundo.aplicar_dano_a_barreira(1, -1));
    assert_eq!(mundo.barreiras[&1].pv, PV_BARREIRA);
    assert!(!mundo.aplicar_dano_a_barreira(1, PV_BARREIRA - 1));
    assert_eq!(mundo.barreiras[&1].pv, 1);
    assert!(!mundo.aplicar_dano_a_barreira(1, 0));
    assert!(!mundo.aplicar_dano_a_barreira(99, PV_BARREIRA));
    assert!(mundo.aplicar_dano_a_barreira(1, 1));
    assert!(mundo.barreiras.is_empty());
    assert!(!mundo.aplicar_dano_a_barreira(1, 1));
}

#[test]
fn barricada_expira_apos_360_ticks() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.5, 0.25);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();
    concluir_barreira(&mut mundo, 1, 2, ponto);
    assert_eq!(mundo.barreiras[&1].ticks_restantes, TICKS_DURACAO_BARREIRA);

    // Este caso cobre só a expiração: o dono sai do ponto para que a defesa
    // não credite durante os 360 ticks e o saldo final seja verificável.
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.posicao = (0.75, 0.75);
    }

    for _ in 0..(TICKS_DURACAO_BARREIRA - 1) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.barreiras[&1].ticks_restantes, 1);
    let defesa_ticks_antes = mundo.barreiras[&1].defesa_ticks;
    mundo.avancar_tick();
    assert!(mundo.barreiras.is_empty());
    assert_eq!(mundo.proxima_barreira_id, 2);
    assert_eq!(defesa_ticks_antes, 0);
    assert_eq!(mundo.jogadores[&1].pontos_autogestao, 0);
}

#[test]
fn defesa_nao_credita_no_tick_de_expiracao() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let ponto = (0.25, 0.0);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.posicao = ponto;
    }
    mundo
        .barreiras
        .insert(1, barreira_teste(1, 1, ponto, PV_BARREIRA, 1));
    if let Some(barreira) = mundo.barreiras.get_mut(&1) {
        barreira.defesa_ticks = TICKS_AUTOGESTAO_POR_PONTO - 1;
    }

    mundo.avancar_tick();

    assert!(mundo.barreiras.is_empty());
    assert_eq!(mundo.jogadores[&1].pontos_autogestao, 0);
}

#[test]
fn terceira_barricada_remove_a_mais_antiga() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.25, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    concluir_barreira(&mut mundo, 1, 2, ponto);
    concluir_barreira(&mut mundo, 1, 2 + TICKS_CONSTRUCAO_BARREIRA, ponto);
    assert_eq!(mundo.barreiras.len(), MAX_BARREIRAS_POR_JOGADOR);
    assert!(mundo.barreiras.contains_key(&1));
    assert!(mundo.barreiras.contains_key(&2));
    assert_eq!(
        mundo.jogadores[&1].materiais,
        100 - 2 * CUSTO_BARREIRA_MATERIAIS
    );

    concluir_barreira(&mut mundo, 1, 2 + 2 * TICKS_CONSTRUCAO_BARREIRA, ponto);
    assert_eq!(mundo.barreiras.len(), MAX_BARREIRAS_POR_JOGADOR);
    assert!(!mundo.barreiras.contains_key(&1));
    assert!(mundo.barreiras.contains_key(&2));
    assert!(mundo.barreiras.contains_key(&3));
    assert_eq!(
        mundo.jogadores[&1].materiais,
        100 - 3 * CUSTO_BARREIRA_MATERIAIS
    );
    assert_eq!(mundo.proxima_barreira_id, 4);
}

#[test]
fn dupla_construcao_no_mesmo_tick_nao_acelera() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.25, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    let mut seq = 2_i64;
    // Dois comandos válidos por tick não podem valer dois ticks de canalização.
    for tick in 0..(TICKS_CONSTRUCAO_BARREIRA - 1) {
        agendar_barreira(&mut mundo, 1, seq, seq, ponto);
        seq += 1;
        agendar_barreira(&mut mundo, 1, seq, seq, ponto);
        seq += 1;
        mundo.avancar_tick();
        assert_eq!(
            mundo.jogadores[&1].construcao_ticks,
            1 + tick,
            "tick {tick}"
        );
        assert_eq!(mundo.jogadores[&1].materiais, 100, "débito antecipado");
        assert!(mundo.barreiras.is_empty());
    }

    agendar_barreira(&mut mundo, 1, seq, seq, ponto);
    seq += 1;
    agendar_barreira(&mut mundo, 1, seq, seq, ponto);
    mundo.avancar_tick();

    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.construcao_ticks, 0);
    assert_eq!(jogador.materiais, 100 - CUSTO_BARREIRA_MATERIAIS);
    assert_eq!(jogador.seq, seq);
    assert_eq!(jogador.request_id, seq);
    assert_eq!(mundo.barreiras.len(), 1);
}

#[test]
fn movimento_cancela_construcao() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.25, 0.0);
    let fora = (0.25, 0.5);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    for seq in 2..(2 + 10) {
        agendar_barreira(&mut mundo, 1, seq, seq, ponto);
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].construcao_ticks, 10);
    assert_eq!(mundo.jogadores[&1].construcao_ponto, Some(ponto));

    let seq = 2 + 10;
    agendar_mover(&mut mundo, 1, seq, seq, fora);
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.posicao, fora);
    assert_eq!(jogador.construcao_ticks, 0);
    assert_eq!(jogador.construcao_ponto, None);
    assert_eq!(jogador.materiais, 100);
    assert!(mundo.barreiras.is_empty());

    // O `mover` para o mesmo ponto apenas não cancela a canalização; o
    // segundo tick de construção vem do novo `construir_barreira` deste tick.
    let seq = 3 + 10;
    agendar_barreira(&mut mundo, 1, seq, seq, fora);
    mundo.avancar_tick();
    let seq = 4 + 10;
    agendar_mover(&mut mundo, 1, seq, seq, fora);
    let seq = 5 + 10;
    agendar_barreira(&mut mundo, 1, seq, seq, fora);
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.construcao_ticks, 2);
    assert_eq!(jogador.construcao_ponto, Some(fora));
    assert_eq!(jogador.materiais, 100);
}

#[test]
fn hash_reflete_barreiras_e_construcao() {
    let mut sem_construcao = Mundo::new();
    let mut com_construcao = Mundo::new();
    for mundo in [&mut sem_construcao, &mut com_construcao] {
        mundo.adicionar_jogador(1);
        if let Some(jogador) = mundo.jogadores.get_mut(&1) {
            jogador.seq = 7;
            jogador.request_id = 9;
            jogador.materiais = 100;
        }
    }
    assert_eq!(sem_construcao.hash_estado(), com_construcao.hash_estado());

    if let Some(jogador) = com_construcao.jogadores.get_mut(&1) {
        jogador.construcao_ticks = 3;
        jogador.construcao_ponto = Some((0.25, 0.0));
    }
    assert_ne!(sem_construcao.hash_estado(), com_construcao.hash_estado());

    if let Some(jogador) = sem_construcao.jogadores.get_mut(&1) {
        jogador.construcao_ticks = 3;
        jogador.construcao_ponto = Some((0.25, 0.0));
    }
    assert_eq!(sem_construcao.hash_estado(), com_construcao.hash_estado());

    if let Some(jogador) = sem_construcao.jogadores.get_mut(&1) {
        jogador.construcao_ponto = Some((0.75, 0.0));
    }
    assert_ne!(sem_construcao.hash_estado(), com_construcao.hash_estado());

    let mut primeira = Mundo::new();
    let mut segunda = Mundo::new();
    for mundo in [&mut primeira, &mut segunda] {
        mundo.adicionar_jogador(1);
    }
    let sem_barreiras = primeira.hash_estado();
    primeira
        .barreiras
        .insert(1, barreira_teste(1, 1, (0.5, 0.0), 200, 10));
    primeira
        .barreiras
        .insert(2, barreira_teste(2, 1, (-0.5, 0.0), 100, 20));
    // Ordem de inserção distinta: a iteração do BTreeMap é canônica.
    segunda
        .barreiras
        .insert(2, barreira_teste(2, 1, (-0.5, 0.0), 100, 20));
    segunda
        .barreiras
        .insert(1, barreira_teste(1, 1, (0.5, 0.0), 200, 10));
    assert_ne!(primeira.hash_estado(), sem_barreiras);
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(barreira) = primeira.barreiras.get_mut(&2) {
        barreira.pv -= 1;
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    if let Some(barreira) = primeira.barreiras.get_mut(&2) {
        barreira.pv += 1;
        barreira.ticks_restantes -= 1;
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
}

#[test]
fn determinismo_com_barreiras() {
    let mut primeira = Mundo::new();
    let mut segunda = Mundo::new();
    for mundo in [&mut primeira, &mut segunda] {
        mundo.adicionar_jogador(2);
        mundo.adicionar_jogador(1);
        definir_materiais(mundo, 1, 100);
        definir_materiais(mundo, 2, 100);
    }
    let ponto_um = (0.25, 0.0);
    let ponto_dois = (0.0, 0.25);

    agendar_mover(&mut primeira, 1, 1, 1, ponto_um);
    agendar_mover(&mut primeira, 2, 1, 1, ponto_dois);
    agendar_mover(&mut segunda, 2, 1, 1, ponto_dois);
    agendar_mover(&mut segunda, 1, 1, 1, ponto_um);
    primeira.avancar_tick();
    segunda.avancar_tick();
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    for seq in 2..(2 + TICKS_CONSTRUCAO_BARREIRA) {
        for mundo in [&mut primeira, &mut segunda] {
            agendar_barreira(mundo, 1, seq, seq, ponto_um);
            agendar_barreira(mundo, 2, seq, seq, ponto_dois);
        }
        primeira.avancar_tick();
        segunda.avancar_tick();
        assert_eq!(primeira.hash_estado(), segunda.hash_estado());
    }
    for peer_id in [1, 2] {
        let jogador = &primeira.jogadores[&peer_id];
        assert_eq!(jogador.materiais, 100 - CUSTO_BARREIRA_MATERIAIS);
        assert_eq!(jogador.construcao_ticks, 0);
        assert_eq!(jogador.construcao_ponto, None);
    }
    assert_eq!(primeira.barreiras.len(), 2);
    assert_eq!(segunda.barreiras.len(), 2);

    assert!(!primeira.aplicar_dano_a_barreira(1, PV_BARREIRA - 1));
    assert!(!segunda.aplicar_dano_a_barreira(1, PV_BARREIRA - 1));
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());
    for _ in 0..TICKS_DURACAO_BARREIRA {
        primeira.avancar_tick();
        segunda.avancar_tick();
        assert_eq!(primeira.hash_estado(), segunda.hash_estado());
    }
    assert!(primeira.barreiras.is_empty());
    assert!(segunda.barreiras.is_empty());
}

#[test]
fn defesa_gera_ponto_apos_300_ticks() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let ponto = (0.25, 0.0);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.posicao = ponto;
    }
    mundo.barreiras.insert(
        1,
        barreira_teste(1, 1, ponto, PV_BARREIRA, TICKS_DURACAO_BARREIRA),
    );

    for _ in 0..(TICKS_AUTOGESTAO_POR_PONTO - 1) {
        mundo.avancar_tick();
    }
    assert_eq!(
        mundo.barreiras[&1].defesa_ticks,
        TICKS_AUTOGESTAO_POR_PONTO - 1
    );
    assert_eq!(mundo.jogadores[&1].pontos_autogestao, 0);

    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].pontos_autogestao,
        PONTOS_AUTOGESTAO_POR_DEFESA
    );
    assert_eq!(mundo.barreiras[&1].defesa_ticks, 0);
    assert_eq!(
        mundo.barreiras[&1].ticks_restantes,
        TICKS_DURACAO_BARREIRA - TICKS_AUTOGESTAO_POR_PONTO
    );

    // A barricada ainda tem 60 ticks de vida: não credita uma segunda vez.
    for _ in 0..(TICKS_DURACAO_BARREIRA - TICKS_AUTOGESTAO_POR_PONTO) {
        mundo.avancar_tick();
    }
    assert!(mundo.barreiras.is_empty());
    assert_eq!(
        mundo.jogadores[&1].pontos_autogestao,
        PONTOS_AUTOGESTAO_POR_DEFESA
    );
}

#[test]
fn dono_fora_do_ponto_nao_pontua() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let ponto = (0.25, 0.0);
    let fora = (0.25, 0.25);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.posicao = ponto;
    }
    mundo.barreiras.insert(
        1,
        barreira_teste(1, 1, ponto, PV_BARREIRA, TICKS_DURACAO_BARREIRA),
    );

    for _ in 0..200 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.barreiras[&1].defesa_ticks, 200);
    assert_eq!(mundo.jogadores[&1].pontos_autogestao, 0);

    agendar_mover(&mut mundo, 1, 1, 1, fora);
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].posicao, fora);
    assert_eq!(mundo.barreiras[&1].defesa_ticks, 0);
    assert_eq!(mundo.jogadores[&1].pontos_autogestao, 0);

    for _ in 0..10 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.barreiras[&1].defesa_ticks, 0);
    assert_eq!(mundo.jogadores[&1].pontos_autogestao, 0);

    agendar_mover(&mut mundo, 1, 2, 2, ponto);
    mundo.avancar_tick();
    assert_eq!(mundo.barreiras[&1].defesa_ticks, 1);

    // `mover` para o próprio ponto não interrompe a defesa.
    agendar_mover(&mut mundo, 1, 3, 3, ponto);
    mundo.avancar_tick();
    assert_eq!(mundo.barreiras[&1].defesa_ticks, 2);
    assert_eq!(mundo.jogadores[&1].pontos_autogestao, 0);

    // Dono ausente também descarta o progresso sem creditar.
    if let Some(barreira) = mundo.barreiras.get_mut(&1) {
        barreira.defesa_ticks = 7;
    }
    mundo.remover_jogador(1);
    mundo.avancar_tick();
    assert_eq!(mundo.barreiras[&1].defesa_ticks, 0);
}

#[test]
fn barricada_destruida_nao_pontua() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let ponto = (0.25, 0.0);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.posicao = ponto;
    }
    mundo.barreiras.insert(
        1,
        barreira_teste(1, 1, ponto, PV_BARREIRA, TICKS_DURACAO_BARREIRA),
    );
    if let Some(barreira) = mundo.barreiras.get_mut(&1) {
        barreira.defesa_ticks = TICKS_AUTOGESTAO_POR_PONTO - 1;
    }

    assert!(mundo.aplicar_dano_a_barreira(1, PV_BARREIRA));
    assert!(mundo.barreiras.is_empty());
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].pontos_autogestao, 0);

    // Uma barreira com `pv <= 0` que persista no mapa também não acumula.
    mundo
        .barreiras
        .insert(2, barreira_teste(2, 1, ponto, 0, TICKS_DURACAO_BARREIRA));
    mundo.avancar_tick();
    assert_eq!(mundo.barreiras[&2].defesa_ticks, 0);
    assert_eq!(mundo.jogadores[&1].pontos_autogestao, 0);
}

#[test]
fn hash_reflete_autogestao() {
    let mut primeira = Mundo::new();
    let mut segunda = Mundo::new();
    for mundo in [&mut primeira, &mut segunda] {
        mundo.adicionar_jogador(1);
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(jogador) = primeira.jogadores.get_mut(&1) {
        jogador.pontos_autogestao = PONTOS_AUTOGESTAO_POR_DEFESA;
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(jogador) = segunda.jogadores.get_mut(&1) {
        jogador.pontos_autogestao = PONTOS_AUTOGESTAO_POR_DEFESA;
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    for mundo in [&mut primeira, &mut segunda] {
        mundo.barreiras.insert(
            1,
            barreira_teste(1, 1, (0.25, 0.0), PV_BARREIRA, TICKS_DURACAO_BARREIRA),
        );
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(barreira) = primeira.barreiras.get_mut(&1) {
        barreira.defesa_ticks = 7;
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
}

#[test]
fn ponte_apos_45_ticks_debita_15() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.25, 0.5);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    for offset in 0..(TICKS_CONSTRUCAO_PONTE - 1) {
        let seq = 2 + offset;
        agendar_ponte(&mut mundo, 1, seq, seq, ponto);
        mundo.avancar_tick();
        let jogador = &mundo.jogadores[&1];
        assert_eq!(jogador.ponte_ticks, 1 + offset, "tick {offset}");
        assert_eq!(jogador.ponte_ponto, Some(ponto));
        assert_eq!(jogador.materiais, 100);
        assert!(mundo.pontes.is_empty());
    }

    let seq = 1 + TICKS_CONSTRUCAO_PONTE;
    agendar_ponte(&mut mundo, 1, seq, seq, ponto);
    mundo.avancar_tick();

    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.materiais, 100 - CUSTO_PONTE_MATERIAIS);
    assert_eq!(jogador.ponte_ticks, 0);
    assert_eq!(jogador.ponte_ponto, None);
    assert_eq!(mundo.pontes.len(), 1);
    let ponte_construida = &mundo.pontes[&1];
    assert_eq!(ponte_construida.id, 1);
    assert_eq!(ponte_construida.dono, 1);
    assert_eq!(ponte_construida.posicao, ponto);
    assert_eq!(ponte_construida.pv, PV_PONTE);
    assert_eq!(ponte_construida.ticks_restantes, TICKS_DURACAO_PONTE);
    assert_eq!(mundo.proxima_ponte_id, 2);
}

#[test]
fn saldo_14_nao_construi_ponte() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 2);
    let insuficiente = CUSTO_PONTE_MATERIAIS - 1;
    definir_materiais(&mut mundo, 1, insuficiente);
    let ponto = (0.25, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    let recusado = ValidacaoComandos::validar(&mundo, 1, "construir_ponte", 2, 2, Some(ponto));
    assert_eq!(recusado, Err(CodigoRecusa::SaldoInsuficiente));
    assert_eq!(mundo.jogadores[&1].materiais, insuficiente);

    // Um comando forjado não inicia canalização nem debita.
    mundo.agendar_comando(comando_ponte(1, 2, 2, ponto));
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.ponte_ticks, 0);
    assert_eq!(jogador.ponte_ponto, None);
    assert_eq!(jogador.materiais, insuficiente);
    assert!(mundo.pontes.is_empty());

    // O saldo é revalidado no tick de conclusão: sem débito e sem ponte.
    definir_materiais(&mut mundo, 1, CUSTO_PONTE_MATERIAIS);
    for offset in 0..(TICKS_CONSTRUCAO_PONTE - 1) {
        let seq = 3 + offset;
        agendar_ponte(&mut mundo, 1, seq, seq, ponto);
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].ponte_ticks, TICKS_CONSTRUCAO_PONTE - 1);
    definir_materiais(&mut mundo, 1, insuficiente);
    let seq = 3 + TICKS_CONSTRUCAO_PONTE;
    mundo.agendar_comando(comando_ponte(1, seq, seq, ponto));
    mundo.avancar_tick();

    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.materiais, insuficiente);
    assert_eq!(jogador.ponte_ticks, 0);
    assert_eq!(jogador.ponte_ponto, None);
    assert!(mundo.pontes.is_empty());
}

#[test]
fn ponte_60_pv_destruida() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.5, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();
    concluir_ponte(&mut mundo, 1, 2, ponto);

    assert_eq!(mundo.pontes[&1].pv, PV_PONTE);
    assert!(!mundo.aplicar_dano_a_ponte(1, -1));
    assert_eq!(mundo.pontes[&1].pv, PV_PONTE);
    assert!(!mundo.aplicar_dano_a_ponte(1, PV_PONTE - 1));
    assert_eq!(mundo.pontes[&1].pv, 1);
    assert!(!mundo.aplicar_dano_a_ponte(1, 0));
    assert!(!mundo.aplicar_dano_a_ponte(99, PV_PONTE));
    assert!(mundo.aplicar_dano_a_ponte(1, 1));
    assert!(mundo.pontes.is_empty());
    assert!(!mundo.aplicar_dano_a_ponte(1, 1));
}

#[test]
fn ponte_expira_apos_1350_ticks() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.5, 0.25);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();
    concluir_ponte(&mut mundo, 1, 2, ponto);
    assert_eq!(mundo.pontes[&1].ticks_restantes, TICKS_DURACAO_PONTE);

    for _ in 0..(TICKS_DURACAO_PONTE - 1) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.pontes[&1].ticks_restantes, 1);
    mundo.avancar_tick();
    assert!(mundo.pontes.is_empty());
    assert_eq!(mundo.proxima_ponte_id, 2);
}

#[test]
fn ponte_apos_um_unico_comando() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.25, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    // Uma única tecla P inicia a canalização; os 44 ticks seguintes são
    // automáticos, sem qualquer comando adicional na fila.
    agendar_ponte(&mut mundo, 1, 2, 2, ponto);
    for tick in 0..TICKS_CONSTRUCAO_PONTE {
        mundo.avancar_tick();
        assert!(mundo.comandos_pendentes.is_empty());
        assert!(mundo.comandos_do_tick.is_empty());
        assert_eq!(mundo.jogadores[&1].seq, 2, "tick {tick}");
        if tick < TICKS_CONSTRUCAO_PONTE - 1 {
            assert_eq!(mundo.jogadores[&1].ponte_ticks, tick + 1, "tick {tick}");
            assert_eq!(mundo.jogadores[&1].ponte_ponto, Some(ponto));
            assert_eq!(mundo.jogadores[&1].materiais, 100);
            assert!(mundo.pontes.is_empty(), "tick {tick}");
        }
    }

    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.materiais, 100 - CUSTO_PONTE_MATERIAIS);
    assert_eq!(jogador.ponte_ticks, 0);
    assert_eq!(jogador.ponte_ponto, None);
    assert_eq!(mundo.pontes.len(), 1);
    assert_eq!(mundo.pontes[&1].dono, 1);
    assert_eq!(mundo.pontes[&1].posicao, ponto);
    assert_eq!(mundo.pontes[&1].pv, PV_PONTE);
    assert_eq!(mundo.pontes[&1].ticks_restantes, TICKS_DURACAO_PONTE);
}

#[test]
fn hash_reflete_pontes() {
    let mut primeira = Mundo::new();
    let mut segunda = Mundo::new();
    for mundo in [&mut primeira, &mut segunda] {
        mundo.adicionar_jogador(1);
    }
    let sem_pontes = primeira.hash_estado();
    primeira
        .pontes
        .insert(1, ponte_teste(1, 1, (0.5, 0.0), PV_PONTE, 10));
    primeira
        .pontes
        .insert(2, ponte_teste(2, 1, (-0.5, 0.0), 30, 20));
    // Ordem de inserção distinta: a iteração do BTreeMap é canônica.
    segunda
        .pontes
        .insert(2, ponte_teste(2, 1, (-0.5, 0.0), 30, 20));
    segunda
        .pontes
        .insert(1, ponte_teste(1, 1, (0.5, 0.0), PV_PONTE, 10));
    assert_ne!(primeira.hash_estado(), sem_pontes);
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(ponte) = primeira.pontes.get_mut(&2) {
        ponte.pv -= 1;
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    if let Some(ponte) = primeira.pontes.get_mut(&2) {
        ponte.pv += 1;
        ponte.ticks_restantes -= 1;
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());

    let mut com_canalizacao = Mundo::new();
    com_canalizacao.adicionar_jogador(1);
    let hash_sem_canalizacao = com_canalizacao.hash_estado();
    if let Some(jogador) = com_canalizacao.jogadores.get_mut(&1) {
        jogador.ponte_ticks = 3;
        jogador.ponte_ponto = Some((0.25, 0.0));
    }
    assert_ne!(com_canalizacao.hash_estado(), hash_sem_canalizacao);
}

#[test]
fn ponte_fora_do_ponto_recusada() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 2);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.25, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    let aceita = ValidacaoComandos::validar(&mundo, 1, "construir_ponte", 2, 2, Some(ponto));
    assert!(aceita.is_ok());
    let fora = ValidacaoComandos::validar(&mundo, 1, "construir_ponte", 2, 2, Some((0.75, 0.0)));
    assert_eq!(fora, Err(CodigoRecusa::DestinoInvalido));
    let sem_destino = ValidacaoComandos::validar(&mundo, 1, "construir_ponte", 2, 2, None);
    assert_eq!(sem_destino, Err(CodigoRecusa::DestinoInvalido));

    mundo.agendar_comando(comando_ponte(1, 2, 2, (0.75, 0.0)));
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.ponte_ticks, 0);
    assert_eq!(jogador.ponte_ponto, None);
    assert_eq!(jogador.materiais, 100);
    assert!(mundo.pontes.is_empty());
}

#[test]
fn movimento_cancela_ponte() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.25, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();
    agendar_ponte(&mut mundo, 1, 2, 2, ponto);
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].ponte_ticks, 1);

    agendar_mover(&mut mundo, 1, 3, 3, (0.5, 0.0));
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.ponte_ticks, 0);
    assert_eq!(jogador.ponte_ponto, None);
    assert_eq!(jogador.materiais, 100);

    for _ in 0..TICKS_CONSTRUCAO_PONTE {
        mundo.avancar_tick();
    }
    assert!(mundo.pontes.is_empty());
    assert_eq!(mundo.jogadores[&1].materiais, 100);
}

#[test]
fn dupla_construcao_ponte_no_mesmo_tick_nao_acelera() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 2);
    definir_materiais(&mut mundo, 1, 100);
    let ponto = (0.25, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    mundo.agendar_comando(comando_ponte(1, 2, 2, ponto));
    mundo.agendar_comando(comando_ponte(1, 3, 3, ponto));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].ponte_ticks, 1);

    for _ in 0..(TICKS_CONSTRUCAO_PONTE - 1) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.pontes.len(), 1);
    assert_eq!(mundo.jogadores[&1].materiais, 100 - CUSTO_PONTE_MATERIAIS);
}

/// Monta um comando `propaganda` com os monotônicos já preenchidos.
#[must_use]
fn comando_propaganda(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "propaganda".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda uma propaganda somente após validá-la contra o estado corrente.
fn agendar_propaganda(
    mundo: &mut Mundo,
    peer_id: u64,
    seq: i64,
    request_id: i64,
    ponto: (f64, f64),
) {
    garantir_nivel(mundo, peer_id, 3);
    assert!(
        ValidacaoComandos::validar(mundo, peer_id, "propaganda", seq, request_id, Some(ponto),)
            .is_ok()
    );
    mundo.agendar_comando(comando_propaganda(peer_id, seq, request_id, ponto));
}

/// Converte um Súdito com uma sequência ininterrupta de comandos válidos.
fn converter_sudito(mundo: &mut Mundo, peer_id: u64, id: u64, seq_base: i64, ponto: (f64, f64)) {
    for offset in 0..TICKS_PROPAGANDA {
        let seq = seq_base + offset;
        agendar_propaganda(mundo, peer_id, seq, seq, ponto);
        mundo.avancar_tick();
    }
    assert!(mundo.suditos[&id].convertido);
}

#[test]
fn propaganda_converte_apos_120_ticks() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let ponto = (0.25, 0.0);
    mundo.adicionar_sudito(7, ponto);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    for offset in 0..(TICKS_PROPAGANDA - 1) {
        let seq = 2 + offset;
        agendar_propaganda(&mut mundo, 1, seq, seq, ponto);
        mundo.avancar_tick();
        let sudito = &mundo.suditos[&7];
        assert_eq!(sudito.propaganda_ticks, 1 + offset, "tick {offset}");
        assert!(!sudito.convertido, "tick {offset}");
    }

    let seq = 1 + TICKS_PROPAGANDA;
    agendar_propaganda(&mut mundo, 1, seq, seq, ponto);
    mundo.avancar_tick();
    let sudito = &mundo.suditos[&7];
    assert_eq!(sudito.propaganda_ticks, TICKS_PROPAGANDA);
    assert!(sudito.convertido);
    assert_eq!(sudito.reversao_ticks, 0);
    assert_eq!(mundo.jogadores[&1].propaganda_alvo, Some(7));
}

#[test]
fn dano_reverte_em_90_ticks() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let ponto = (0.25, 0.0);
    mundo.adicionar_sudito(7, ponto);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();
    converter_sudito(&mut mundo, 1, 7, 2, ponto);

    mundo.aplicar_dano_a_sudito(7, 1);
    assert_eq!(mundo.suditos[&7].reversao_ticks, TICKS_REVERSAO_SUDITO);
    for offset in 0..(TICKS_REVERSAO_SUDITO - 1) {
        mundo.avancar_tick();
        let sudito = &mundo.suditos[&7];
        assert!(sudito.convertido, "tick {offset}");
        assert_eq!(sudito.reversao_ticks, TICKS_REVERSAO_SUDITO - 1 - offset);
        assert_eq!(sudito.propaganda_ticks, TICKS_PROPAGANDA);
    }

    mundo.avancar_tick();
    let sudito = &mundo.suditos[&7];
    assert!(!sudito.convertido);
    assert_eq!(sudito.reversao_ticks, 0);
    assert_eq!(sudito.propaganda_ticks, 0);

    // Dano não positivo e ID inexistente não alteram o estado.
    mundo.aplicar_dano_a_sudito(7, 0);
    mundo.aplicar_dano_a_sudito(99, 10);
    assert_eq!(mundo.suditos[&7].reversao_ticks, 0);
    assert!(!mundo.suditos[&7].convertido);

    // Dano antes da conversão registra a reversão sem apagar a exposição.
    let mut outro = Mundo::new();
    outro.adicionar_sudito(9, (0.25, 0.0));
    outro.aplicar_dano_a_sudito(9, 1);
    assert_eq!(outro.suditos[&9].reversao_ticks, TICKS_REVERSAO_SUDITO);
    assert!(!outro.suditos[&9].convertido);
    assert_eq!(outro.suditos[&9].propaganda_ticks, 0);
}

#[test]
fn propaganda_apos_um_unico_comando() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let ponto = (0.25, 0.0);
    mundo.adicionar_sudito(7, ponto);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    // Uma única tecla G inicia a exposição; os ticks seguintes são automáticos.
    agendar_propaganda(&mut mundo, 1, 2, 2, ponto);
    for tick in 0..TICKS_PROPAGANDA {
        mundo.avancar_tick();
        assert!(mundo.comandos_pendentes.is_empty());
        assert!(mundo.comandos_do_tick.is_empty());
        assert_eq!(mundo.jogadores[&1].seq, 2, "tick {tick}");
        let sudito = &mundo.suditos[&7];
        if tick < TICKS_PROPAGANDA - 1 {
            assert_eq!(sudito.propaganda_ticks, tick + 1, "tick {tick}");
            assert!(!sudito.convertido, "tick {tick}");
        }
    }

    let sudito = &mundo.suditos[&7];
    assert_eq!(sudito.propaganda_ticks, TICKS_PROPAGANDA);
    assert!(sudito.convertido);
    assert_eq!(mundo.jogadores[&1].propaganda_alvo, Some(7));
}

#[test]
fn dupla_propaganda_no_mesmo_tick_nao_acelera() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let ponto = (0.25, 0.0);
    mundo.adicionar_sudito(7, ponto);
    garantir_nivel(&mut mundo, 1, 3);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    let mut seq = 2_i64;
    // Dois comandos válidos por tick não podem valer dois ticks de exposição.
    for tick in 0..(TICKS_PROPAGANDA - 1) {
        mundo.agendar_comando(comando_propaganda(1, seq, seq, ponto));
        seq += 1;
        mundo.agendar_comando(comando_propaganda(1, seq, seq, ponto));
        seq += 1;
        mundo.avancar_tick();
        assert_eq!(mundo.suditos[&7].propaganda_ticks, 1 + tick, "tick {tick}");
        assert!(!mundo.suditos[&7].convertido, "tick {tick}");
    }

    mundo.agendar_comando(comando_propaganda(1, seq, seq, ponto));
    seq += 1;
    mundo.agendar_comando(comando_propaganda(1, seq, seq, ponto));
    mundo.avancar_tick();

    let sudito = &mundo.suditos[&7];
    assert_eq!(sudito.propaganda_ticks, TICKS_PROPAGANDA);
    assert!(sudito.convertido);
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.seq, seq);
    assert_eq!(jogador.request_id, seq);
}

#[test]
fn hash_reflete_suditos() {
    let mut primeira = Mundo::new();
    let mut segunda = Mundo::new();
    for mundo in [&mut primeira, &mut segunda] {
        mundo.adicionar_jogador(1);
    }
    let sem_suditos = primeira.hash_estado();
    primeira.adicionar_sudito(7, (0.5, 0.0));
    primeira.adicionar_sudito(2, (-0.5, 0.0));
    // Ordem de inserção distinta: a iteração do BTreeMap é canônica.
    segunda.adicionar_sudito(2, (-0.5, 0.0));
    segunda.adicionar_sudito(7, (0.5, 0.0));
    assert_ne!(primeira.hash_estado(), sem_suditos);
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(sudito) = primeira.suditos.get_mut(&2) {
        sudito.convertido = true;
        sudito.propaganda_ticks = TICKS_PROPAGANDA;
        sudito.reversao_ticks = TICKS_REVERSAO_SUDITO;
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    if let Some(sudito) = segunda.suditos.get_mut(&2) {
        sudito.convertido = true;
        sudito.propaganda_ticks = TICKS_PROPAGANDA;
        sudito.reversao_ticks = TICKS_REVERSAO_SUDITO;
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(sudito) = primeira.suditos.get_mut(&7) {
        sudito.posicao = (0.75, 0.0);
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());

    let mut com_alvo = Mundo::new();
    com_alvo.adicionar_jogador(1);
    let hash_sem_alvo = com_alvo.hash_estado();
    if let Some(jogador) = com_alvo.jogadores.get_mut(&1) {
        jogador.propaganda_alvo = Some(7);
    }
    assert_ne!(com_alvo.hash_estado(), hash_sem_alvo);
}

#[test]
fn movimento_cancela_propaganda() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let ponto = (0.25, 0.0);
    let fora = (0.25, 0.5);
    mundo.adicionar_sudito(7, ponto);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();
    agendar_propaganda(&mut mundo, 1, 2, 2, ponto);
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].propaganda_alvo, Some(7));
    assert_eq!(mundo.suditos[&7].propaganda_ticks, 1);

    agendar_mover(&mut mundo, 1, 3, 3, fora);
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.posicao, fora);
    assert_eq!(jogador.propaganda_alvo, None);
    // O auto-avanço ocorre antes do `mover`, mas a saída zera o acúmulo do alvo.
    assert_eq!(mundo.suditos[&7].propaganda_ticks, 0);

    for _ in 0..TICKS_PROPAGANDA {
        mundo.avancar_tick();
    }
    assert!(!mundo.suditos[&7].convertido);
    assert_eq!(mundo.suditos[&7].propaganda_ticks, 0);

    // Um `mover` para o mesmo ponto não cancela o alvo recém-fixado.
    mundo.adicionar_sudito(8, fora);
    let seq = 4 + TICKS_PROPAGANDA;
    agendar_propaganda(&mut mundo, 1, seq, seq, fora);
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].propaganda_alvo, Some(8));
    let seq = seq + 1;
    agendar_mover(&mut mundo, 1, seq, seq, fora);
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.propaganda_alvo, Some(8));
    assert_eq!(mundo.suditos[&8].propaganda_ticks, 2);
}

#[test]
fn dois_jogadores_nao_aceleram_propaganda() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    let ponto = (0.25, 0.0);
    mundo.adicionar_sudito(7, ponto);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    agendar_mover(&mut mundo, 2, 1, 1, ponto);
    mundo.avancar_tick();

    // Comandos de dois pares no mesmo ponto, somados ao auto-avanço, valem 1 tick.
    for tick in 0..TICKS_PROPAGANDA {
        let seq = 2 + tick;
        agendar_propaganda(&mut mundo, 1, seq, seq, ponto);
        agendar_propaganda(&mut mundo, 2, seq, seq, ponto);
        mundo.avancar_tick();
        let sudito = &mundo.suditos[&7];
        if tick < TICKS_PROPAGANDA - 1 {
            assert_eq!(sudito.propaganda_ticks, tick + 1, "tick {tick}");
            assert!(!sudito.convertido, "tick {tick}");
        }
    }

    let sudito = &mundo.suditos[&7];
    assert_eq!(sudito.propaganda_ticks, TICKS_PROPAGANDA);
    assert!(sudito.convertido);
    assert_eq!(mundo.jogadores[&1].propaganda_alvo, Some(7));
    assert_eq!(mundo.jogadores[&2].propaganda_alvo, Some(7));
}

#[test]
fn ataque_custa_30_e_causa_10_dano() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    let ponto = (0.5, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    agendar_mover(&mut mundo, 2, 1, 1, ponto);
    mundo.avancar_tick();

    agendar_ataque(&mut mundo, 1, 2, 2, ponto);
    mundo.avancar_tick();
    // A canalização começa debitando Fôlego; o dano só sai ao completar 1,2 s.
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_ATAQUE_FOLEGO
    );
    assert_eq!(mundo.jogadores[&1].ataque_forte_ticks, 1);
    assert_eq!(mundo.jogadores[&1].ataque_forte_alvo, Some(2));
    assert_eq!(mundo.jogadores[&2].vida, 100);
    assert_eq!(mundo.jogadores[&1].combate_ticks, TICKS_COMBATE);
    assert_eq!(mundo.jogadores[&2].combate_ticks, 0);

    concluir_ataque_forte(&mut mundo);
    assert_eq!(mundo.jogadores[&2].vida, 100 - DANO_ATAQUE);
    assert_eq!(mundo.jogadores[&1].combate_ticks, TICKS_COMBATE);
    assert_eq!(mundo.jogadores[&2].combate_ticks, TICKS_COMBATE);
    assert_eq!(
        mundo.jogadores[&1].ataque_forte_recarga_ticks,
        RECARGA_ATAQUE_FORTE_TICKS
    );

    if let Some(alvo) = mundo.jogadores.get_mut(&2) {
        alvo.vida = 5;
    }
    if let Some(atacante) = mundo.jogadores.get_mut(&1) {
        atacante.folego = FOLEGO_MAXIMO;
        atacante.ataque_forte_recarga_ticks = 0;
    }
    agendar_ataque(&mut mundo, 1, 3, 3, ponto);
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_ATAQUE_FOLEGO
    );
    concluir_ataque_forte(&mut mundo);
    assert_eq!(mundo.jogadores[&2].vida, 0);
}

#[test]
fn ataque_forte_canaliza_recarrega_e_cancela_ao_mover() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    let ponto = (0.5, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    agendar_mover(&mut mundo, 2, 1, 1, ponto);
    mundo.avancar_tick();

    // A canalização de 1,2 s (36 ticks) só aplica o dano no último tick.
    agendar_ataque(&mut mundo, 1, 2, 2, ponto);
    mundo.avancar_tick();
    for _ in 1..TICKS_CANALIZACAO_ATAQUE_FORTE - 1 {
        mundo.avancar_tick();
        assert_eq!(mundo.jogadores[&2].vida, 100);
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&2].vida, 100 - DANO_ATAQUE);

    // A recarga de 6 s (180 ticks) recusa `atacar_forte` pela validação.
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "atacar_forte", 3, 3, Some(ponto)),
        Err(CodigoRecusa::AtaqueForteEmRecarga)
    );
    for _ in 0..RECARGA_ATAQUE_FORTE_TICKS {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].ataque_forte_recarga_ticks, 0);
    assert!(ValidacaoComandos::validar(&mundo, 1, "atacar_forte", 3, 3, Some(ponto)).is_ok());

    // Mover cancela a canalização sem aplicar dano nem ligar recarga.
    let mut cancelado = Mundo::new();
    cancelado.adicionar_jogador(1);
    cancelado.adicionar_jogador(2);
    agendar_mover(&mut cancelado, 1, 1, 1, ponto);
    agendar_mover(&mut cancelado, 2, 1, 1, ponto);
    cancelado.avancar_tick();
    agendar_ataque(&mut cancelado, 1, 2, 2, ponto);
    cancelado.avancar_tick();
    agendar_mover(&mut cancelado, 1, 3, 3, (0.0, 0.0));
    cancelado.avancar_tick();
    assert_eq!(cancelado.jogadores[&1].ataque_forte_ticks, 0);
    assert_eq!(cancelado.jogadores[&1].ataque_forte_alvo, None);
    for _ in 0..TICKS_CANALIZACAO_ATAQUE_FORTE {
        cancelado.avancar_tick();
    }
    assert_eq!(cancelado.jogadores[&2].vida, 100);
    assert_eq!(cancelado.jogadores[&1].ataque_forte_recarga_ticks, 0);
}

#[test]
fn ataque_forte_cancela_por_dano_morte_do_alvo_e_atacante_morto() {
    let ponto = (0.5, 0.0);

    // Dano no atacante cancela a canalização sem dano nem recarga.
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    agendar_mover(&mut mundo, 2, 1, 1, ponto);
    mundo.avancar_tick();
    agendar_ataque(&mut mundo, 1, 2, 2, ponto);
    mundo.avancar_tick();
    mundo.aplicar_dano_a_jogador(1, 1);
    assert_eq!(mundo.jogadores[&1].ataque_forte_ticks, 0);
    assert_eq!(mundo.jogadores[&1].ataque_forte_alvo, None);
    for _ in 0..TICKS_CANALIZACAO_ATAQUE_FORTE {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&2].vida, 100);
    assert_eq!(mundo.jogadores[&1].ataque_forte_recarga_ticks, 0);

    // Atacante morto não valida, não inicia canalização e tem a canalização cancelada.
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.vida = 0;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "atacar_forte", 3, 3, Some(ponto)),
        Err(CodigoRecusa::AcaoBloqueada)
    );
    mundo.agendar_comando(comando_ataque(1, 4, 4, ponto));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].ataque_forte_alvo, None);
    assert_eq!(mundo.jogadores[&1].ataque_forte_ticks, 0);

    // Alvo morto cancela a canalização em curso.
    let mut alvo_morto = Mundo::new();
    alvo_morto.adicionar_jogador(1);
    alvo_morto.adicionar_jogador(2);
    agendar_mover(&mut alvo_morto, 1, 1, 1, ponto);
    agendar_mover(&mut alvo_morto, 2, 1, 1, ponto);
    alvo_morto.avancar_tick();
    agendar_ataque(&mut alvo_morto, 1, 2, 2, ponto);
    alvo_morto.avancar_tick();
    if let Some(alvo) = alvo_morto.jogadores.get_mut(&2) {
        alvo.vida = 0;
    }
    for _ in 0..TICKS_CANALIZACAO_ATAQUE_FORTE {
        alvo_morto.avancar_tick();
    }
    assert_eq!(alvo_morto.jogadores[&1].ataque_forte_ticks, 0);
    assert_eq!(alvo_morto.jogadores[&1].ataque_forte_alvo, None);
    assert_eq!(alvo_morto.jogadores[&1].ataque_forte_recarga_ticks, 0);
    assert_eq!(alvo_morto.jogadores[&2].vida, 0);

    // Alvo fora de alcance cancela a canalização.
    let mut fora = Mundo::new();
    fora.adicionar_jogador(1);
    fora.adicionar_jogador(2);
    agendar_mover(&mut fora, 1, 1, 1, ponto);
    agendar_mover(&mut fora, 2, 1, 1, ponto);
    fora.avancar_tick();
    agendar_ataque(&mut fora, 1, 2, 2, ponto);
    fora.avancar_tick();
    if let Some(alvo) = fora.jogadores.get_mut(&2) {
        alvo.posicao = (5.0, 0.0);
    }
    for _ in 0..TICKS_CANALIZACAO_ATAQUE_FORTE {
        fora.avancar_tick();
    }
    assert_eq!(fora.jogadores[&1].ataque_forte_ticks, 0);
    assert_eq!(fora.jogadores[&2].vida, 100);
}

#[test]
fn ataque_forte_hash_cobre_campos() {
    let mut base = Mundo::new();
    base.adicionar_jogador(1);
    let original = base.hash_estado();

    let mut ticks = base.clone();
    if let Some(jogador) = ticks.jogadores.get_mut(&1) {
        jogador.ataque_forte_ticks = 1;
    }
    assert_ne!(ticks.hash_estado(), original);

    let mut alvo = base.clone();
    if let Some(jogador) = alvo.jogadores.get_mut(&1) {
        jogador.ataque_forte_alvo = Some(2);
    }
    assert_ne!(alvo.hash_estado(), original);

    let mut recarga = base.clone();
    if let Some(jogador) = recarga.jogadores.get_mut(&1) {
        jogador.ataque_forte_recarga_ticks = 1;
    }
    assert_ne!(recarga.hash_estado(), original);
}

#[test]
fn ataque_fora_de_alcance_recusado() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    let ponto = (3.0, 0.0);
    for (seq, destino) in [(1, (1.0, 0.0)), (2, (2.0, 0.0)), (3, ponto)] {
        agendar_mover(&mut mundo, 2, seq, seq, destino);
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&2].posicao, ponto);

    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "atacar_forte", 1, 1, Some(ponto)),
        Err(CodigoRecusa::AlvoInvalido),
    );
    // Comando forjado sem validação também não altera o estado.
    mundo.agendar_comando(comando_ataque(1, 1, 1, ponto));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].folego, FOLEGO_MAXIMO);
    assert_eq!(mundo.jogadores[&2].vida, 100);
    assert_eq!(mundo.jogadores[&1].combate_ticks, 0);
}

#[test]
fn folego_insuficiente_recusa() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_ATAQUE_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "atacar_forte", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::FolegoInsuficiente),
    );

    mundo.agendar_comando(comando_ataque(1, 1, 1, (0.0, 0.0)));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].folego, CUSTO_ATAQUE_FOLEGO - 1);
    assert_eq!(mundo.jogadores[&2].vida, 100);
    assert_eq!(mundo.jogadores[&2].combate_ticks, 0);
}

#[test]
fn regenera_10_por_segundo_fora_de_combate() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = 50;
    }

    // A 30 Hz, +1 a cada 3 ticks equivale a 10 Fôlego por segundo.
    for acumulado in 1..TICKS_REGENERACAO_FORA_COMBATE {
        mundo.avancar_tick();
        assert_eq!(mundo.jogadores[&1].folego, 50, "tick {acumulado}");
        assert_eq!(mundo.jogadores[&1].folego_ticks, acumulado);
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].folego, 51);
    assert_eq!(mundo.jogadores[&1].folego_ticks, 0);

    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
        jogador.folego_ticks = 0;
    }
    for _ in 0..(TICKS_REGENERACAO_FORA_COMBATE * 2) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].folego, FOLEGO_MAXIMO);
    assert_eq!(mundo.jogadores[&1].folego_ticks, 0);
}

#[test]
fn regenera_5_por_segundo_em_combate() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = 50;
        jogador.combate_ticks = TICKS_COMBATE;
    }

    // A 30 Hz, +1 a cada 6 ticks equivale a 5 Fôlego por segundo em combate.
    for acumulado in 1..TICKS_REGENERACAO_COMBATE {
        mundo.avancar_tick();
        assert_eq!(mundo.jogadores[&1].folego, 50, "tick {acumulado}");
        assert_eq!(mundo.jogadores[&1].folego_ticks, acumulado);
        assert_eq!(mundo.jogadores[&1].combate_ticks, TICKS_COMBATE - acumulado);
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].folego, 51);
    assert_eq!(mundo.jogadores[&1].folego_ticks, 0);
    assert_eq!(
        mundo.jogadores[&1].combate_ticks,
        TICKS_COMBATE - TICKS_REGENERACAO_COMBATE,
    );

    let mut decay = Mundo::new();
    decay.adicionar_jogador(1);
    if let Some(jogador) = decay.jogadores.get_mut(&1) {
        jogador.folego = 0;
        jogador.combate_ticks = TICKS_COMBATE;
    }
    for _ in 0..TICKS_COMBATE {
        decay.avancar_tick();
    }
    assert_eq!(decay.jogadores[&1].combate_ticks, 0);
    assert_eq!(
        decay.jogadores[&1].folego,
        TICKS_COMBATE / TICKS_REGENERACAO_COMBATE,
    );
}

#[test]
fn hash_reflete_folego_e_vida() {
    let mut primeira = Mundo::new();
    let mut segunda = Mundo::new();
    for mundo in [&mut primeira, &mut segunda] {
        mundo.adicionar_jogador(1);
        mundo.adicionar_jogador(2);
    }
    let mut anterior = primeira.hash_estado();
    assert_eq!(anterior, segunda.hash_estado());

    if let Some(jogador) = primeira.jogadores.get_mut(&1) {
        jogador.folego = 70;
    }
    let proximo = primeira.hash_estado();
    assert_ne!(proximo, anterior);
    anterior = proximo;

    if let Some(jogador) = primeira.jogadores.get_mut(&1) {
        jogador.folego_ticks = 2;
    }
    let proximo = primeira.hash_estado();
    assert_ne!(proximo, anterior);
    anterior = proximo;

    if let Some(jogador) = primeira.jogadores.get_mut(&2) {
        jogador.combate_ticks = TICKS_COMBATE;
    }
    let proximo = primeira.hash_estado();
    assert_ne!(proximo, anterior);
    anterior = proximo;

    if let Some(jogador) = primeira.jogadores.get_mut(&2) {
        jogador.vida = 90;
    }
    assert_ne!(primeira.hash_estado(), anterior);

    if let Some(jogador) = segunda.jogadores.get_mut(&1) {
        jogador.folego = 70;
        jogador.folego_ticks = 2;
    }
    if let Some(jogador) = segunda.jogadores.get_mut(&2) {
        jogador.combate_ticks = TICKS_COMBATE;
        jogador.vida = 90;
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());
}

#[test]
fn um_ataque_por_jogador_por_tick() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    let ponto = (0.5, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    agendar_mover(&mut mundo, 2, 1, 1, ponto);
    mundo.avancar_tick();

    agendar_ataque(&mut mundo, 1, 2, 2, ponto);
    agendar_ataque(&mut mundo, 1, 3, 3, ponto);
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_ATAQUE_FOLEGO
    );
    assert_eq!(mundo.jogadores[&2].vida, 100);
    concluir_ataque_forte(&mut mundo);
    assert_eq!(mundo.jogadores[&2].vida, 100 - DANO_ATAQUE);

    let outro_ponto = (1.5, 0.0);
    let mut outro = Mundo::new();
    for peer_id in 1..=3 {
        outro.adicionar_jogador(peer_id);
    }
    agendar_mover(&mut outro, 1, 1, 1, ponto);
    agendar_mover(&mut outro, 2, 1, 1, ponto);
    agendar_mover(&mut outro, 3, 1, 1, (0.75, 0.0));
    outro.avancar_tick();
    agendar_mover(&mut outro, 3, 2, 2, outro_ponto);
    outro.avancar_tick();

    agendar_ataque(&mut outro, 1, 2, 2, outro_ponto);
    agendar_ataque(&mut outro, 2, 2, 2, outro_ponto);
    outro.avancar_tick();
    assert_eq!(
        outro.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_ATAQUE_FOLEGO
    );
    assert_eq!(
        outro.jogadores[&2].folego,
        FOLEGO_MAXIMO - CUSTO_ATAQUE_FOLEGO
    );
    concluir_ataque_forte(&mut outro);
    assert_eq!(outro.jogadores[&3].vida, 100 - 2 * DANO_ATAQUE);
    for peer_id in 1..=3 {
        assert_eq!(outro.jogadores[&peer_id].combate_ticks, TICKS_COMBATE);
    }
}

#[test]
fn comando_invalido_nao_suprime_ataque_valido_no_mesmo_tick() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    let ponto = (0.5, 0.0);
    agendar_mover(&mut mundo, 1, 1, 1, ponto);
    agendar_mover(&mut mundo, 2, 1, 1, ponto);
    mundo.avancar_tick();

    // Destino sem alvo: comando inválido, mas primeiro na fila do mesmo tick.
    mundo.agendar_comando(comando_ataque(1, 2, 2, (9.0, 9.0)));
    agendar_ataque(&mut mundo, 1, 3, 3, ponto);
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_ATAQUE_FOLEGO
    );
    assert_eq!(mundo.jogadores[&2].vida, 100);
    concluir_ataque_forte(&mut mundo);

    assert_eq!(mundo.jogadores[&2].vida, 100 - DANO_ATAQUE);
    assert_eq!(mundo.jogadores[&1].combate_ticks, TICKS_COMBATE);
    assert_eq!(mundo.jogadores[&2].combate_ticks, TICKS_COMBATE);
}

#[test]
fn ilha_controlada_apos_300_ticks() {
    let mut mundo = Mundo::new();
    mundo.adicionar_sudito(7, (0.25, 0.0));
    mundo.adicionar_ilha(3);
    assert!(!mundo.ilhas[&3].controlada);
    assert_eq!(mundo.ilhas[&3].controle_ticks, 0);

    if let Some(sudito) = mundo.suditos.get_mut(&7) {
        sudito.convertido = true;
    }
    for _ in 0..(TICKS_CONTROLE_ILHA - 1) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.ilhas[&3].controle_ticks, TICKS_CONTROLE_ILHA - 1);
    assert!(!mundo.ilhas[&3].controlada);
    assert!(mundo.sinais.is_empty());

    mundo.avancar_tick();
    assert_eq!(mundo.ilhas[&3].controle_ticks, TICKS_CONTROLE_ILHA);
    assert!(mundo.ilhas[&3].controlada);
    assert_eq!(
        mundo.sinais.iter().map(String::as_str).collect::<Vec<_>>(),
        vec!["ilha_convertida:3"]
    );

    mundo.avancar_tick();
    assert_eq!(mundo.ilhas[&3].controle_ticks, TICKS_CONTROLE_ILHA);
    assert_eq!(mundo.sinais.len(), 1);
}

#[test]
fn sem_sudito_ilha_perdida_sinal() {
    let mut mundo = Mundo::new();
    mundo.adicionar_ilha(5);
    for _ in 0..TICKS_CONTROLE_ILHA {
        mundo.avancar_tick();
    }
    assert!(!mundo.ilhas[&5].controlada);
    assert_eq!(mundo.ilhas[&5].controle_ticks, 0);
    assert!(
        mundo.sinais.is_empty(),
        "ilha nunca controlada não emite sinal"
    );

    mundo.adicionar_sudito(7, (0.25, 0.0));
    if let Some(sudito) = mundo.suditos.get_mut(&7) {
        sudito.convertido = true;
    }
    for _ in 0..10 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.ilhas[&5].controle_ticks, 10);

    if let Some(sudito) = mundo.suditos.get_mut(&7) {
        sudito.convertido = false;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.ilhas[&5].controle_ticks, 0);
    assert!(!mundo.ilhas[&5].controlada);
    assert_eq!(
        mundo.sinais.iter().map(String::as_str).collect::<Vec<_>>(),
        vec!["ilha_perdida:5"]
    );

    if let Some(sudito) = mundo.suditos.get_mut(&7) {
        sudito.convertido = true;
    }
    for _ in 0..TICKS_CONTROLE_ILHA {
        mundo.avancar_tick();
    }
    assert!(mundo.ilhas[&5].controlada);
    assert_eq!(
        mundo.sinais.iter().map(String::as_str).collect::<Vec<_>>(),
        vec!["ilha_perdida:5", "ilha_convertida:5"]
    );

    if let Some(sudito) = mundo.suditos.get_mut(&7) {
        sudito.convertido = false;
    }
    mundo.avancar_tick();
    assert!(!mundo.ilhas[&5].controlada);
    assert_eq!(mundo.ilhas[&5].controle_ticks, 0);
    assert_eq!(
        mundo.sinais.iter().map(String::as_str).collect::<Vec<_>>(),
        vec!["ilha_perdida:5", "ilha_convertida:5", "ilha_perdida:5"]
    );
    for _ in 0..5 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.sinais.len(), 3);

    // Uma interrupção no meio zera a contagem contínua.
    let mut interrompida = Mundo::new();
    interrompida.adicionar_ilha(9);
    interrompida.adicionar_sudito(1, (0.25, 0.0));
    if let Some(sudito) = interrompida.suditos.get_mut(&1) {
        sudito.convertido = true;
    }
    for _ in 0..150 {
        interrompida.avancar_tick();
    }
    if let Some(sudito) = interrompida.suditos.get_mut(&1) {
        sudito.convertido = false;
    }
    interrompida.avancar_tick();
    if let Some(sudito) = interrompida.suditos.get_mut(&1) {
        sudito.convertido = true;
    }
    for _ in 0..150 {
        interrompida.avancar_tick();
    }
    assert_eq!(interrompida.ilhas[&9].controle_ticks, 150);
    assert!(!interrompida.ilhas[&9].controlada);
}

#[test]
fn hash_reflete_ilhas_e_sinais() {
    let mut primeira = Mundo::new();
    let mut segunda = Mundo::new();
    let sem_ilhas = primeira.hash_estado();
    assert_eq!(sem_ilhas, segunda.hash_estado());

    primeira.adicionar_ilha(2);
    primeira.adicionar_ilha(7);
    // Ordem de inserção distinta: a iteração do BTreeMap é canônica.
    segunda.adicionar_ilha(7);
    segunda.adicionar_ilha(2);
    assert_ne!(primeira.hash_estado(), sem_ilhas);
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(ilha) = primeira.ilhas.get_mut(&7) {
        ilha.controle_ticks = 123;
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    if let Some(ilha) = segunda.ilhas.get_mut(&7) {
        ilha.controle_ticks = 123;
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(ilha) = primeira.ilhas.get_mut(&2) {
        ilha.controlada = true;
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    if let Some(ilha) = segunda.ilhas.get_mut(&2) {
        ilha.controlada = true;
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    primeira.sinais.push_back("ilha_convertida:2".to_string());
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    segunda.sinais.push_back("ilha_convertida:2".to_string());
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    // A ordem FIFO faz parte do hash.
    primeira.sinais.push_back("ilha_perdida:7".to_string());
    segunda.sinais.push_front("ilha_perdida:7".to_string());
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    segunda.sinais.pop_front();
    segunda.sinais.push_back("ilha_perdida:7".to_string());
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    // Reiniciar uma ilha existente também altera o hash.
    primeira.adicionar_ilha(2);
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
}

#[test]
fn duas_ilhas_controle_deterministico() {
    let mut primeira = Mundo::new();
    let mut segunda = Mundo::new();
    for mundo in [&mut primeira, &mut segunda] {
        mundo.adicionar_sudito(7, (0.25, 0.0));
        if let Some(sudito) = mundo.suditos.get_mut(&7) {
            sudito.convertido = true;
        }
    }
    primeira.adicionar_ilha(2);
    primeira.adicionar_ilha(7);
    segunda.adicionar_ilha(7);
    segunda.adicionar_ilha(2);

    for _ in 0..TICKS_CONTROLE_ILHA {
        primeira.avancar_tick();
        segunda.avancar_tick();
    }
    for mundo in [&primeira, &segunda] {
        assert!(mundo.ilhas[&2].controlada);
        assert!(mundo.ilhas[&7].controlada);
        assert_eq!(mundo.ilhas[&2].controle_ticks, TICKS_CONTROLE_ILHA);
        assert_eq!(mundo.ilhas[&7].controle_ticks, TICKS_CONTROLE_ILHA);
        assert_eq!(
            mundo.sinais.iter().map(String::as_str).collect::<Vec<_>>(),
            vec!["ilha_convertida:2", "ilha_convertida:7"]
        );
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    for mundo in [&mut primeira, &mut segunda] {
        if let Some(sudito) = mundo.suditos.get_mut(&7) {
            sudito.convertido = false;
        }
        mundo.avancar_tick();
        assert_eq!(
            mundo.sinais.iter().map(String::as_str).collect::<Vec<_>>(),
            vec![
                "ilha_convertida:2",
                "ilha_convertida:7",
                "ilha_perdida:2",
                "ilha_perdida:7"
            ]
        );
        assert!(!mundo.ilhas[&2].controlada);
        assert!(!mundo.ilhas[&7].controlada);
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());
}

/// Posições fixas dos Nós do protótipo (`[HIPÓTESE]`), usadas pelos testes.
#[must_use]
fn posicoes_nos() -> [(u64, (f64, f64)); 3] {
    [(1, (0.5, 0.0)), (2, (1.5, 0.0)), (3, (2.5, 0.0))]
}

/// Monta um comando de Nó com os monotônicos já preenchidos.
#[must_use]
fn comando_no(peer_id: u64, acao: &str, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: acao.to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda uma ação de Nó somente após validá-la contra o estado corrente.
fn agendar_no(
    mundo: &mut Mundo,
    peer_id: u64,
    acao: &str,
    seq: i64,
    request_id: i64,
    ponto: (f64, f64),
) {
    garantir_nivel(mundo, peer_id, 6);
    assert!(ValidacaoComandos::validar(mundo, peer_id, acao, seq, request_id, Some(ponto)).is_ok());
    mundo.agendar_comando(comando_no(peer_id, acao, seq, request_id, ponto));
}

/// Move um jogador até `destino` em passos válidos de no máximo 1 metro.
fn posicionar_jogador(mundo: &mut Mundo, peer_id: u64, seq_inicial: i64, destino: (f64, f64)) {
    let (mut x, mut y) = mundo.jogadores[&peer_id].posicao;
    let mut seq = seq_inicial;
    while (x - destino.0).abs() > 1e-12 || (y - destino.1).abs() > 1e-12 {
        if (x - destino.0).abs() > 1e-12 {
            x = if destino.0 > x {
                (x + 1.0).min(destino.0)
            } else {
                (x - 1.0).max(destino.0)
            };
        } else {
            y = if destino.1 > y {
                (y + 1.0).min(destino.1)
            } else {
                (y - 1.0).max(destino.1)
            };
        }
        agendar_mover(mundo, peer_id, seq, seq, (x, y));
        mundo.avancar_tick();
        seq += 1;
    }
}

#[test]
fn no_convertido_apos_600_ticks() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_no(1, (0.5, 0.0));
    let seq = 1;
    posicionar_jogador(&mut mundo, 1, seq, (0.5, 0.0));

    agendar_no(&mut mundo, 1, "propaganda_no", 10, 10, (0.5, 0.0));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].no_alvo, Some(1));
    assert_eq!(mundo.nos[&1].propaganda_ticks, 1);
    assert!(!mundo.nos[&1].convertido);

    for _ in 1..TICKS_PROPAGANDA_NO {
        mundo.avancar_tick();
    }
    let no = &mundo.nos[&1];
    assert_eq!(no.propaganda_ticks, TICKS_PROPAGANDA_NO);
    assert!(no.convertido);
    assert_eq!(
        mundo.resistencia_ideologica,
        RESISTENCIA_INICIAL - CONTRIBUICAO_NO
    );
    assert!(mundo.resultado.is_none());

    for _ in 0..3 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.nos[&1].propaganda_ticks, TICKS_PROPAGANDA_NO);
    assert_eq!(
        mundo.resistencia_ideologica,
        RESISTENCIA_INICIAL - CONTRIBUICAO_NO
    );
}

#[test]
fn dano_nao_converte_no_e_respeita_teto() {
    let mut mundo = Mundo::new();
    for (id, _) in posicoes_nos() {
        mundo.adicionar_jogador(id);
    }
    for (id, posicao) in posicoes_nos() {
        mundo.adicionar_no(id, posicao);
    }
    for (id, posicao) in posicoes_nos() {
        posicionar_jogador(&mut mundo, id, 1, posicao);
    }
    // Sem progresso prévio de Propaganda, nenhum auto-avanço converte um Nó antes
    // dos ataques. O teto de 20 é global: só o primeiro Nó atacado sofre dano.

    for (id, posicao) in posicoes_nos() {
        agendar_no(&mut mundo, id, "atacar_no", 10, 10, posicao);
    }
    mundo.avancar_tick();

    assert_eq!(
        mundo.resistencia_ideologica,
        RESISTENCIA_INICIAL - DANO_MAXIMO_NOS
    );
    // O primeiro Nó atacado (menor id) recebe o dano e 600 ticks de inatividade;
    // os demais encontram a Resistência no piso e não entram em inatividade.
    let primeiro_id = posicoes_nos()[0].0;
    for (id, _) in posicoes_nos() {
        assert!(!mundo.nos[&id].convertido);
        assert_eq!(mundo.nos[&id].propaganda_ticks, 0);
        let inatividade = if id == primeiro_id {
            TICKS_INATIVIDADE_NO
        } else {
            0
        };
        assert_eq!(mundo.nos[&id].inativo_ticks, inatividade);
    }

    for _ in 0..TICKS_INATIVIDADE_NO {
        mundo.avancar_tick();
    }
    for (id, _) in posicoes_nos() {
        assert_eq!(mundo.nos[&id].inativo_ticks, 0);
    }
    assert_eq!(mundo.nos[&1].propaganda_ticks, 0);
    assert!(mundo.resultado.is_none());

    // Com a Resistência no piso derivado, o ataque tem dano zero: não converte
    // Nó nem reinicia a inatividade.
    for (id, posicao) in posicoes_nos() {
        agendar_no(&mut mundo, id, "atacar_no", 11, 11, posicao);
    }
    mundo.avancar_tick();
    assert_eq!(
        mundo.resistencia_ideologica,
        RESISTENCIA_INICIAL - DANO_MAXIMO_NOS
    );
    for (id, _) in posicoes_nos() {
        assert!(!mundo.nos[&id].convertido);
        assert_eq!(mundo.nos[&id].inativo_ticks, 0);
    }
}

#[test]
fn tres_nos_geram_vitoria() {
    let mut mundo = Mundo::new();
    for (id, _) in posicoes_nos() {
        mundo.adicionar_jogador(id);
    }
    for (id, posicao) in posicoes_nos() {
        mundo.adicionar_no(id, posicao);
    }
    for (id, posicao) in posicoes_nos() {
        posicionar_jogador(&mut mundo, id, 1, posicao);
    }
    for (id, posicao) in posicoes_nos() {
        agendar_no(&mut mundo, id, "propaganda_no", 10, 10, posicao);
    }
    mundo.avancar_tick();

    for _ in 1..TICKS_PROPAGANDA_NO {
        mundo.avancar_tick();
    }
    for (id, _) in posicoes_nos() {
        assert!(mundo.nos[&id].convertido);
    }
    assert_eq!(mundo.resistencia_ideologica, 10);
    assert!(mundo.resultado.is_none());

    mundo.avancar_tick();
    assert_eq!(mundo.resistencia_ideologica, 0);
    assert_eq!(mundo.resultado, Some(ResultadoPartida::Vitoria));

    for _ in 0..3 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.resistencia_ideologica, 0);
    assert_eq!(mundo.resultado, Some(ResultadoPartida::Vitoria));
}

#[test]
fn dano_nao_bloqueia_vitoria() {
    let mut mundo = Mundo::new();
    for (id, _) in posicoes_nos() {
        mundo.adicionar_jogador(id);
    }
    for (id, posicao) in posicoes_nos() {
        mundo.adicionar_no(id, posicao);
    }
    for (id, posicao) in posicoes_nos() {
        posicionar_jogador(&mut mundo, id, 1, posicao);
    }

    // Dano prévio em todos os Nós: a Resistência para no teto derivado de 20.
    for (id, posicao) in posicoes_nos() {
        agendar_no(&mut mundo, id, "atacar_no", 10, 10, posicao);
    }
    mundo.avancar_tick();
    assert_eq!(
        mundo.resistencia_ideologica,
        RESISTENCIA_INICIAL - DANO_MAXIMO_NOS
    );
    for _ in 0..TICKS_INATIVIDADE_NO {
        mundo.avancar_tick();
    }

    for (id, posicao) in posicoes_nos() {
        agendar_no(&mut mundo, id, "propaganda_no", 20, 20, posicao);
    }
    mundo.avancar_tick();
    for _ in 1..TICKS_PROPAGANDA_NO {
        mundo.avancar_tick();
    }
    for (id, _) in posicoes_nos() {
        assert!(mundo.nos[&id].convertido);
    }
    // As duas primeiras conversões respeitam o piso; a última deixa a barra em 10.
    assert_eq!(mundo.resistencia_ideologica, 10);
    assert!(mundo.resultado.is_none());

    mundo.avancar_tick();
    assert_eq!(mundo.resistencia_ideologica, 0);
    assert_eq!(mundo.resultado, Some(ResultadoPartida::Vitoria));
}

#[test]
fn hash_inclui_acao_no() {
    let mut propaganda = Mundo::new();
    let mut ataque = Mundo::new();
    for mundo in [&mut propaganda, &mut ataque] {
        mundo.adicionar_jogador(1);
        mundo.adicionar_no(1, (0.5, 0.0));
        if let Some(no) = mundo.nos.get_mut(&1) {
            no.convertido = true;
        }
        posicionar_jogador(mundo, 1, 1, (0.5, 0.0));
    }
    assert_eq!(propaganda.hash_estado(), ataque.hash_estado());

    agendar_no(&mut propaganda, 1, "propaganda_no", 10, 10, (0.5, 0.0));
    propaganda.avancar_tick();
    agendar_no(&mut ataque, 1, "atacar_no", 10, 10, (0.5, 0.0));
    ataque.avancar_tick();
    assert_eq!(
        propaganda.jogadores[&1].no_alvo,
        ataque.jogadores[&1].no_alvo
    );
    assert_ne!(propaganda.hash_estado(), ataque.hash_estado());

    for mundo in [&mut propaganda, &mut ataque] {
        agendar_no(mundo, 1, "atacar_no", 11, 11, (0.5, 0.0));
        mundo.avancar_tick();
    }
    assert_eq!(propaganda.hash_estado(), ataque.hash_estado());
}

#[test]
fn hash_reflete_nos_e_resistencia() {
    let mut primeira = Mundo::new();
    let mut segunda = Mundo::new();
    let sem_nos = primeira.hash_estado();
    assert_eq!(sem_nos, segunda.hash_estado());

    for (id, posicao) in posicoes_nos() {
        primeira.adicionar_no(id, posicao);
    }
    for (id, posicao) in posicoes_nos().into_iter().rev() {
        segunda.adicionar_no(id, posicao);
    }
    assert_ne!(primeira.hash_estado(), sem_nos);
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    primeira.resistencia_ideologica -= CONTRIBUICAO_NO;
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    segunda.resistencia_ideologica -= CONTRIBUICAO_NO;
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(no) = primeira.nos.get_mut(&2) {
        no.convertido = true;
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    if let Some(no) = segunda.nos.get_mut(&2) {
        no.convertido = true;
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(no) = primeira.nos.get_mut(&2) {
        no.propaganda_ticks = 123;
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    if let Some(no) = segunda.nos.get_mut(&2) {
        no.propaganda_ticks = 123;
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(no) = primeira.nos.get_mut(&3) {
        no.inativo_ticks = TICKS_INATIVIDADE_NO;
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    if let Some(no) = segunda.nos.get_mut(&3) {
        no.inativo_ticks = TICKS_INATIVIDADE_NO;
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    primeira.resultado = Some(ResultadoPartida::Vitoria);
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    segunda.resultado = Some(ResultadoPartida::Vitoria);
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    primeira.adicionar_jogador(1);
    if let Some(jogador) = primeira.jogadores.get_mut(&1) {
        jogador.no_alvo = Some(1);
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    segunda.adicionar_jogador(1);
    if let Some(jogador) = segunda.jogadores.get_mut(&1) {
        jogador.no_alvo = Some(1);
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());
}

#[test]
fn atacar_no_inativo_recusado() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_no(1, (0.5, 0.0));
    posicionar_jogador(&mut mundo, 1, 1, (0.5, 0.0));

    agendar_no(&mut mundo, 1, "atacar_no", 10, 10, (0.5, 0.0));
    mundo.avancar_tick();
    assert_eq!(
        mundo.resistencia_ideologica,
        RESISTENCIA_INICIAL - DANO_MAXIMO_NOS
    );
    assert_eq!(mundo.nos[&1].inativo_ticks, TICKS_INATIVIDADE_NO);
    assert_eq!(mundo.jogadores[&1].no_alvo, Some(1));

    let recusado = ValidacaoComandos::validar(&mundo, 1, "atacar_no", 11, 11, Some((0.5, 0.0)));
    assert_eq!(recusado, Err(CodigoRecusa::DestinoInvalido));

    for _ in 0..TICKS_INATIVIDADE_NO {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.nos[&1].inativo_ticks, 0);
    assert!(ValidacaoComandos::validar(&mundo, 1, "atacar_no", 12, 12, Some((0.5, 0.0))).is_ok());
    agendar_no(&mut mundo, 1, "atacar_no", 12, 12, (0.5, 0.0));
    mundo.avancar_tick();
    assert_eq!(
        mundo.resistencia_ideologica,
        RESISTENCIA_INICIAL - DANO_MAXIMO_NOS
    );
    assert!(!mundo.nos[&1].convertido);
}

#[test]
fn derrota_por_timeout() {
    let mut antes = Mundo::new();
    antes.tick = TICKS_LIMITE_PARTIDA - 2;
    antes.avancar_tick();
    assert_eq!(antes.tick, TICKS_LIMITE_PARTIDA - 1);
    assert!(antes.resultado.is_none());

    let mut mundo = Mundo::new();
    mundo.tick = TICKS_LIMITE_PARTIDA - 1;
    mundo.avancar_tick();
    assert_eq!(mundo.tick, TICKS_LIMITE_PARTIDA);
    assert_eq!(mundo.resultado, Some(ResultadoPartida::DerrotaPorTempo));

    for _ in 0..3 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.resultado, Some(ResultadoPartida::DerrotaPorTempo));
}

#[test]
fn derrota_apos_tres_reconquistas() {
    let mut mundo = Mundo::new();
    for id in [1_u64, 2] {
        mundo.adicionar_ilha(id);
        if let Some(ilha) = mundo.ilhas.get_mut(&id) {
            ilha.controlada = true;
        }
    }
    mundo.avancar_tick();
    assert_eq!(
        mundo
            .ilhas_reconquistadas
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
    assert!(mundo.resultado.is_none());

    mundo.adicionar_ilha(3);
    if let Some(ilha) = mundo.ilhas.get_mut(&3) {
        ilha.controlada = true;
    }
    mundo.avancar_tick();
    assert_eq!(
        mundo
            .ilhas_reconquistadas
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
    assert_eq!(
        mundo.resultado,
        Some(ResultadoPartida::DerrotaPorReconquista)
    );
}

#[test]
fn vitoria_precede_derrota() {
    let mut mundo = Mundo::new();
    for (id, posicao) in posicoes_nos() {
        mundo.adicionar_no(id, posicao);
        if let Some(no) = mundo.nos.get_mut(&id) {
            no.convertido = true;
        }
    }
    for id in [7_u64, 2, 5] {
        mundo.adicionar_ilha(id);
        if let Some(ilha) = mundo.ilhas.get_mut(&id) {
            ilha.controlada = true;
        }
    }
    mundo.resistencia_ideologica = RESISTENCIA_INICIAL - 3 * CONTRIBUICAO_NO;
    mundo.tick = TICKS_LIMITE_PARTIDA - 1;

    mundo.avancar_tick();
    assert_eq!(mundo.tick, TICKS_LIMITE_PARTIDA);
    assert_eq!(mundo.ilhas_reconquistadas.len(), MAX_RECONQUISTAS);
    assert_eq!(mundo.resultado, Some(ResultadoPartida::Vitoria));

    for _ in 0..2 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.resultado, Some(ResultadoPartida::Vitoria));
}

#[test]
fn hash_reflete_derrota() {
    let mut primeiro = Mundo::new();
    let mut segundo = Mundo::new();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    primeiro.ilhas_reconquistadas.insert(7);
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    segundo.ilhas_reconquistadas.insert(7);
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    // A serialização em ordem crescente não depende da ordem de inserção.
    let mut ordem_a = Mundo::new();
    let mut ordem_b = Mundo::new();
    for id in [7, 2, 5] {
        ordem_a.ilhas_reconquistadas.insert(id);
    }
    for id in [5, 7, 2] {
        ordem_b.ilhas_reconquistadas.insert(id);
    }
    assert_eq!(ordem_a.hash_estado(), ordem_b.hash_estado());
    ordem_a.ilhas_reconquistadas.insert(9);
    assert_ne!(ordem_a.hash_estado(), ordem_b.hash_estado());

    primeiro.resultado = Some(ResultadoPartida::DerrotaPorTempo);
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    segundo.resultado = Some(ResultadoPartida::DerrotaPorTempo);
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    segundo.resultado = Some(ResultadoPartida::DerrotaPorReconquista);
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
}

#[test]
fn reconquista_duplicada_nao_conta() {
    let mut mundo = Mundo::new();
    mundo.adicionar_ilha(5);
    if let Some(ilha) = mundo.ilhas.get_mut(&5) {
        ilha.controlada = true;
    }
    mundo.avancar_tick();
    assert_eq!(
        mundo
            .ilhas_reconquistadas
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![5]
    );
    assert!(mundo.resultado.is_none());

    if let Some(ilha) = mundo.ilhas.get_mut(&5) {
        ilha.controlada = true;
    }
    mundo.avancar_tick();
    assert_eq!(
        mundo.sinais.iter().map(String::as_str).collect::<Vec<_>>(),
        vec!["ilha_perdida:5", "ilha_perdida:5"]
    );
    assert_eq!(
        mundo
            .ilhas_reconquistadas
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![5]
    );
    assert!(mundo.resultado.is_none());

    // Ilha latente sem progresso não emite sinal nem entra no conjunto.
    mundo.adicionar_ilha(9);
    for _ in 0..5 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.sinais.len(), 2);
    assert_eq!(
        mundo
            .ilhas_reconquistadas
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![5]
    );
    assert!(mundo.resultado.is_none());
}

/// A progressão usa somente o acumulador determinístico de cada jogador.
#[test]
fn nivel_sobe_apos_900_ticks() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    assert_eq!(mundo.jogadores[&1].funcao, Funcao::Artesao);
    assert_eq!(mundo.jogadores[&1].nivel, 1);
    assert_eq!(mundo.jogadores[&1].nivel_ticks, 0);

    for _ in 0..(TICKS_POR_NIVEL - 1) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].nivel, 1);
    assert_eq!(mundo.jogadores[&1].nivel_ticks, TICKS_POR_NIVEL - 1);

    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].nivel, 2);
    assert_eq!(mundo.jogadores[&1].nivel_ticks, 0);

    for _ in 0..TICKS_POR_NIVEL {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].nivel, 3);
    assert_eq!(mundo.jogadores[&1].nivel_ticks, 0);
}

/// O teto satura e congela o acumulador.
#[test]
fn nivel_teto_12() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    for _ in 0..(TICKS_POR_NIVEL * i64::from(NIVEL_MAXIMO - 1)) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].nivel, NIVEL_MAXIMO);
    assert_eq!(mundo.jogadores[&1].nivel_ticks, 0);

    for _ in 0..(3 * TICKS_POR_NIVEL) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].nivel, NIVEL_MAXIMO);
    assert_eq!(mundo.jogadores[&1].nivel_ticks, 0);
}

/// `AcaoBloqueada` precede as recusas específicas, mas não as guardas iniciais.
#[test]
fn acao_bloqueada_por_nivel() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_sudito(7, (0.0, 0.0));
    mundo.adicionar_no(1, (0.0, 0.0));
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.materiais = 100;
        jogador.folego = FOLEGO_MAXIMO;
    }
    let ponto = (0.0, 0.0);

    for acao in [
        "construir_barreira",
        "construir_ponte",
        "propaganda",
        "propaganda_no",
        "atacar_no",
    ] {
        let bloqueado = ValidacaoComandos::validar(&mundo, 1, acao, 1, 1, Some(ponto));
        assert_eq!(bloqueado, Err(CodigoRecusa::AcaoBloqueada), "{acao}");
        let sem_destino = ValidacaoComandos::validar(&mundo, 1, acao, 1, 1, None);
        assert_eq!(sem_destino, Err(CodigoRecusa::AcaoBloqueada), "{acao}");
    }

    let sem_peer = ValidacaoComandos::validar(&mundo, 99, "atacar_no", 1, 1, None);
    assert_eq!(sem_peer, Err(CodigoRecusa::PeerNaoAutorizado));
    let replay = ValidacaoComandos::validar(&mundo, 1, "mover", 0, 0, Some((0.25, 0.0)));
    assert_eq!(replay, Err(CodigoRecusa::SeqOuRequestReplay));
    let desconhecida = ValidacaoComandos::validar(&mundo, 1, "voar", 1, 1, None);
    assert_eq!(desconhecida, Err(CodigoRecusa::AcaoDesconhecida));

    // Q e as ações sem slot nunca são bloqueadas por nível.
    let alvo = ValidacaoComandos::validar(&mundo, 1, "atacar_forte", 1, 1, None);
    assert_eq!(alvo, Err(CodigoRecusa::AlvoInvalido));
    let mover = ValidacaoComandos::validar(&mundo, 1, "mover", 1, 1, Some((0.25, 0.0)));
    assert!(mover.is_ok());

    garantir_nivel(&mut mundo, 1, 2);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.materiais = 0;
    }
    let saldo = ValidacaoComandos::validar(&mundo, 1, "construir_barreira", 1, 1, Some(ponto));
    assert_eq!(saldo, Err(CodigoRecusa::SaldoInsuficiente));
    let destino = ValidacaoComandos::validar(&mundo, 1, "construir_ponte", 1, 1, Some((0.75, 0.0)));
    assert_eq!(destino, Err(CodigoRecusa::DestinoInvalido));
}

/// Mapa Q1/W2/E3/R6 sobre ações existentes, sem novas teclas ou habilidades.
#[test]
fn desbloqueio_q_w_e_r() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    if let Some(alvo) = mundo.jogadores.get_mut(&2) {
        alvo.posicao = (0.0, 0.0);
    }
    mundo.adicionar_sudito(7, (0.0, 0.0));
    mundo.adicionar_no(1, (0.0, 0.0));
    for id in 1..=3 {
        mundo.adicionar_alavanca(id, 1, (0.0, 0.0));
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.materiais = 100;
        jogador.folego = FOLEGO_MAXIMO;
    }
    let ponto = (0.0, 0.0);

    // Q (atacar_forte) e as ações livres já valem no nível 1.
    for acao in ["sinalizar_sincronia", "sinalizar_alavanca"] {
        assert!(ValidacaoComandos::validar(&mundo, 1, acao, 1, 1, None).is_ok());
    }
    for acao in ["atacar_forte", "coletar_materiais"] {
        assert!(ValidacaoComandos::validar(&mundo, 1, acao, 1, 1, Some(ponto)).is_ok());
    }
    assert!(ValidacaoComandos::validar(&mundo, 1, "mover", 1, 1, Some((0.25, 0.0))).is_ok());

    for (acao, nivel) in [
        ("construir_barreira", 2_u8),
        ("construir_ponte", 2),
        ("propaganda", 3),
        ("propaganda_no", 3),
        ("atacar_no", 6),
    ] {
        if let Some(jogador) = mundo.jogadores.get_mut(&1) {
            jogador.nivel = nivel - 1;
            jogador.nivel_ticks = 0;
        }
        let bloqueado = ValidacaoComandos::validar(&mundo, 1, acao, 1, 1, Some(ponto));
        assert_eq!(bloqueado, Err(CodigoRecusa::AcaoBloqueada), "{acao}");
        garantir_nivel(&mut mundo, 1, nivel);
        let liberado = ValidacaoComandos::validar(&mundo, 1, acao, 1, 1, Some(ponto));
        assert!(liberado.is_ok(), "{acao} no nivel {nivel}");
    }
}

/// O gate de nível do núcleo recusa comandos enfileirados diretamente: o
/// comando recusado não executa, não atualiza os monotônicos e é observável.
#[test]
fn acao_bloqueada_nao_executa_no_core() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let ponto = (0.25, 0.0);
    definir_materiais(&mut mundo, 1, CUSTO_BARREIRA_MATERIAIS);
    assert_eq!(mundo.jogadores[&1].nivel, 1);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.posicao = ponto;
    }

    // Um chamador pode enfileirar sem passar pelo validador isolado.
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "construir_barreira", 1, 1, Some(ponto)),
        Err(CodigoRecusa::AcaoBloqueada)
    );
    mundo.agendar_comando(comando_barreira(1, 1, 1, ponto));
    mundo.avancar_tick();

    assert_eq!(mundo.ultima_recusa, Some(CodigoRecusa::AcaoBloqueada));
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.seq, 0);
    assert_eq!(jogador.request_id, 0);
    assert_eq!(jogador.construcao_ticks, 0);
    assert_eq!(jogador.construcao_ponto, None);
    assert_eq!(jogador.materiais, CUSTO_BARREIRA_MATERIAIS);
    assert!(mundo.barreiras.is_empty());

    // A recusa observável entra no hash determinístico do estado.
    let com_recusa = mundo.hash_estado();
    mundo.ultima_recusa = None;
    assert_ne!(mundo.hash_estado(), com_recusa);

    // No nível 2 o mesmo comando inicia a canalização e avança os monotônicos.
    garantir_nivel(&mut mundo, 1, 2);
    mundo.agendar_comando(comando_barreira(1, 2, 2, ponto));
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.seq, 2);
    assert_eq!(jogador.request_id, 2);
    assert_eq!(jogador.construcao_ticks, 1);
    assert_eq!(jogador.construcao_ponto, Some(ponto));
    assert_eq!(jogador.materiais, CUSTO_BARREIRA_MATERIAIS);
    assert!(mundo.barreiras.is_empty());

    // A canalização restante é automática e conclui com débito atômico.
    for _ in 1..TICKS_CONSTRUCAO_BARREIRA {
        mundo.avancar_tick();
    }
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.construcao_ticks, 0);
    assert_eq!(jogador.construcao_ponto, None);
    assert_eq!(jogador.materiais, 0);
    assert_eq!(mundo.barreiras.len(), 1);
}

/// Papel, nível e acumulador entram no hash em ordem estável.
#[test]
fn hash_reflete_funcao_e_nivel() {
    let mut primeiro = Mundo::new();
    let mut segundo = Mundo::new();
    for mundo in [&mut primeiro, &mut segundo] {
        mundo.adicionar_jogador(1);
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(jogador) = primeiro.jogadores.get_mut(&1) {
        jogador.funcao = Funcao::Agitador;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.funcao = Funcao::Agitador;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(jogador) = primeiro.jogadores.get_mut(&1) {
        jogador.nivel = 6;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.nivel = 6;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(jogador) = primeiro.jogadores.get_mut(&1) {
        jogador.nivel_ticks = 17;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.nivel_ticks = 17;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
}

/// PNJs ativos atacam o jogador mais próximo em alcance a cada 90 ticks.
#[test]
fn pnj_ataca_jogador_em_alcance() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    mundo.adicionar_jogador(3);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.posicao = (1.0, 0.0);
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.posicao = (1.5, 0.0);
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&3) {
        jogador.posicao = (9.0, 0.0);
    }
    assert!((ALCANCE_ATAQUE_PNJ_M - 2.0).abs() < 1e-12);
    mundo.adicionar_pnj(1, (0.0, 0.0));
    if let Some(pnj) = mundo.pnjs.get_mut(&1) {
        pnj.ataque_ticks = TICKS_ATAQUE_PNJ - 1;
    }

    mundo.avancar_tick();

    // O jogador mais próximo leva o dano; os demais permanecem intactos.
    assert_eq!(mundo.jogadores[&1].vida, 100 - DANO_ATAQUE_PNJ);
    assert_eq!(mundo.jogadores[&2].vida, 100);
    assert_eq!(mundo.jogadores[&3].vida, 100);
    assert_eq!(mundo.pnjs[&1].ataque_ticks, 0);

    // Empate de distância é decidido pelo menor `peer_id`.
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.posicao = (1.0, 0.0);
        jogador.vida = 100;
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.posicao = (-1.0, 0.0);
        jogador.vida = 100;
    }
    if let Some(pnj) = mundo.pnjs.get_mut(&1) {
        pnj.ataque_ticks = TICKS_ATAQUE_PNJ - 1;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].vida, 100 - DANO_ATAQUE_PNJ);
    assert_eq!(mundo.jogadores[&2].vida, 100);

    // Nenhum dano no tick anterior ao limiar.
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.vida = 100;
    }
    if let Some(pnj) = mundo.pnjs.get_mut(&1) {
        pnj.ataque_ticks = TICKS_ATAQUE_PNJ - 2;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].vida, 100);
    assert_eq!(mundo.pnjs[&1].ataque_ticks, TICKS_ATAQUE_PNJ - 1);
}

/// Elite nasce com o dobro de PV e causa o dobro de dano no jogador (spec 133).
#[test]
fn elite_tem_pv_dobrado_e_causa_dano_dobrado() {
    let mut comum = Mundo::new();
    comum.adicionar_jogador(1);
    comum.adicionar_pnj(1, (0.0, 0.0));
    let mut elite = Mundo::new();
    elite.adicionar_jogador(1);
    elite.adicionar_pnj_elite(1, (0.0, 0.0));
    assert_eq!(comum.pnjs[&1].pv, PV_PNJ);
    assert_eq!(elite.pnjs[&1].pv, PV_PNJ_ELITE);
    for mundo in [&mut comum, &mut elite] {
        if let Some(pnj) = mundo.pnjs.get_mut(&1) {
            pnj.ataque_ticks = TICKS_ATAQUE_PNJ - 1;
        }
        mundo.avancar_tick();
    }
    assert_eq!(100 - comum.jogadores[&1].vida, DANO_ATAQUE_PNJ);
    assert_eq!(
        100 - elite.jogadores[&1].vida,
        DANO_ATAQUE_PNJ * MULTIPLICADOR_DANO_ELITE
    );
}

/// Elite confusa causa o dobro de dano em outro PNJ (spec 133).
#[test]
fn elite_confusa_causa_dano_dobrado_em_pnj() {
    let mut comum = Mundo::new();
    comum.adicionar_pnj(1, (0.0, 0.0));
    comum.adicionar_pnj(2, (1.0, 0.0));
    let mut elite = Mundo::new();
    elite.adicionar_pnj_elite(1, (0.0, 0.0));
    elite.adicionar_pnj(2, (1.0, 0.0));
    for mundo in [&mut comum, &mut elite] {
        if let Some(atacante) = mundo.pnjs.get_mut(&1) {
            atacante.ataque_ticks = TICKS_ATAQUE_PNJ - 1;
            atacante.confuso_ticks = 30;
        }
        mundo.avancar_tick();
    }
    let dano_comum = PV_PNJ - comum.pnjs[&2].pv;
    let dano_elite = PV_PNJ - elite.pnjs[&2].pv;
    assert!(dano_comum > 0);
    assert_eq!(dano_elite, dano_comum * MULTIPLICADOR_DANO_ELITE);
}

/// Dano do jogador reduz os PV até zero, inativando sem remover a entrada.
#[test]
fn dano_mata_pnj() {
    let mut mundo = Mundo::new();
    mundo.adicionar_pnj(1, (0.0, 0.0));
    assert_eq!(TOTAL_PNJS_PADRAO, 4);
    assert_eq!(PV_PNJ, 24);
    assert_eq!(DANO_ATAQUE, 10);
    assert_eq!(mundo.pnjs[&1].pv, PV_PNJ);
    assert!(mundo.pnjs[&1].ativo);

    assert!(!mundo.aplicar_dano_a_pnj(1, 0));
    assert!(!mundo.aplicar_dano_a_pnj(1, -1));
    assert!(!mundo.aplicar_dano_a_pnj(99, DANO_ATAQUE));
    assert_eq!(mundo.pnjs[&1].pv, PV_PNJ);

    assert!(!mundo.aplicar_dano_a_pnj(1, DANO_ATAQUE));
    assert_eq!(mundo.pnjs[&1].pv, 14);
    assert!(mundo.pnjs[&1].ativo);
    assert!(mundo.aplicar_dano_a_pnj(1, DANO_ATAQUE + 4));
    assert_eq!(mundo.pnjs[&1].pv, 0);
    assert!(!mundo.pnjs[&1].ativo);
    assert!(mundo.pnjs.contains_key(&1));
    assert!(!mundo.aplicar_dano_a_pnj(1, DANO_ATAQUE));
    assert_eq!(mundo.pnjs[&1].pv, 0);

    mundo.adicionar_pnj(1, (0.0, 0.0));
    assert_eq!(mundo.pnjs[&1].pv, PV_PNJ);
    assert!(mundo.pnjs[&1].ativo);
    assert_eq!(mundo.pnjs[&1].ataque_ticks, 0);
}

/// `atacar_pnj` exige destino no ponto do jogador e PNJ ativo nesse ponto.
#[test]
fn atacar_pnj_respeita_alcance() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let ponto = (5.0, 0.0);
    mundo.adicionar_pnj(1, ponto);

    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "atacar_pnj", 1, 1, Some(ponto)),
        Err(CodigoRecusa::DestinoInvalido)
    );
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "atacar_pnj", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "atacar_pnj", 1, 1, None),
        Err(CodigoRecusa::DestinoInvalido)
    );

    // Comando recusado não atualiza os monotônicos.
    mundo.agendar_comando(comando_ataque_pnj(1, 1, 1, ponto));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].seq, 0);
    assert_eq!(mundo.jogadores[&1].request_id, 0);
    assert_eq!(mundo.pnjs[&1].pv, PV_PNJ);

    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.posicao = ponto;
    }
    assert!(ValidacaoComandos::validar(&mundo, 1, "atacar_pnj", 2, 2, Some(ponto)).is_ok());

    // Dois comandos no mesmo PNJ e tick: apenas o primeiro é aceito.
    mundo.agendar_comando(comando_ataque_pnj(1, 2, 2, ponto));
    mundo.agendar_comando(comando_ataque_pnj(1, 3, 3, ponto));
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].pv, PV_PNJ - DANO_ATAQUE);
    assert_eq!(mundo.jogadores[&1].seq, 2);
    assert_eq!(mundo.jogadores[&1].request_id, 2);

    assert!(mundo.aplicar_dano_a_pnj(1, PV_PNJ));
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "atacar_pnj", 4, 4, Some(ponto)),
        Err(CodigoRecusa::DestinoInvalido)
    );
}

/// O hash cobre criação, dano, inatividade, cadência e ordem dos PNJs.
#[test]
fn hash_reflete_pnjs() {
    let mut primeiro = Mundo::new();
    let mut segundo = Mundo::new();
    for mundo in [&mut primeiro, &mut segundo] {
        mundo.adicionar_jogador(1);
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    primeiro.adicionar_pnj(1, (1.0, 0.0));
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    segundo.adicionar_pnj(1, (1.0, 0.0));
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(pnj) = primeiro.pnjs.get_mut(&1) {
        pnj.pv = 14;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(pnj) = segundo.pnjs.get_mut(&1) {
        pnj.pv = 14;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(pnj) = primeiro.pnjs.get_mut(&1) {
        pnj.ativo = false;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(pnj) = segundo.pnjs.get_mut(&1) {
        pnj.ativo = false;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(pnj) = primeiro.pnjs.get_mut(&1) {
        pnj.ataque_ticks = 89;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(pnj) = segundo.pnjs.get_mut(&1) {
        pnj.ataque_ticks = 89;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    primeiro.adicionar_pnj(2, (2.0, 0.0));
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    segundo.adicionar_pnj(2, (2.0, 0.0));
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
}

/// PNJs inativos não atacam e, sem alvo em alcance, o contador zera sem dano.
#[test]
fn pnj_inativo_nao_ataca() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_pnj(1, (0.0, 0.0));
    mundo.adicionar_pnj(2, (0.0, 0.0));
    assert!(mundo.aplicar_dano_a_pnj(1, PV_PNJ));
    for pnj in mundo.pnjs.values_mut() {
        pnj.ataque_ticks = TICKS_ATAQUE_PNJ - 1;
    }

    mundo.avancar_tick();

    assert!(!mundo.pnjs[&1].ativo);
    assert_eq!(mundo.pnjs[&1].ataque_ticks, TICKS_ATAQUE_PNJ - 1);
    assert_eq!(mundo.pnjs[&2].ataque_ticks, 0);
    assert_eq!(mundo.jogadores[&1].vida, 100 - DANO_ATAQUE_PNJ);

    let mut sem_alvo = Mundo::new();
    sem_alvo.adicionar_pnj(1, (10.0, 0.0));
    if let Some(pnj) = sem_alvo.pnjs.get_mut(&1) {
        pnj.ataque_ticks = TICKS_ATAQUE_PNJ - 1;
    }
    sem_alvo.avancar_tick();
    assert_eq!(sem_alvo.pnjs[&1].ataque_ticks, 0);
}

/// `atacar_pnj` vale a 1,5 m do guarda, sem exigir co-localização exata.
#[test]
fn atacar_pnj_a_1_5m_sem_colocalizacao() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    // Distância hipotética de protótipo, dentro do alcance de contato de 2 m.
    let ponto_pnj = (1.5, 0.0);
    mundo.adicionar_pnj(1, ponto_pnj);
    assert!(ValidacaoComandos::validar(&mundo, 1, "atacar_pnj", 1, 1, Some(ponto_pnj)).is_ok());

    mundo.agendar_comando(comando_ataque_pnj(1, 1, 1, ponto_pnj));
    mundo.avancar_tick();

    assert_eq!(mundo.pnjs[&1].pv, PV_PNJ - DANO_ATAQUE);
    assert_eq!(mundo.jogadores[&1].seq, 1);

    // O mesmo destino é recusado quando o jogador está fora do alcance.
    mundo.adicionar_pnj(2, (5.0, 0.0));
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "atacar_pnj", 2, 2, Some((5.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
}

/// A cota de `atacar_pnj` é por atacante: dois atacantes somam dano, um não.
#[test]
fn cota_de_ataque_pnj_e_por_atacante() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    let ponto = (0.0, 0.0);
    mundo.adicionar_pnj(1, ponto);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.posicao = (0.5, 0.0);
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.posicao = (1.0, 0.0);
    }
    assert!(ValidacaoComandos::validar(&mundo, 1, "atacar_pnj", 1, 1, Some(ponto)).is_ok());
    assert!(ValidacaoComandos::validar(&mundo, 2, "atacar_pnj", 1, 1, Some(ponto)).is_ok());

    mundo.agendar_comando(comando_ataque_pnj(1, 1, 1, ponto));
    mundo.agendar_comando(comando_ataque_pnj(2, 1, 1, ponto));
    mundo.avancar_tick();

    assert_eq!(mundo.pnjs[&1].pv, PV_PNJ - 2 * DANO_ATAQUE);
    assert_eq!(mundo.jogadores[&1].seq, 1);
    assert_eq!(mundo.jogadores[&2].seq, 1);

    let mut outro = Mundo::new();
    outro.adicionar_jogador(1);
    outro.adicionar_pnj(1, (0.0, 0.0));
    outro.adicionar_pnj(2, (1.0, 0.0));
    if let Some(jogador) = outro.jogadores.get_mut(&1) {
        jogador.posicao = (0.5, 0.0);
    }
    outro.agendar_comando(comando_ataque_pnj(1, 1, 1, (0.0, 0.0)));
    outro.agendar_comando(comando_ataque_pnj(1, 2, 2, (1.0, 0.0)));
    outro.avancar_tick();

    let dano_total = (PV_PNJ - outro.pnjs[&1].pv) + (PV_PNJ - outro.pnjs[&2].pv);
    assert_eq!(dano_total, DANO_ATAQUE);
    assert_eq!(outro.jogadores[&1].seq, 1);
}

/// O contra-ataque do PNJ recai no menor `peer_id`, mesmo sendo o mais distante.
#[test]
fn pnj_ataca_menor_peer_id_em_alcance() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.posicao = (1.9, 0.0);
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.posicao = (0.1, 0.0);
    }
    mundo.adicionar_pnj(1, (0.0, 0.0));
    if let Some(pnj) = mundo.pnjs.get_mut(&1) {
        pnj.ataque_ticks = TICKS_ATAQUE_PNJ - 1;
    }

    mundo.avancar_tick();

    assert_eq!(mundo.jogadores[&1].vida, 100 - DANO_ATAQUE_PNJ);
    assert_eq!(mundo.jogadores[&2].vida, 100);
}

/// A marca autoriza o bônus inteiro de 25%: 10 de dano passa a 12.
#[test]
fn analise_materialista_marca_e_bonus_de_dano() {
    let mut mundo = mundo_para_analise();
    let ponto = (0.0, 0.0);
    mundo.adicionar_pnj(2, (10.0, 0.0));
    assert_eq!(mundo.pnjs[&1].marca_ticks, 0);

    agendar_analise(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();

    assert_eq!(mundo.pnjs[&1].marca_ticks, TICKS_ANALISE_MATERIALISTA);
    assert_eq!(
        mundo.jogadores[&1].analise_recarga_ticks,
        RECARGA_ANALISE_MATERIALISTA_TICKS
    );
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_ANALISE_MATERIALISTA
    );
    assert_eq!(mundo.jogadores[&1].seq, 1);
    assert_eq!(mundo.jogadores[&1].request_id, 1);

    let dano_esperado = DANO_ATAQUE + DANO_ATAQUE * BONUS_DANO_ANALISE_PERCENT / 100;
    assert_eq!(dano_esperado, 12);
    assert!(!mundo.aplicar_dano_a_pnj(2, DANO_ATAQUE));
    mundo.aplicar_dano_a_pnj(1, DANO_ATAQUE);
    assert_eq!(mundo.pnjs[&1].pv, PV_PNJ - dano_esperado);
    assert_eq!(mundo.pnjs[&2].pv, PV_PNJ - DANO_ATAQUE);

    // O piso zero e a inativação permanecem com o bônus aplicado.
    assert!(mundo.aplicar_dano_a_pnj(1, PV_PNJ));
    assert_eq!(mundo.pnjs[&1].pv, 0);
    assert!(!mundo.pnjs[&1].ativo);
}

/// Duas marcas no mesmo PNJ não somam: a reaplicação reinicia 150 ticks.
#[test]
fn analise_materialista_nao_acumula_marca() {
    let mut mundo = mundo_para_analise();
    mundo.adicionar_jogador(2);
    garantir_nivel(&mut mundo, 2, 3);
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.posicao = (1.0, 0.0);
    }
    let ponto = (0.0, 0.0);

    agendar_analise(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].marca_ticks, TICKS_ANALISE_MATERIALISTA);

    for _ in 0..30 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.pnjs[&1].marca_ticks, TICKS_ANALISE_MATERIALISTA - 30);

    agendar_analise(&mut mundo, 2, 1, 1, ponto);
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].marca_ticks, TICKS_ANALISE_MATERIALISTA);
    assert_eq!(
        mundo.jogadores[&2].analise_recarga_ticks,
        RECARGA_ANALISE_MATERIALISTA_TICKS
    );

    // Após a recarga completa, o mesmo atacante também reinicia sem somar.
    for _ in 0..(RECARGA_ANALISE_MATERIALISTA_TICKS - 1) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].analise_recarga_ticks, 0);
    assert_eq!(mundo.pnjs[&1].marca_ticks, 0);
    agendar_analise(&mut mundo, 1, 2, 2, ponto);
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].marca_ticks, TICKS_ANALISE_MATERIALISTA);
}

/// A recarga de 450 ticks bloqueia nova análise sem debitar Fôlego.
#[test]
fn analise_materialista_recarga_450_ticks() {
    let mut mundo = mundo_para_analise();
    let ponto = (0.0, 0.0);
    agendar_analise(&mut mundo, 1, 1, 1, ponto);
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].analise_recarga_ticks,
        RECARGA_ANALISE_MATERIALISTA_TICKS
    );

    let em_recarga =
        ValidacaoComandos::validar(&mundo, 1, "analise_materialista", 2, 2, Some(ponto));
    assert_eq!(em_recarga, Err(CodigoRecusa::AnaliseEmRecarga));

    // Comando forjado durante a recarga: sem efeito e sem monotônicos.
    mundo.agendar_comando(comando_analise(1, 2, 2, ponto));
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].analise_recarga_ticks,
        RECARGA_ANALISE_MATERIALISTA_TICKS - 1
    );
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_ANALISE_MATERIALISTA
    );
    assert_eq!(mundo.jogadores[&1].seq, 1);
    assert_eq!(mundo.jogadores[&1].request_id, 1);
    assert_eq!(mundo.pnjs[&1].marca_ticks, TICKS_ANALISE_MATERIALISTA - 1);

    for _ in 0..(RECARGA_ANALISE_MATERIALISTA_TICKS - 1) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].analise_recarga_ticks, 0);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = 50;
        jogador.folego_ticks = 0;
    }
    agendar_analise(&mut mundo, 1, 3, 3, ponto);
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].folego, 50 - CUSTO_ANALISE_MATERIALISTA);
    assert_eq!(
        mundo.jogadores[&1].analise_recarga_ticks,
        RECARGA_ANALISE_MATERIALISTA_TICKS
    );
    assert_eq!(mundo.jogadores[&1].seq, 3);
}

/// O alcance é de 12 m, inclusive no limite; além dele nada é debitado.
#[test]
fn analise_materialista_alcance_12_m() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 3);
    let no_limite = (ALCANCE_ANALISE_MATERIALISTA_M, 0.0);
    mundo.adicionar_pnj(1, no_limite);
    agendar_analise(&mut mundo, 1, 1, 1, no_limite);
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].marca_ticks, TICKS_ANALISE_MATERIALISTA);
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_ANALISE_MATERIALISTA
    );

    let fora = (ALCANCE_ANALISE_MATERIALISTA_M + 0.5, 0.0);
    let mut outro = Mundo::new();
    outro.adicionar_jogador(1);
    garantir_nivel(&mut outro, 1, 3);
    outro.adicionar_pnj(1, fora);
    let recusado = ValidacaoComandos::validar(&outro, 1, "analise_materialista", 1, 1, Some(fora));
    assert_eq!(recusado, Err(CodigoRecusa::DestinoInvalido));
    outro.agendar_comando(comando_analise(1, 1, 1, fora));
    outro.avancar_tick();
    assert_eq!(outro.pnjs[&1].marca_ticks, 0);
    assert_eq!(outro.jogadores[&1].folego, FOLEGO_MAXIMO);
    assert_eq!(outro.jogadores[&1].seq, 0);
}

/// Marca e recarga entram no hash canônico, em ordem estável de identificadores.
#[test]
fn hash_estado_cobre_analise_materialista() {
    let mut primeiro = mundo_para_analise();
    let mut segundo = mundo_para_analise();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    agendar_analise(&mut primeiro, 1, 1, 1, (0.0, 0.0));
    primeiro.avancar_tick();
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());

    agendar_analise(&mut segundo, 1, 1, 1, (0.0, 0.0));
    segundo.avancar_tick();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(pnj) = primeiro.pnjs.get_mut(&1) {
        pnj.marca_ticks = 0;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.analise_recarga_ticks = 0;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(pnj) = primeiro.pnjs.get_mut(&1) {
        pnj.marca_ticks = TICKS_ANALISE_MATERIALISTA;
    }
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.analise_recarga_ticks = RECARGA_ANALISE_MATERIALISTA_TICKS;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
}

/// A área confunde comuns por 120 ticks e elite por 60; fora do raio, nada.
#[test]
fn espalhar_rumores_confunde_area_e_elite_metade() {
    let mut mundo = mundo_para_rumores();
    mundo.adicionar_pnj_elite(2, (3.0, 0.0));
    mundo.adicionar_pnj(3, (6.0, 0.0));
    mundo.adicionar_pnj(4, (RAIO_RUMORES_M, 0.0));
    assert!(mundo.pnjs[&2].elite);
    assert!(!mundo.pnjs[&1].elite);
    agendar_rumores(&mut mundo, 1, 1, 1, (0.0, 0.0));
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].confuso_ticks, TICKS_RUMORES);
    assert_eq!(mundo.pnjs[&2].confuso_ticks, TICKS_RUMORES_ELITE);
    assert_eq!(mundo.pnjs[&3].confuso_ticks, 0);
    assert_eq!(mundo.pnjs[&4].confuso_ticks, TICKS_RUMORES);
    assert_eq!(mundo.jogadores[&1].folego, FOLEGO_MAXIMO - CUSTO_RUMORES);
    assert_eq!(
        mundo.jogadores[&1].rumores_recarga_ticks,
        RECARGA_RUMORES_TICKS
    );
    assert_eq!(mundo.jogadores[&1].seq, 1);
}

/// Reaplicação atribui a duração cheia, nunca soma à confusão restante.
#[test]
fn espalhar_rumores_atribui_sem_acumular() {
    let mut mundo = mundo_para_rumores();
    mundo.adicionar_jogador(2);
    garantir_nivel(&mut mundo, 2, 3);
    agendar_rumores(&mut mundo, 1, 1, 1, (0.0, 0.0));
    mundo.avancar_tick();
    for _ in 0..30 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.pnjs[&1].confuso_ticks, TICKS_RUMORES - 30);
    agendar_rumores(&mut mundo, 2, 1, 1, (0.0, 0.0));
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].confuso_ticks, TICKS_RUMORES);
}

/// A recarga de 480 ticks bloqueia novo rumor sem debitar Fôlego.
#[test]
fn espalhar_rumores_recarga_480_ticks() {
    let mut mundo = mundo_para_rumores();
    agendar_rumores(&mut mundo, 1, 1, 1, (0.0, 0.0));
    mundo.avancar_tick();
    let em_recarga =
        ValidacaoComandos::validar(&mundo, 1, "espalhar_rumores", 2, 2, Some((0.0, 0.0)));
    assert_eq!(em_recarga, Err(CodigoRecusa::RumoresEmRecarga));
    mundo.agendar_comando(comando_rumores(1, 2, 2, (0.0, 0.0)));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].folego, FOLEGO_MAXIMO - CUSTO_RUMORES);
    assert_eq!(mundo.jogadores[&1].seq, 1);
    assert_eq!(mundo.pnjs[&1].confuso_ticks, TICKS_RUMORES - 1);
}

/// Alcance de 10 m inclusive; destino sem PNJ na área, Fôlego e nível recusam.
#[test]
fn espalhar_rumores_guards_destino_folego_nivel() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 3);
    mundo.adicionar_pnj(1, (ALCANCE_RUMORES_M, 0.0));
    agendar_rumores(&mut mundo, 1, 1, 1, (ALCANCE_RUMORES_M, 0.0));
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].confuso_ticks, TICKS_RUMORES);

    // Destino a 10,5 m: recusado sem efeito nem débito.
    let mut fora_mundo = Mundo::new();
    fora_mundo.adicionar_jogador(1);
    garantir_nivel(&mut fora_mundo, 1, 3);
    let fora = (ALCANCE_RUMORES_M + 0.5, 0.0);
    fora_mundo.adicionar_pnj(1, fora);
    assert_eq!(
        ValidacaoComandos::validar(&fora_mundo, 1, "espalhar_rumores", 1, 1, Some(fora)),
        Err(CodigoRecusa::DestinoInvalido)
    );

    // PNJ em alcance do conjurador, mas fora da área do destino.
    let mut sem_area = Mundo::new();
    sem_area.adicionar_jogador(1);
    garantir_nivel(&mut sem_area, 1, 3);
    sem_area.adicionar_pnj(1, (8.0, 0.0));
    assert_eq!(
        ValidacaoComandos::validar(&sem_area, 1, "espalhar_rumores", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );

    // Fôlego insuficiente com área válida.
    let mut sem_folego = mundo_para_rumores();
    if let Some(jogador) = sem_folego.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_RUMORES - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&sem_folego, 1, "espalhar_rumores", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::FolegoInsuficiente)
    );

    // Nível abaixo de 3: recusa genérica de nível.
    let mut nivel_baixo = Mundo::new();
    nivel_baixo.adicionar_jogador(1);
    nivel_baixo.adicionar_pnj(1, (0.0, 0.0));
    assert_eq!(
        ValidacaoComandos::validar(&nivel_baixo, 1, "espalhar_rumores", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
}

/// PNJ confuso ataca o vizinho PNJ e nunca o jogador em alcance.
#[test]
fn espalhar_rumores_confuso_ataca_pnj_nao_jogador() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_pnj(1, (1.0, 0.0));
    mundo.adicionar_pnj(2, (2.0, 0.0));
    if let Some(pnj) = mundo.pnjs.get_mut(&1) {
        pnj.confuso_ticks = 10;
        pnj.ataque_ticks = TICKS_ATAQUE_PNJ - 1;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].vida, 100);
    assert_eq!(mundo.pnjs[&2].pv, PV_PNJ - DANO_ATAQUE_PNJ);
    assert_eq!(mundo.pnjs[&1].pv, PV_PNJ);
}

/// Empate de distância entre vizinhos: vence o menor `id` de PNJ.
#[test]
fn espalhar_rumores_confuso_desempata_por_id() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    posicionar(&mut mundo, (10.0, 10.0));
    mundo.adicionar_pnj(5, (0.0, 0.0));
    mundo.adicionar_pnj(2, (1.0, 0.0));
    mundo.adicionar_pnj(3, (-1.0, 0.0));
    if let Some(pnj) = mundo.pnjs.get_mut(&5) {
        pnj.confuso_ticks = 10;
        pnj.ataque_ticks = TICKS_ATAQUE_PNJ - 1;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&2].pv, PV_PNJ - DANO_ATAQUE_PNJ);
    assert_eq!(mundo.pnjs[&3].pv, PV_PNJ);
}

/// Confuso sem outro PNJ em alcance não causa dano a ninguém (jogador intacto).
#[test]
fn espalhar_rumores_confuso_sozinho_nao_causa_dano() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_pnj(1, (1.0, 0.0));
    if let Some(pnj) = mundo.pnjs.get_mut(&1) {
        pnj.confuso_ticks = 10;
        pnj.ataque_ticks = TICKS_ATAQUE_PNJ - 1;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].vida, 100);
    assert_eq!(mundo.pnjs[&1].pv, PV_PNJ);
    assert_eq!(mundo.pnjs[&1].ataque_ticks, 0);
}

/// Expirada a confusão, o PNJ volta a atacar o jogador em alcance.
#[test]
fn espalhar_rumores_expirado_volta_a_atacar_jogador() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_pnj(1, (1.0, 0.0));
    if let Some(pnj) = mundo.pnjs.get_mut(&1) {
        pnj.confuso_ticks = 1;
        pnj.ataque_ticks = TICKS_ATAQUE_PNJ - 1;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].confuso_ticks, 0);
    assert_eq!(mundo.jogadores[&1].vida, 100 - DANO_ATAQUE_PNJ);
}

/// Comando forjado além do alcance (sem passar pela validação) não aplica.
#[test]
fn espalhar_rumores_forjado_fora_de_alcance_nao_aplica() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 3);
    let fora = (ALCANCE_RUMORES_M + 0.5, 0.0);
    mundo.adicionar_pnj(1, fora);
    mundo.agendar_comando(comando_rumores(1, 1, 1, fora));
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].confuso_ticks, 0);
    assert_eq!(mundo.jogadores[&1].folego, FOLEGO_MAXIMO);
    assert_eq!(mundo.jogadores[&1].seq, 0);
}

/// Confusão, recarga e elite entram no hash canônico.
#[test]
fn hash_estado_cobre_espalhar_rumores() {
    let mut primeiro = mundo_para_rumores();
    let mut segundo = mundo_para_rumores();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    agendar_rumores(&mut primeiro, 1, 1, 1, (0.0, 0.0));
    primeiro.avancar_tick();
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    agendar_rumores(&mut segundo, 1, 1, 1, (0.0, 0.0));
    segundo.avancar_tick();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(pnj) = primeiro.pnjs.get_mut(&1) {
        pnj.confuso_ticks = 0;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.rumores_recarga_ticks = 0;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(pnj) = segundo.pnjs.get_mut(&1) {
        pnj.elite = true;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
}

/// O cast atribui inoperância às defesas, revelado ao conjurador e sinal ao feed.
#[test]
fn greve_geral_inoperante_e_revelado() {
    let mut mundo = mundo_para_greve();
    agendar_greve(&mut mundo, 1, 1, 1, (0.0, 0.0));
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].inoperante_ticks, TICKS_INOPERANTE);
    assert_eq!(mundo.jogadores[&1].greve_recarga_ticks, RECARGA_GREVE_TICKS);
    assert_eq!(mundo.jogadores[&1].revelado_ticks, TICKS_REVELADO);
    assert_eq!(mundo.jogadores[&1].folego, FOLEGO_MAXIMO - CUSTO_GREVE);
    assert_eq!(mundo.jogadores[&1].seq, 1);
    assert!(mundo.sinais.iter().any(|sinal| sinal == "greve_geral:1"));
}

/// Guardas: alcance de 25 m inclusive; Fôlego/recarga/nível/silêncio recusam.
#[test]
fn greve_geral_guards_e_recarga() {
    let mut no_limite = Mundo::new();
    no_limite.adicionar_jogador(1);
    garantir_nivel(&mut no_limite, 1, 6);
    no_limite.adicionar_pnj(1, (ALCANCE_GREVE_M, 0.0));
    agendar_greve(&mut no_limite, 1, 1, 1, (ALCANCE_GREVE_M, 0.0));
    no_limite.avancar_tick();
    assert_eq!(no_limite.pnjs[&1].inoperante_ticks, TICKS_INOPERANTE);

    let mut fora = Mundo::new();
    fora.adicionar_jogador(1);
    garantir_nivel(&mut fora, 1, 6);
    fora.adicionar_pnj(1, (ALCANCE_GREVE_M + 0.5, 0.0));
    assert_eq!(
        ValidacaoComandos::validar(
            &fora,
            1,
            "greve_geral",
            1,
            1,
            Some((ALCANCE_GREVE_M + 0.5, 0.0))
        ),
        Err(CodigoRecusa::DestinoInvalido)
    );

    let mut sem_folego = mundo_para_greve();
    if let Some(jogador) = sem_folego.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_GREVE - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&sem_folego, 1, "greve_geral", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::FolegoInsuficiente)
    );

    let mut nivel_baixo = Mundo::new();
    nivel_baixo.adicionar_jogador(1);
    nivel_baixo.adicionar_pnj(1, (1.0, 0.0));
    assert_eq!(
        ValidacaoComandos::validar(&nivel_baixo, 1, "greve_geral", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
    let mut silenciado = mundo_para_greve();
    if let Some(jogador) = silenciado.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = TICKS_SILENCIO_VANDALISMO;
    }
    assert_eq!(
        ValidacaoComandos::validar(&silenciado, 1, "greve_geral", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );

    let mut em_recarga = mundo_para_greve();
    agendar_greve(&mut em_recarga, 1, 1, 1, (0.0, 0.0));
    em_recarga.avancar_tick();
    assert_eq!(
        ValidacaoComandos::validar(&em_recarga, 1, "greve_geral", 2, 2, Some((0.0, 0.0))),
        Err(CodigoRecusa::GreveEmRecarga)
    );
    em_recarga.agendar_comando(comando_greve(1, 2, 2, (0.0, 0.0)));
    em_recarga.avancar_tick();
    assert_eq!(em_recarga.jogadores[&1].seq, 1);
    assert_eq!(em_recarga.jogadores[&1].folego, FOLEGO_MAXIMO - CUSTO_GREVE);
    assert_eq!(em_recarga.pnjs[&1].inoperante_ticks, TICKS_INOPERANTE - 1);
}

/// PNJ inoperante congela a cadência parcial; ao expirar, volta a atacar.
#[test]
fn greve_geral_congela_cadencia_pnj_e_retoma() {
    let mut mundo = mundo_para_greve();
    if let Some(pnj) = mundo.pnjs.get_mut(&1) {
        pnj.ataque_ticks = TICKS_ATAQUE_PNJ - 1;
    }
    agendar_greve(&mut mundo, 1, 1, 1, (0.0, 0.0));
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].ataque_ticks, TICKS_ATAQUE_PNJ - 1);
    assert_eq!(mundo.jogadores[&1].vida, 100);
    for _ in 0..10 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.pnjs[&1].inoperante_ticks, TICKS_INOPERANTE - 10);
    assert_eq!(mundo.pnjs[&1].ataque_ticks, TICKS_ATAQUE_PNJ - 1);
    assert_eq!(mundo.jogadores[&1].vida, 100);
    if let Some(pnj) = mundo.pnjs.get_mut(&1) {
        pnj.inoperante_ticks = 1;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].inoperante_ticks, 0);
    assert_eq!(mundo.jogadores[&1].vida, 100 - DANO_ATAQUE_PNJ);
    assert_eq!(mundo.pnjs[&1].ataque_ticks, 0);
}

/// Armadilha inoperante congela arme/duração/gatilho; ao expirar, dispara.
#[test]
fn greve_geral_congela_armadilha_e_retoma() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    mundo.adicionar_jogador(3);
    garantir_nivel(&mut mundo, 1, 3);
    garantir_nivel(&mut mundo, 3, 6);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.equipe = 1;
        jogador.materiais = 10;
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.equipe = 2;
        jogador.posicao = (2.0, 0.0);
    }
    agendar_armadilha(&mut mundo, 1, 1, 1, (2.0, 0.0));
    mundo.avancar_tick();
    assert_eq!(mundo.armadilhas.len(), 1);
    agendar_greve(&mut mundo, 3, 1, 1, (0.0, 0.0));
    mundo.avancar_tick();
    assert_eq!(mundo.armadilhas[&1].inoperante_ticks, TICKS_INOPERANTE);
    let (armar, restantes) = (
        mundo.armadilhas[&1].ticks_armar,
        mundo.armadilhas[&1].ticks_restantes,
    );
    for _ in 0..10 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.armadilhas[&1].ticks_armar, armar);
    assert_eq!(mundo.armadilhas[&1].ticks_restantes, restantes);
    assert_eq!(mundo.jogadores[&2].imobilizado_ticks, 0);
    if let Some(armadilha) = mundo.armadilhas.get_mut(&1) {
        armadilha.inoperante_ticks = 1;
    }
    for _ in 0..40 {
        if mundo.armadilhas.is_empty() {
            break;
        }
        mundo.avancar_tick();
    }
    assert!(mundo.armadilhas.is_empty());
    assert!(mundo.jogadores[&2].imobilizado_ticks > 0);
}

/// Comando forjado sem passar pela validação não aplica a greve.
#[test]
fn greve_geral_forjado_sem_validacao_nao_aplica() {
    let mut mundo = mundo_para_greve();
    mundo.agendar_comando(comando_greve(1, 1, 1, (ALCANCE_GREVE_M + 0.5, 0.0)));
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].inoperante_ticks, 0);
    assert_eq!(mundo.jogadores[&1].folego, FOLEGO_MAXIMO);
    assert_eq!(mundo.jogadores[&1].seq, 0);
    assert!(mundo.sinais.is_empty());
}

/// Inoperância, recarga e revelado entram no hash canônico.
#[test]
fn hash_estado_cobre_greve_geral() {
    let mut primeiro = mundo_para_greve();
    let mut segundo = mundo_para_greve();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    agendar_greve(&mut primeiro, 1, 1, 1, (0.0, 0.0));
    primeiro.avancar_tick();
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    agendar_greve(&mut segundo, 1, 1, 1, (0.0, 0.0));
    segundo.avancar_tick();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    // Cada campo isolado por restauração (molde do hash da Análise).
    if let Some(pnj) = primeiro.pnjs.get_mut(&1) {
        pnj.inoperante_ticks = 0;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(pnj) = primeiro.pnjs.get_mut(&1) {
        pnj.inoperante_ticks = TICKS_INOPERANTE;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.greve_recarga_ticks = 0;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.greve_recarga_ticks = RECARGA_GREVE_TICKS;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = primeiro.jogadores.get_mut(&1) {
        jogador.revelado_ticks = 0;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = primeiro.jogadores.get_mut(&1) {
        jogador.revelado_ticks = TICKS_REVELADO;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    // A inoperância da armadilha também entra no hash.
    for mundo in [&mut primeiro, &mut segundo] {
        mundo.adicionar_jogador(2);
        garantir_nivel(mundo, 2, 3);
        if let Some(jogador) = mundo.jogadores.get_mut(&2) {
            jogador.materiais = 10;
        }
        agendar_armadilha(mundo, 2, 1, 1, (0.0, 0.0));
        mundo.avancar_tick();
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(armadilha) = primeiro.armadilhas.get_mut(&1) {
        armadilha.inoperante_ticks = 7;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
}

/// O escudo absorve dano direto e de `PvP` até esgotar os 250 pontos.
#[test]
fn escudo_absorve_ate_250_dano() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 2);
    agendar_escudo(&mut mundo, 1, 1, 1, (0.0, 0.0));
    mundo.avancar_tick();

    assert_eq!(mundo.jogadores[&1].escudo_pv, ABSORCAO_ESCUDO);
    assert_eq!(mundo.jogadores[&1].escudo_ticks, TICKS_DURACAO_ESCUDO);
    assert_eq!(mundo.jogadores[&1].escudo_alvo, Some(1));
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_ESCUDO_FOLEGO
    );
    assert_eq!(RESISTENCIA_CONTINUA_ESCUDO_PERCENT, 15);

    mundo.aplicar_dano_a_jogador(1, 100);
    assert_eq!(mundo.jogadores[&1].escudo_pv, ABSORCAO_ESCUDO - 100);
    assert_eq!(mundo.jogadores[&1].vida, 100);

    // Os 50 excedentes de 200 chegam à vida, que satura em zero.
    mundo.aplicar_dano_a_jogador(1, 200);
    assert_eq!(mundo.jogadores[&1].escudo_pv, 0);
    assert_eq!(mundo.jogadores[&1].vida, 50);
    mundo.aplicar_dano_a_jogador(1, 80);
    assert_eq!(mundo.jogadores[&1].vida, 0);
    mundo.aplicar_dano_a_jogador(1, 0);
    assert_eq!(mundo.jogadores[&1].vida, 0);

    // O ataque PvP também passa pela rota única de dano ao jogador.
    let mut pvp = Mundo::new();
    pvp.adicionar_jogador(1);
    pvp.adicionar_jogador(2);
    garantir_nivel(&mut pvp, 1, 2);
    agendar_escudo(&mut pvp, 1, 1, 1, (0.0, 0.0));
    pvp.avancar_tick();
    agendar_ataque(&mut pvp, 2, 1, 1, (0.0, 0.0));
    pvp.avancar_tick();
    concluir_ataque_forte(&mut pvp);
    assert_eq!(pvp.jogadores[&1].escudo_pv, ABSORCAO_ESCUDO - DANO_ATAQUE);
    assert_eq!(pvp.jogadores[&1].vida, 100);
    assert_eq!(pvp.jogadores[&1].combate_ticks, TICKS_COMBATE);
}

/// O dano do PNJ passa pela mesma rota e é absorvido pelo escudo ativo.
#[test]
fn escudo_absorve_dano_de_pnj() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 2);
    agendar_escudo(&mut mundo, 1, 1, 1, (0.0, 0.0));
    mundo.avancar_tick();
    mundo.adicionar_pnj(1, (1.0, 0.0));
    if let Some(pnj) = mundo.pnjs.get_mut(&1) {
        pnj.ataque_ticks = TICKS_ATAQUE_PNJ - 1;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].vida, 100);
    assert_eq!(
        mundo.jogadores[&1].escudo_pv,
        ABSORCAO_ESCUDO - DANO_ATAQUE_PNJ
    );
    assert_eq!(mundo.jogadores[&1].combate_ticks, 0);

    let mut sem_escudo = Mundo::new();
    sem_escudo.adicionar_jogador(1);
    sem_escudo.adicionar_pnj(1, (1.0, 0.0));
    if let Some(pnj) = sem_escudo.pnjs.get_mut(&1) {
        pnj.ataque_ticks = TICKS_ATAQUE_PNJ - 1;
    }
    sem_escudo.avancar_tick();
    assert_eq!(sem_escudo.jogadores[&1].vida, 100 - DANO_ATAQUE_PNJ);
}

/// A recarga de 420 ticks bloqueia nova aplicação sem debitar Fôlego.
#[test]
fn escudo_recarga_420_ticks() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.posicao = (ALCANCE_ESCUDO_M, 0.0);
    }
    garantir_nivel(&mut mundo, 1, 2);
    agendar_escudo(&mut mundo, 1, 1, 1, (ALCANCE_ESCUDO_M, 0.0));
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].escudo_recarga_ticks,
        RECARGA_ESCUDO_TICKS
    );
    // Conjurando em um aliado, o alvo permanece registrado durante a recarga.
    assert_eq!(mundo.jogadores[&1].escudo_alvo, Some(2));

    let em_recarga = ValidacaoComandos::validar(&mundo, 1, "escudo", 2, 2, Some((0.0, 0.0)));
    assert_eq!(em_recarga, Err(CodigoRecusa::EscudoEmRecarga));

    // Comando forjado durante a recarga: sem efeito e sem monotônicos.
    mundo.agendar_comando(comando_escudo(1, 2, 2, (0.0, 0.0)));
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].escudo_recarga_ticks,
        RECARGA_ESCUDO_TICKS - 1
    );
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_ESCUDO_FOLEGO
    );
    assert_eq!(mundo.jogadores[&1].seq, 1);
    assert_eq!(mundo.jogadores[&1].request_id, 1);

    for _ in 0..(RECARGA_ESCUDO_TICKS - 1) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].escudo_recarga_ticks, 0);
    // Em T+420 a recarga zera e o alvo registrado é limpo.
    assert_eq!(mundo.jogadores[&1].escudo_alvo, None);

    agendar_escudo(&mut mundo, 1, 3, 3, (0.0, 0.0));
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].escudo_recarga_ticks,
        RECARGA_ESCUDO_TICKS
    );
    assert_eq!(mundo.jogadores[&1].escudo_pv, ABSORCAO_ESCUDO);
    assert_eq!(mundo.jogadores[&1].seq, 3);
}

/// A absorção expira no tick T+150 e cada aplicação atribui, nunca acumula.
#[test]
fn escudo_expira_apos_150_ticks() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 2);
    agendar_escudo(&mut mundo, 1, 1, 1, (0.0, 0.0));
    mundo.avancar_tick();
    for _ in 0..(TICKS_DURACAO_ESCUDO - 1) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].escudo_ticks, 1);
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].escudo_ticks, 0);
    assert_eq!(mundo.jogadores[&1].escudo_pv, 0);
    assert_eq!(mundo.jogadores[&1].escudo_alvo, None);
    assert_eq!(
        mundo.jogadores[&1].escudo_recarga_ticks,
        RECARGA_ESCUDO_TICKS - TICKS_DURACAO_ESCUDO
    );
    assert_eq!(mundo.aplicar_dano_a_jogador(1, DANO_ATAQUE_PNJ), 0);
    assert_eq!(mundo.jogadores[&1].vida, 100 - DANO_ATAQUE_PNJ);

    // Com a recarga zerada, um aliado a 3 m recebe um escudo novo (não somado).
    for _ in 0..(RECARGA_ESCUDO_TICKS - TICKS_DURACAO_ESCUDO) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].escudo_recarga_ticks, 0);
    assert_eq!(mundo.jogadores[&1].escudo_alvo, None);
    mundo.adicionar_jogador(2);
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.posicao = (ALCANCE_ESCUDO_M, 0.0);
    }
    agendar_escudo(&mut mundo, 1, 2, 2, (ALCANCE_ESCUDO_M, 0.0));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&2].escudo_pv, ABSORCAO_ESCUDO);
    assert_eq!(mundo.jogadores[&2].escudo_alvo, Some(2));
    assert_eq!(mundo.jogadores[&1].escudo_pv, 0);
    assert_eq!(mundo.jogadores[&1].escudo_alvo, Some(2));
}

/// Os quatro campos do escudo entram no hash canônico, em ordem estável.
#[test]
fn hash_estado_cobre_escudo() {
    let mut primeiro = Mundo::new();
    primeiro.adicionar_jogador(1);
    garantir_nivel(&mut primeiro, 1, 2);
    let mut segundo = Mundo::new();
    segundo.adicionar_jogador(1);
    garantir_nivel(&mut segundo, 1, 2);
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    agendar_escudo(&mut primeiro, 1, 1, 1, (0.0, 0.0));
    primeiro.avancar_tick();
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());

    agendar_escudo(&mut segundo, 1, 1, 1, (0.0, 0.0));
    segundo.avancar_tick();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(jogador) = primeiro.jogadores.get_mut(&1) {
        jogador.escudo_pv = 100;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.escudo_pv = 100;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(jogador) = primeiro.jogadores.get_mut(&1) {
        jogador.escudo_ticks = 10;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.escudo_ticks = 10;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(jogador) = primeiro.jogadores.get_mut(&1) {
        jogador.escudo_recarga_ticks = 10;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.escudo_recarga_ticks = 10;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(jogador) = primeiro.jogadores.get_mut(&1) {
        jogador.escudo_alvo = Some(2);
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.escudo_alvo = Some(2);
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
}

/// Monta um comando `armadilha` com os monotônicos já preenchidos.
#[must_use]
fn comando_armadilha(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "armadilha".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda uma armadilha somente após validá-la contra o estado corrente.
fn agendar_armadilha(
    mundo: &mut Mundo,
    peer_id: u64,
    seq: i64,
    request_id: i64,
    ponto: (f64, f64),
) {
    assert!(
        ValidacaoComandos::validar(mundo, peer_id, "armadilha", seq, request_id, Some(ponto),)
            .is_ok()
    );
    mundo.agendar_comando(comando_armadilha(peer_id, seq, request_id, ponto));
}

#[test]
fn armadilha_custa_25_folego_e_5_materiais() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 3);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.materiais = 10;
    }
    assert_eq!(CUSTO_ARMADILHA_FOLEGO, 25);
    assert_eq!(CUSTO_ARMADILHA_MATERIAIS, 5);

    agendar_armadilha(&mut mundo, 1, 1, 1, (0.0, 0.0));
    mundo.avancar_tick();

    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.folego, FOLEGO_MAXIMO - CUSTO_ARMADILHA_FOLEGO);
    assert_eq!(jogador.materiais, 10 - CUSTO_ARMADILHA_MATERIAIS);
    assert_eq!(jogador.seq, 1);
    assert_eq!(jogador.request_id, 1);
    assert_eq!(jogador.armadilha_recarga_ticks, RECARGA_ARMADILHA_TICKS);
    assert_eq!(jogador.imobilizado_ticks, 0);
    assert_eq!(mundo.armadilhas.len(), 1);
    assert_eq!(mundo.proxima_armadilha_id, 2);
    let armadilha = &mundo.armadilhas[&1];
    assert_eq!(armadilha.id, 1);
    assert_eq!(armadilha.dono, 1);
    assert!(armadilha.posicao.0.abs() < 1e-12);
    assert!(armadilha.posicao.1.abs() < 1e-12);
    assert_eq!(armadilha.ticks_armar, TICKS_ARMAR_ARMADILHA);
    assert_eq!(armadilha.ticks_restantes, TICKS_DURACAO_ARMADILHA);

    // A recarga própria bloqueia uma segunda armadilha no mesmo instante.
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "armadilha", 2, 2, Some((0.0, 0.0))),
        Err(CodigoRecusa::ArmadilhaEmRecarga)
    );
    // A ordem de validação mantém Fôlego e Materiais antes da recarga.
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_ARMADILHA_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "armadilha", 2, 2, Some((0.0, 0.0))),
        Err(CodigoRecusa::FolegoInsuficiente)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_ARMADILHA_FOLEGO;
        jogador.materiais = CUSTO_ARMADILHA_MATERIAIS - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "armadilha", 2, 2, Some((0.0, 0.0))),
        Err(CodigoRecusa::SaldoInsuficiente)
    );
}

#[test]
fn armadilha_recusa_destino_alem_de_3_m() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 3);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.materiais = 20;
    }
    assert!((ALCANCE_ARMADILHA_M - 3.0).abs() < 1e-12);
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "armadilha", 1, 1, None),
        Err(CodigoRecusa::DestinoInvalido)
    );
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "armadilha", 1, 1, Some((3.0001, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
    assert!(ValidacaoComandos::validar(
        &mundo,
        1,
        "armadilha",
        1,
        1,
        Some((ALCANCE_ARMADILHA_M, 0.0)),
    )
    .is_ok());

    // Um comando enfileirado diretamente fora do alcance não cobra nem cria armadilha.
    mundo.agendar_comando(comando_armadilha(1, 1, 1, (3.0001, 0.0)));
    mundo.avancar_tick();
    assert!(mundo.armadilhas.is_empty());
    assert_eq!(mundo.proxima_armadilha_id, 1);
    assert_eq!(mundo.jogadores[&1].seq, 0);
    assert_eq!(mundo.jogadores[&1].request_id, 0);
    assert_eq!(mundo.jogadores[&1].folego, FOLEGO_MAXIMO);
    assert_eq!(mundo.jogadores[&1].materiais, 20);
}

#[test]
fn armadilha_imobiliza_inimigo_por_60_ticks_e_poupa_aliados() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    mundo.adicionar_jogador(3);
    garantir_nivel(&mut mundo, 1, 3);
    garantir_nivel(&mut mundo, 2, 3);
    garantir_nivel(&mut mundo, 3, 3);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.equipe = 1;
        jogador.materiais = 10;
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.equipe = 1;
        jogador.posicao = (RAIO_ARMADILHA_M / 2.0, 0.0);
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&3) {
        jogador.equipe = 2;
        jogador.posicao = (-RAIO_ARMADILHA_M / 2.0, 0.0);
    }
    assert!((RAIO_ARMADILHA_M - 1.0).abs() < 1e-12);
    assert_eq!(TICKS_IMOBILIZACAO_ARMADILHA, 60);

    agendar_armadilha(&mut mundo, 1, 1, 1, (0.0, 0.0));
    mundo.avancar_tick();
    assert_eq!(mundo.armadilhas.len(), 1);
    for _ in 0..(TICKS_ARMAR_ARMADILHA - 1) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.armadilhas[&1].ticks_armar, 1);
    assert_eq!(mundo.jogadores[&3].imobilizado_ticks, 0);
    // No trigésimo tick de arme o inimigo pisa; o aliado da mesma equipe passa.
    mundo.avancar_tick();
    assert!(mundo.armadilhas.is_empty());
    assert_eq!(
        mundo.jogadores[&3].imobilizado_ticks,
        TICKS_IMOBILIZACAO_ARMADILHA
    );
    assert_eq!(mundo.jogadores[&2].imobilizado_ticks, 0);

    // Enquanto imobilizado, `mover` não muda posição nem monotônicos.
    agendar_mover(&mut mundo, 3, 1, 1, (0.0, 0.0));
    mundo.avancar_tick();
    assert!((mundo.jogadores[&3].posicao.0 + RAIO_ARMADILHA_M / 2.0).abs() < 1e-12);
    assert_eq!(mundo.jogadores[&3].seq, 0);
    assert_eq!(mundo.jogadores[&3].request_id, 0);
    assert_eq!(
        mundo.jogadores[&3].imobilizado_ticks,
        TICKS_IMOBILIZACAO_ARMADILHA - 1
    );

    for _ in 0..(TICKS_IMOBILIZACAO_ARMADILHA - 2) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&3].imobilizado_ticks, 1);
    agendar_mover(&mut mundo, 3, 2, 2, (0.0, 0.0));
    mundo.avancar_tick();
    assert!(mundo.jogadores[&3].posicao.0.abs() < 1e-12);
    assert_eq!(mundo.jogadores[&3].seq, 2);
    assert_eq!(mundo.jogadores[&3].request_id, 2);
    assert_eq!(mundo.jogadores[&3].imobilizado_ticks, 0);
    assert_eq!(mundo.jogadores[&2].imobilizado_ticks, 0);
    assert!((mundo.jogadores[&2].posicao.0 - RAIO_ARMADILHA_M / 2.0).abs() < 1e-12);
}

#[test]
fn armadilha_expira_apos_1800_ticks_e_limite_de_tres() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 3);
    let mut seq = 1;
    for ponto in [(0.0, 0.0), (2.0, 0.0), (-2.0, 0.0)] {
        if let Some(jogador) = mundo.jogadores.get_mut(&1) {
            jogador.folego = FOLEGO_MAXIMO;
            jogador.materiais = 20;
            jogador.armadilha_recarga_ticks = 0;
        }
        agendar_armadilha(&mut mundo, 1, seq, seq, ponto);
        mundo.avancar_tick();
        seq += 1;
    }
    assert_eq!(TICKS_DURACAO_ARMADILHA, 1800);
    assert_eq!(MAX_ARMADILHAS_POR_JOGADOR, 3);
    assert_eq!(mundo.armadilhas.len(), MAX_ARMADILHAS_POR_JOGADOR);
    assert_eq!(mundo.proxima_armadilha_id, 4);
    for id in 1..=3 {
        assert_eq!(mundo.armadilhas[&id].dono, 1);
    }

    // Com recarga zerada e recursos suficientes, o limite de três ainda recusa.
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
        jogador.materiais = 20;
        jogador.armadilha_recarga_ticks = 0;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "armadilha", seq, seq, Some((0.0, 0.0))),
        Err(CodigoRecusa::SaldoInsuficiente)
    );
    mundo.agendar_comando(comando_armadilha(1, seq, seq, (0.0, 0.0)));
    mundo.avancar_tick();
    assert_eq!(mundo.armadilhas.len(), MAX_ARMADILHAS_POR_JOGADOR);
    assert_eq!(mundo.proxima_armadilha_id, 4);

    // Sem inimigo em raio, a armadilha expira exatamente 1800 ticks depois.
    let mut expiracao = Mundo::new();
    expiracao.adicionar_jogador(1);
    garantir_nivel(&mut expiracao, 1, 3);
    if let Some(jogador) = expiracao.jogadores.get_mut(&1) {
        jogador.materiais = 10;
    }
    agendar_armadilha(&mut expiracao, 1, 1, 1, (0.0, 0.0));
    expiracao.avancar_tick();
    assert_eq!(
        expiracao.armadilhas[&1].ticks_restantes,
        TICKS_DURACAO_ARMADILHA
    );
    for _ in 0..(TICKS_DURACAO_ARMADILHA - 1) {
        expiracao.avancar_tick();
    }
    assert_eq!(expiracao.armadilhas.len(), 1);
    assert_eq!(expiracao.armadilhas[&1].ticks_restantes, 1);
    expiracao.avancar_tick();
    assert!(expiracao.armadilhas.is_empty());
}

#[test]
fn hash_reflete_armadilha_e_imobilizacao() {
    let mut primeiro = Mundo::new();
    primeiro.adicionar_jogador(1);
    garantir_nivel(&mut primeiro, 1, 3);
    if let Some(jogador) = primeiro.jogadores.get_mut(&1) {
        jogador.materiais = 20;
    }
    let mut segundo = Mundo::new();
    segundo.adicionar_jogador(1);
    garantir_nivel(&mut segundo, 1, 3);
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.materiais = 20;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    agendar_armadilha(&mut primeiro, 1, 1, 1, (0.0, 0.0));
    primeiro.avancar_tick();
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    agendar_armadilha(&mut segundo, 1, 1, 1, (0.0, 0.0));
    segundo.avancar_tick();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(jogador) = primeiro.jogadores.get_mut(&1) {
        jogador.equipe = 2;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.equipe = 2;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(jogador) = primeiro.jogadores.get_mut(&1) {
        jogador.armadilha_recarga_ticks = 123;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.armadilha_recarga_ticks = 123;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(jogador) = primeiro.jogadores.get_mut(&1) {
        jogador.imobilizado_ticks = TICKS_IMOBILIZACAO_ARMADILHA;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.imobilizado_ticks = TICKS_IMOBILIZACAO_ARMADILHA;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(armadilha) = primeiro.armadilhas.get_mut(&1) {
        armadilha.ticks_armar = 7;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(armadilha) = segundo.armadilhas.get_mut(&1) {
        armadilha.ticks_armar = 7;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(armadilha) = primeiro.armadilhas.get_mut(&1) {
        armadilha.ticks_restantes = 1000;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(armadilha) = segundo.armadilhas.get_mut(&1) {
        armadilha.ticks_restantes = 1000;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(armadilha) = primeiro.armadilhas.get_mut(&1) {
        armadilha.posicao = (1.0, 1.0);
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(armadilha) = segundo.armadilhas.get_mut(&1) {
        armadilha.posicao = (1.0, 1.0);
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(armadilha) = primeiro.armadilhas.get_mut(&1) {
        armadilha.dono = 9;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(armadilha) = segundo.armadilhas.get_mut(&1) {
        armadilha.dono = 9;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());

    if let Some(armadilha) = primeiro.armadilhas.get_mut(&1) {
        armadilha.id = 42;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(armadilha) = segundo.armadilhas.get_mut(&1) {
        armadilha.id = 42;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
}

#[test]
fn espelho_local_seed_viabiliza_vitoria_e_reflete_hash() {
    let mut mundo = Mundo::new();
    assert!(mundo.nos.is_empty());
    let hash_inicial = mundo.hash_estado();

    insurgencia_sim::semear_espelho_local(&mut mundo);
    assert_eq!(mundo.nos.len(), 3);
    assert_eq!(mundo.ilhas.len(), 4);
    assert_eq!(mundo.suditos.len(), 1);
    assert_ne!(mundo.hash_estado(), hash_inicial);

    for (id, _) in insurgencia_sim::POSICOES_NOS_LOCAIS {
        mundo.adicionar_jogador(id);
    }
    for (id, posicao) in insurgencia_sim::POSICOES_NOS_LOCAIS {
        posicionar_jogador(&mut mundo, id, 1, posicao);
    }
    for (id, posicao) in insurgencia_sim::POSICOES_NOS_LOCAIS {
        agendar_no(&mut mundo, id, "propaganda_no", 10, 10, posicao);
    }
    for _ in 0..=TICKS_PROPAGANDA_NO {
        mundo.avancar_tick();
    }

    assert_eq!(mundo.resultado, Some(ResultadoPartida::Vitoria));
    assert_eq!(mundo.resistencia_ideologica, 0);
}

#[test]
fn dois_sinais_de_sincronia_iniciam_desafio() {
    assert_eq!(SINALIZADORES_SINCRONIA, 2);
    let mut mundo = Mundo::new();
    for peer_id in 1..=3 {
        mundo.adicionar_jogador(peer_id);
    }

    assert_eq!(mundo.sincronias_iniciadas, 0);
    assert!(mundo.sinalizadores_sincronia.is_empty());
    assert_eq!(mundo.sincronia_ticks_restantes, 0);

    sinalizar(&mut mundo, 1, 1);
    mundo.avancar_tick();
    assert_eq!(mundo.sincronia_ticks_restantes, TICKS_JANELA_SINCRONIA);
    assert_eq!(mundo.sinalizadores_sincronia.len(), 1);
    assert!(mundo.sinalizadores_sincronia.contains(&1));

    sinalizar(&mut mundo, 2, 2);
    mundo.avancar_tick();
    assert_eq!(mundo.sincronias_iniciadas, 1);
    assert!(mundo.sinalizadores_sincronia.is_empty());
    assert_eq!(mundo.sincronia_ticks_restantes, 0);
    assert_eq!(mundo.sinais.len(), 1);
    assert_eq!(
        mundo.sinais.front().map(String::as_str),
        Some("sincronia_iniciada:1")
    );
}

#[test]
fn peer_repetido_nao_inicia_sincronia() {
    let mut mundo = Mundo::new();
    for peer_id in 1..=2 {
        mundo.adicionar_jogador(peer_id);
    }
    sinalizar(&mut mundo, 1, 1);
    mundo.avancar_tick();
    sinalizar(&mut mundo, 1, 2);
    mundo.avancar_tick();

    assert_eq!(mundo.sincronias_iniciadas, 0);
    assert_eq!(mundo.sinalizadores_sincronia.len(), 1);
    assert!(mundo.sinalizadores_sincronia.contains(&1));
    assert_eq!(mundo.sincronia_ticks_restantes, TICKS_JANELA_SINCRONIA - 1);
}

#[test]
fn segundo_sinal_espacado_dentro_da_janela_inicia() {
    let mut mundo = Mundo::new();
    for peer_id in 1..=2 {
        mundo.adicionar_jogador(peer_id);
    }
    sinalizar(&mut mundo, 1, 1);
    mundo.avancar_tick();
    for _ in 0..100 {
        mundo.avancar_tick();
    }
    assert_eq!(
        mundo.sincronia_ticks_restantes,
        TICKS_JANELA_SINCRONIA - 100
    );
    assert_eq!(mundo.sinalizadores_sincronia.len(), 1);

    sinalizar(&mut mundo, 2, 2);
    mundo.avancar_tick();
    assert_eq!(mundo.sincronias_iniciadas, 1);
    assert!(mundo.sinalizadores_sincronia.is_empty());
    assert_eq!(mundo.sincronia_ticks_restantes, 0);
}

#[test]
fn terceiro_peer_apos_inicio_nao_inicia_nova_sincronia() {
    let mut mundo = Mundo::new();
    for peer_id in 1..=3 {
        mundo.adicionar_jogador(peer_id);
    }
    sinalizar(&mut mundo, 1, 1);
    mundo.avancar_tick();
    sinalizar(&mut mundo, 2, 2);
    mundo.avancar_tick();
    assert_eq!(mundo.sincronias_iniciadas, 1);

    // O terceiro peer só abre uma nova janela sozinho; não há segundo desafio.
    sinalizar(&mut mundo, 3, 3);
    mundo.avancar_tick();
    assert_eq!(mundo.sincronias_iniciadas, 1);
    assert_eq!(mundo.sinalizadores_sincronia.len(), 1);
    assert!(mundo.sinalizadores_sincronia.contains(&3));
    assert_eq!(mundo.sincronia_ticks_restantes, TICKS_JANELA_SINCRONIA);
}

/// Sinaliza um peer já registrado, validando antes de enfileirar.
fn sinalizar(mundo: &mut Mundo, peer_id: u64, seq: i64) {
    assert!(
        ValidacaoComandos::validar(mundo, peer_id, "sinalizar_sincronia", seq, seq, None,).is_ok()
    );
    mundo.agendar_comando(Comando {
        peer_id,
        acao: "sinalizar_sincronia".to_string(),
        seq,
        request_id: seq,
        destino: None,
    });
}

#[test]
fn entrada_escalonada_aplica_gas_e_nao_inicia() {
    let mut mundo = Mundo::new();
    for peer_id in 1..=3 {
        mundo.adicionar_jogador(peer_id);
    }

    sinalizar(&mut mundo, 1, 1);
    mundo.avancar_tick();
    for _ in 0..=TICKS_JANELA_SINCRONIA {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.sincronia_ticks_restantes, 0);
    assert_eq!(mundo.sinalizadores_escalonados.len(), 1);

    // O retardatário chega com a tentativa incompleta ainda memorizada.
    sinalizar(&mut mundo, 2, 2);
    mundo.avancar_tick();

    assert_eq!(mundo.sincronias_iniciadas, 0);
    assert_eq!(mundo.sincronia_ticks_restantes, 0);
    assert!(mundo.sinalizadores_sincronia.is_empty());
    assert!(mundo.sinalizadores_escalonados.is_empty());
    for peer_id in 1..=2 {
        assert_eq!(
            mundo
                .jogadores
                .get(&peer_id)
                .map(|j| j.gas_lacrimogeneo_ticks),
            Some(TICKS_GAS_LACRIMOGENEO)
        );
    }
    assert_eq!(mundo.sinais.len(), 1);
    assert!(mundo
        .sinais
        .front()
        .is_some_and(|s| s.starts_with("gas_lacrimogeneo:")));
}

#[test]
fn gas_causa_24_de_dano_e_expulsa_apos_tres_segundos() {
    let mut mundo = Mundo::new();
    for peer_id in 1..=2 {
        mundo.adicionar_jogador(peer_id);
    }
    for peer_id in 1..=2 {
        if let Some(jogador) = mundo.jogadores.get_mut(&peer_id) {
            jogador.posicao = (3.0, 4.0);
            jogador.gas_lacrimogeneo_ticks = TICKS_GAS_LACRIMOGENEO;
        }
    }
    let hash_antes = mundo.hash_estado();

    for _ in 0..TICKS_GAS_LACRIMOGENEO {
        mundo.avancar_tick();
    }

    for peer_id in 1..=2 {
        let Some(jogador) = mundo.jogadores.get(&peer_id) else {
            panic!("peer {peer_id} ausente");
        };
        assert_eq!(jogador.vida, 76, "8 de dano por segundo em 3 s");
        assert_eq!(jogador.gas_lacrimogeneo_ticks, 0);
        assert_eq!(jogador.posicao, POSICAO_EXPULSAO_SINCRONIA);
    }
    assert_eq!(mundo.sinais.len(), 2);
    assert!(mundo.sinais.iter().all(|s| s.starts_with("expulsao:")));
    assert_ne!(mundo.hash_estado(), hash_antes);
}

#[test]
fn escudo_reduz_gas_em_15_por_cento() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.gas_lacrimogeneo_ticks = TICKS_GAS_LACRIMOGENEO;
        jogador.escudo_ticks = 300;
        jogador.escudo_pv = 0;
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.gas_lacrimogeneo_ticks = TICKS_GAS_LACRIMOGENEO;
    }

    for _ in 0..TICKS_GAS_LACRIMOGENEO {
        mundo.avancar_tick();
    }

    // 80 décimos/s sem escudo (24 no total); 68 décimos/s com escudo (20 no total).
    assert_eq!(mundo.jogadores.get(&1).map(|j| j.vida), Some(80));
    assert_eq!(mundo.jogadores.get(&2).map(|j| j.vida), Some(76));
}

#[test]
fn gas_suspende_regeneracao_de_folego() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = 50;
        jogador.folego_ticks = 0;
        jogador.gas_lacrimogeneo_ticks = TICKS_GAS_LACRIMOGENEO;
    }

    for _ in 0..TICKS_GAS_LACRIMOGENEO {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores.get(&1).map(|j| j.folego), Some(50));

    for _ in 0..TICKS_REGENERACAO_FORA_COMBATE {
        mundo.avancar_tick();
    }
    assert_eq!(
        mundo.jogadores.get(&1).map(|j| j.folego),
        Some(51),
        "a regeneração volta ao terminar a exposição"
    );
}

/// Deixa a janela de um sinal único expirar e devolve o mundo resultante.
fn mundo_com_tentativa_expirada() -> Mundo {
    let mut mundo = Mundo::new();
    for peer_id in 1..=2 {
        mundo.adicionar_jogador(peer_id);
    }
    sinalizar(&mut mundo, 1, 1);
    mundo.avancar_tick();
    for _ in 0..TICKS_JANELA_SINCRONIA {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.sincronia_ticks_restantes, 0);
    assert_eq!(mundo.escalonada_ticks_restantes, TICKS_MEMORIA_ESCALONADA);
    mundo
}

#[test]
fn memoria_escalonada_pune_ate_o_ultimo_tick() {
    let mut mundo = mundo_com_tentativa_expirada();
    // A memória vale pelos 150 ticks seguidos à expiração, contando o próprio
    // tick em que a tentativa foi gravada; o sinal processado enquanto restar
    // mais de um tick ainda encontra a memória viva após o decremento do tick.
    for _ in 0..TICKS_MEMORIA_ESCALONADA - 2 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.escalonada_ticks_restantes, 2);

    sinalizar(&mut mundo, 2, 2);
    mundo.avancar_tick();
    assert_eq!(mundo.sincronias_iniciadas, 0);
    assert_eq!(
        mundo.jogadores.get(&2).map(|j| j.gas_lacrimogeneo_ticks),
        Some(TICKS_GAS_LACRIMOGENEO),
        "a última janela em que a memória ainda vale pune"
    );
}

#[test]
fn tentativa_esquecida_nao_pune_sinal_tardio() {
    let mut mundo = mundo_com_tentativa_expirada();
    for _ in 0..TICKS_MEMORIA_ESCALONADA {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.escalonada_ticks_restantes, 0);
    assert!(mundo.sinalizadores_escalonados.is_empty());

    sinalizar(&mut mundo, 2, 2);
    mundo.avancar_tick();
    assert_eq!(mundo.sincronia_ticks_restantes, TICKS_JANELA_SINCRONIA);
    assert_eq!(
        mundo.jogadores.get(&2).map(|j| j.gas_lacrimogeneo_ticks),
        Some(0)
    );
}

#[test]
fn peer_removido_sai_da_memoria_escalonada() {
    let mut mundo = mundo_com_tentativa_expirada();
    assert!(mundo.sinalizadores_escalonados.contains(&1));

    mundo.remover_jogador(1);
    assert!(
        mundo.sinalizadores_escalonados.is_empty(),
        "o id removido não pode ficar retido na memória"
    );

    for _ in 0..TICKS_MEMORIA_ESCALONADA {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.escalonada_ticks_restantes, 0);
    assert!(mundo.sinalizadores_escalonados.is_empty());
    assert!(!mundo
        .jogadores
        .values()
        .any(|j| j.gas_lacrimogeneo_ticks > 0));
}

#[test]
fn peer_sem_vida_nao_dispara_gas() {
    let mut mundo = mundo_com_tentativa_expirada();
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.vida = 0;
    }

    mundo.agendar_comando(Comando {
        peer_id: 2,
        acao: "sinalizar_sincronia".to_string(),
        seq: 2,
        request_id: 2,
        destino: None,
    });
    mundo.avancar_tick();
    assert_eq!(
        mundo.escalonada_ticks_restantes,
        TICKS_MEMORIA_ESCALONADA - 1,
        "memória apenas decresce; nada é apagado"
    );
    assert!(!mundo
        .jogadores
        .values()
        .any(|j| j.gas_lacrimogeneo_ticks > 0));
}

#[test]
fn hash_reflete_gas() {
    let mut primeira = Mundo::new();
    let mut segunda = Mundo::new();
    primeira.adicionar_jogador(1);
    segunda.adicionar_jogador(1);
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(jogador) = primeira.jogadores.get_mut(&1) {
        jogador.gas_lacrimogeneo_ticks = 30;
    }
    assert_ne!(
        primeira.hash_estado(),
        segunda.hash_estado(),
        "ticks de gás entram no hash"
    );

    let mut terceira = Mundo::new();
    terceira.adicionar_jogador(1);
    if let Some(jogador) = terceira.jogadores.get_mut(&1) {
        jogador.gas_lacrimogeneo_decimos = 3;
    }
    assert_ne!(
        terceira.hash_estado(),
        segunda.hash_estado(),
        "décimos retidos entram no hash"
    );

    let mut quarta = Mundo::new();
    quarta.adicionar_jogador(1);
    quarta.escalonada_ticks_restantes = 10;
    assert_ne!(
        quarta.hash_estado(),
        segunda.hash_estado(),
        "memória escalonada entra no hash"
    );

    let mut quinta = Mundo::new();
    quinta.adicionar_jogador(1);
    quinta.sinalizadores_escalonados.insert(1);
    assert_ne!(
        quinta.hash_estado(),
        segunda.hash_estado(),
        "sinalizadores escalonados entram no hash"
    );
}

#[test]
fn sinal_apos_janela_expirada_nao_inicia() {
    let mut mundo = Mundo::new();
    for peer_id in 1..=3 {
        mundo.adicionar_jogador(peer_id);
    }
    let agendar_sinal = |mundo: &mut Mundo, peer_id: u64, seq: i64| {
        assert!(
            ValidacaoComandos::validar(mundo, peer_id, "sinalizar_sincronia", seq, seq, None,)
                .is_ok()
        );
        mundo.agendar_comando(Comando {
            peer_id,
            acao: "sinalizar_sincronia".to_string(),
            seq,
            request_id: seq,
            destino: None,
        });
    };

    agendar_sinal(&mut mundo, 1, 1);
    mundo.avancar_tick();
    assert_eq!(mundo.sincronia_ticks_restantes, TICKS_JANELA_SINCRONIA);
    assert_eq!(mundo.sinalizadores_sincronia.len(), 1);

    // 150 decrementos fecham a janela; o 151º avanço é apenas limitado, não a fecha.
    for _ in 0..=TICKS_JANELA_SINCRONIA {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.sincronia_ticks_restantes, 0);

    // A tentativa incompleta ainda está memorizada: o retardatário é
    // entrada escalonada e recebe gás, sem abrir janela (`[HIPÓTESE]`).
    agendar_sinal(&mut mundo, 2, 2);
    mundo.avancar_tick();
    assert_eq!(mundo.sincronia_ticks_restantes, 0);
    assert!(mundo.sinalizadores_sincronia.is_empty());
    assert_eq!(mundo.sincronias_iniciadas, 0);
    assert_eq!(
        mundo.jogadores.get(&1).map(|j| j.gas_lacrimogeneo_ticks),
        Some(TICKS_GAS_LACRIMOGENEO)
    );
    assert_eq!(
        mundo.jogadores.get(&2).map(|j| j.gas_lacrimogeneo_ticks),
        Some(TICKS_GAS_LACRIMOGENEO)
    );
    assert_eq!(
        mundo.sinais.front().map(String::as_str),
        Some("gas_lacrimogeneo:152")
    );
}

#[test]
fn hash_reflete_sincronia() {
    let mut primeira = Mundo::new();
    let mut segunda = Mundo::new();
    for peer_id in 1..=3 {
        primeira.adicionar_jogador(peer_id);
        segunda.adicionar_jogador(peer_id);
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    primeira.sincronias_iniciadas = 2;
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    segunda.sincronias_iniciadas = 2;
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    primeira.sincronia_ticks_restantes = TICKS_JANELA_SINCRONIA - 1;
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    segunda.sincronia_ticks_restantes = TICKS_JANELA_SINCRONIA - 1;
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    // A iteração do BTreeSet é canônica: a ordem de inserção não altera o hash.
    primeira.sinalizadores_sincronia.insert(3);
    primeira.sinalizadores_sincronia.insert(1);
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
    segunda.sinalizadores_sincronia.insert(1);
    segunda.sinalizadores_sincronia.insert(3);
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    segunda.sinalizadores_sincronia.remove(&3);
    segunda.sinalizadores_sincronia.insert(2);
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
}

/// Monta um mundo com atacante na origem e vítima a 1 m, em `(1.0, 0.0)`.
#[must_use]
fn mundo_para_vandalismo() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    if let Some(vitima) = mundo.jogadores.get_mut(&2) {
        vitima.posicao = (1.0, 0.0);
    }
    mundo
}

/// Monta um comando `vandalismo` com os monotônicos já preenchidos.
#[must_use]
fn comando_vandalismo(peer_id: u64, seq: i64, request_id: i64, destino: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "vandalismo".to_string(),
        seq,
        request_id,
        destino: Some(destino),
    }
}

/// Agenda um vandalismo somente após validá-lo contra o estado corrente.
fn agendar_vandalismo(
    mundo: &mut Mundo,
    peer_id: u64,
    seq: i64,
    request_id: i64,
    destino: (f64, f64),
) {
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "vandalismo",
        seq,
        request_id,
        Some(destino),
    )
    .is_ok());
    mundo.agendar_comando(comando_vandalismo(peer_id, seq, request_id, destino));
}

/// Agenda `sinalizar_sincronia` somente após validá-lo.
fn agendar_sinal(mundo: &mut Mundo, peer_id: u64, seq: i64) {
    assert!(
        ValidacaoComandos::validar(mundo, peer_id, "sinalizar_sincronia", seq, seq, None,).is_ok()
    );
    mundo.agendar_comando(Comando {
        peer_id,
        acao: "sinalizar_sincronia".to_string(),
        seq,
        request_id: seq,
        destino: None,
    });
}

#[test]
fn vandalismo_causa_dano_silencio_e_cancela_canalizacao() {
    let mut mundo = mundo_para_vandalismo();
    mundo.adicionar_sudito(9, (1.0, 0.0));
    mundo.adicionar_no(4, (1.0, 0.0));
    if let Some(vitima) = mundo.jogadores.get_mut(&2) {
        vitima.vida = 200;
        vitima.coleta_ticks = 5;
        vitima.coleta_ponto = Some((1.0, 0.0));
        vitima.construcao_ticks = 7;
        vitima.construcao_ponto = Some((1.0, 0.0));
        vitima.ponte_ticks = 9;
        vitima.ponte_ponto = Some((1.0, 0.0));
        vitima.propaganda_alvo = Some(9);
        vitima.no_alvo = Some(4);
    }
    if let Some(sudito) = mundo.suditos.get_mut(&9) {
        sudito.propaganda_ticks = 20;
    }

    agendar_vandalismo(&mut mundo, 1, 1, 1, (1.0, 0.0));
    mundo.avancar_tick();

    assert_eq!(mundo.jogadores[&2].vida, 200_i64 - DANO_VANDALISMO);
    assert_eq!(
        mundo.jogadores[&2].silenciado_ticks,
        TICKS_SILENCIO_VANDALISMO
    );
    assert_eq!(
        mundo.jogadores[&1].vandalismo_recarga_ticks,
        RECARGA_VANDALISMO_TICKS,
    );
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_VANDALISMO_FOLEGO,
    );
    assert_eq!(mundo.jogadores[&1].seq, 1);
    assert_eq!(mundo.jogadores[&1].request_id, 1);

    let vitima = &mundo.jogadores[&2];
    assert_eq!(vitima.coleta_ticks, 0);
    assert_eq!(vitima.coleta_ponto, None);
    assert_eq!(vitima.construcao_ticks, 0);
    assert_eq!(vitima.construcao_ponto, None);
    assert_eq!(vitima.ponte_ticks, 0);
    assert_eq!(vitima.ponte_ponto, None);
    assert_eq!(vitima.propaganda_alvo, None);
    assert_eq!(vitima.no_alvo, None);
    assert_eq!(mundo.suditos[&9].propaganda_ticks, 0);
}

#[test]
fn vandalismo_recusa_alvo_fora_do_alcance() {
    let mut mundo = mundo_para_vandalismo();
    let destino = (3.0, 0.0);
    if let Some(vitima) = mundo.jogadores.get_mut(&2) {
        vitima.posicao = destino;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "vandalismo", 1, 1, Some(destino)),
        Err(CodigoRecusa::AlvoInvalido),
    );

    mundo.agendar_comando(comando_vandalismo(1, 1, 1, destino));
    mundo.avancar_tick();

    assert_eq!(mundo.jogadores[&2].vida, 100);
    assert_eq!(mundo.jogadores[&2].silenciado_ticks, 0);
    assert_eq!(mundo.jogadores[&1].seq, 0);
    assert_eq!(mundo.jogadores[&1].request_id, 0);
    assert_eq!(mundo.jogadores[&1].vandalismo_recarga_ticks, 0);
}

#[test]
fn vandalismo_recusa_folego_insuficiente() {
    let mut mundo = mundo_para_vandalismo();
    if let Some(atacante) = mundo.jogadores.get_mut(&1) {
        atacante.folego = CUSTO_VANDALISMO_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "vandalismo", 1, 1, Some((1.0, 0.0))),
        Err(CodigoRecusa::FolegoInsuficiente),
    );

    mundo.agendar_comando(comando_vandalismo(1, 1, 1, (1.0, 0.0)));
    mundo.avancar_tick();

    assert_eq!(mundo.jogadores[&2].vida, 100);
    assert_eq!(mundo.jogadores[&2].silenciado_ticks, 0);
    assert_eq!(mundo.jogadores[&1].seq, 0);
    assert_eq!(mundo.jogadores[&1].request_id, 0);
    assert_eq!(mundo.jogadores[&1].vandalismo_recarga_ticks, 0);
}

#[test]
fn vandalismo_recusa_durante_recarga() {
    let mut mundo = mundo_para_vandalismo();
    if let Some(atacante) = mundo.jogadores.get_mut(&1) {
        atacante.vandalismo_recarga_ticks = RECARGA_VANDALISMO_TICKS;
    }
    assert_eq!(
        CodigoRecusa::VandalismoEmRecarga.to_string(),
        "vandalismo em recarga",
    );
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "vandalismo", 1, 1, Some((1.0, 0.0))),
        Err(CodigoRecusa::VandalismoEmRecarga),
    );

    mundo.agendar_comando(comando_vandalismo(1, 1, 1, (1.0, 0.0)));
    mundo.avancar_tick();

    assert_eq!(mundo.jogadores[&2].vida, 100);
    assert_eq!(mundo.jogadores[&2].silenciado_ticks, 0);
    assert_eq!(mundo.jogadores[&1].seq, 0);
    assert_eq!(mundo.jogadores[&1].request_id, 0);
    assert_eq!(
        mundo.jogadores[&1].vandalismo_recarga_ticks,
        RECARGA_VANDALISMO_TICKS - 1,
    );
}

#[test]
fn vandalismo_recusa_durante_silencio() {
    let mut mundo = mundo_para_vandalismo();
    if let Some(atacante) = mundo.jogadores.get_mut(&1) {
        atacante.silenciado_ticks = TICKS_SILENCIO_VANDALISMO;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "vandalismo", 1, 1, Some((1.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada),
    );

    mundo.agendar_comando(comando_vandalismo(1, 1, 1, (1.0, 0.0)));
    mundo.avancar_tick();

    assert_eq!(mundo.jogadores[&2].vida, 100);
    assert_eq!(mundo.jogadores[&2].silenciado_ticks, 0);
    assert_eq!(mundo.jogadores[&1].seq, 0);
    assert_eq!(mundo.jogadores[&1].request_id, 0);
    assert_eq!(mundo.jogadores[&1].vandalismo_recarga_ticks, 0);
    assert_eq!(mundo.ultima_recusa, Some(CodigoRecusa::AcaoBloqueada));
    assert_eq!(
        mundo.jogadores[&1].silenciado_ticks,
        TICKS_SILENCIO_VANDALISMO - 1,
    );
}

#[test]
fn vandalismo_limite_de_alcance_2m01() {
    let mut mundo = mundo_para_vandalismo();
    // Fronteira exata: 2,01 m está além de `ALCANCE_CONTATO_M` (2 m).
    let destino = (2.01, 0.0);
    if let Some(vitima) = mundo.jogadores.get_mut(&2) {
        vitima.posicao = destino;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "vandalismo", 1, 1, Some(destino)),
        Err(CodigoRecusa::AlvoInvalido),
    );

    mundo.agendar_comando(comando_vandalismo(1, 1, 1, destino));
    mundo.avancar_tick();

    assert_eq!(mundo.jogadores[&2].vida, 100);
    assert_eq!(mundo.jogadores[&2].silenciado_ticks, 0);
    assert_eq!(mundo.jogadores[&2].posicao, destino);
    assert_eq!(mundo.jogadores[&1].seq, 0);
    assert_eq!(mundo.jogadores[&1].request_id, 0);
    assert_eq!(mundo.jogadores[&1].folego, FOLEGO_MAXIMO);
    assert_eq!(mundo.jogadores[&1].vandalismo_recarga_ticks, 0);
    assert_eq!(mundo.ultima_recusa, None);
}

#[test]
fn jogador_silenciado_nao_sinaliza_sincronia() {
    let mut mundo = Mundo::new();
    for peer_id in 1..=3 {
        mundo.adicionar_jogador(peer_id);
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = TICKS_SILENCIO_VANDALISMO;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "sinalizar_sincronia", 1, 1, None),
        Err(CodigoRecusa::AcaoBloqueada),
    );

    mundo.agendar_comando(Comando {
        peer_id: 1,
        acao: "sinalizar_sincronia".to_string(),
        seq: 2,
        request_id: 2,
        destino: None,
    });
    agendar_sinal(&mut mundo, 2, 1);
    mundo.avancar_tick();

    assert_eq!(mundo.sincronias_iniciadas, 0);
    assert!(mundo.sinais.is_empty());
    assert_eq!(mundo.sinalizadores_sincronia.len(), 1);
    assert!(!mundo.sinalizadores_sincronia.contains(&1));
    assert!(mundo.sinalizadores_sincronia.contains(&2));
    assert_eq!(mundo.jogadores[&1].seq, 0);
    assert_eq!(mundo.jogadores[&1].request_id, 0);
    assert_eq!(mundo.ultima_recusa, Some(CodigoRecusa::AcaoBloqueada));
    assert_eq!(
        mundo.jogadores[&1].silenciado_ticks,
        TICKS_SILENCIO_VANDALISMO - 1,
    );

    for _ in 1..TICKS_SILENCIO_VANDALISMO {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].silenciado_ticks, 0);
    assert!(ValidacaoComandos::validar(&mundo, 1, "sinalizar_sincronia", 1, 1, None).is_ok());
}

#[test]
fn hash_reflete_vandalismo_e_silencio() {
    let mut primeira = mundo_para_vandalismo();
    let mut segunda = mundo_para_vandalismo();
    for mundo in [&mut primeira, &mut segunda] {
        agendar_vandalismo(mundo, 1, 1, 1, (1.0, 0.0));
        mundo.avancar_tick();
    }

    assert_eq!(primeira.hash_estado(), segunda.hash_estado());
    assert_eq!(
        primeira.jogadores[&2].silenciado_ticks,
        TICKS_SILENCIO_VANDALISMO,
    );

    if let Some(vitima) = segunda.jogadores.get_mut(&2) {
        vitima.silenciado_ticks = 0;
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(vitima) = segunda.jogadores.get_mut(&2) {
        vitima.silenciado_ticks = TICKS_SILENCIO_VANDALISMO;
    }
    assert_eq!(primeira.hash_estado(), segunda.hash_estado());

    if let Some(atacante) = segunda.jogadores.get_mut(&1) {
        atacante.vandalismo_recarga_ticks = 0;
    }
    assert_ne!(primeira.hash_estado(), segunda.hash_estado());
}

/// Monta um comando `coleta_eficiente` com os monotônicos já preenchidos.
#[must_use]
fn comando_coleta_eficiente(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "coleta_eficiente".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda uma ativação somente após validá-la contra o estado corrente.
fn agendar_coleta_eficiente(
    mundo: &mut Mundo,
    peer_id: u64,
    seq: i64,
    request_id: i64,
    ponto: (f64, f64),
) {
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "coleta_eficiente",
        seq,
        request_id,
        Some(ponto),
    )
    .is_ok());
    mundo.agendar_comando(comando_coleta_eficiente(peer_id, seq, request_id, ponto));
}

#[test]
fn coleta_eficiente_esta_na_whitelist_e_exige_destino() {
    // 37 tokens desde a Oficina de Campo (Artesão W, ciclo 102).
    assert_eq!(ACOES_PERMITIDAS.len(), 37);
    assert!(ACOES_PERMITIDAS.contains(&"coleta_eficiente"));
    assert!(acao_exige_destino("coleta_eficiente"));
    assert_eq!(
        ACOES_PERMITIDAS
            .iter()
            .filter(|acao| acao_exige_destino(acao))
            .count(),
        30,
    );
}

#[test]
fn coleta_eficiente_conclui_em_90_ticks_e_credita_os_mesmos_recursos() {
    const PONTO: (f64, f64) = (0.5, 0.25);
    let mut eficiente = Mundo::new();
    eficiente.adicionar_jogador(1);
    agendar_mover(&mut eficiente, 1, 1, 1, PONTO);
    eficiente.avancar_tick();

    // Ativação e primeira coleta no mesmo tick: o buff já dobra o primeiro passo.
    agendar_coleta_eficiente(&mut eficiente, 1, 2, 2, PONTO);
    agendar_coleta(&mut eficiente, 1, 3, 3, PONTO);
    eficiente.avancar_tick();
    assert_eq!(eficiente.jogadores[&1].coleta_ticks, 2);
    assert_eq!(
        eficiente.jogadores[&1].coleta_eficiente_ticks,
        TICKS_BUFF_COLETA_EFICIENTE,
    );

    let mut seq = 3_i64;
    for _ in 0..(TICKS_COLETA / 2 - 1) {
        seq += 1;
        agendar_coleta(&mut eficiente, 1, seq, seq, PONTO);
        eficiente.avancar_tick();
    }

    let mut normal = Mundo::new();
    normal.adicionar_jogador(1);
    agendar_mover(&mut normal, 1, 1, 1, PONTO);
    normal.avancar_tick();
    for seq in 2..=(TICKS_COLETA + 1) {
        agendar_coleta(&mut normal, 1, seq, seq, PONTO);
        normal.avancar_tick();
    }

    for mundo in [&eficiente, &normal] {
        let jogador = &mundo.jogadores[&1];
        assert_eq!(jogador.materiais, 2);
        assert_eq!(jogador.suprimentos, 3);
        assert_eq!(jogador.coleta_ticks, 0);
        assert_eq!(jogador.coleta_ponto, None);
    }
    assert_eq!(normal.tick - eficiente.tick, TICKS_COLETA / 2);
}

#[test]
fn segunda_ativacao_durante_o_buff_e_recusada_sem_acumular() {
    const PONTO: (f64, f64) = (0.0, 0.0);
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    agendar_coleta_eficiente(&mut mundo, 1, 1, 1, PONTO);
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].coleta_eficiente_ticks,
        TICKS_BUFF_COLETA_EFICIENTE,
    );
    assert_eq!(
        mundo.jogadores[&1].coleta_eficiente_recarga_ticks,
        RECARGA_COLETA_EFICIENTE_TICKS,
    );
    let folego_apos_ativacao = mundo.jogadores[&1].folego;

    let recusado = ValidacaoComandos::validar(&mundo, 1, "coleta_eficiente", 2, 2, Some(PONTO));
    assert_eq!(recusado, Err(CodigoRecusa::ColetaEficienteEmRecarga));

    // Um comando forjado não pode reativar nem acumular o buff em curso.
    mundo.agendar_comando(comando_coleta_eficiente(1, 2, 2, PONTO));
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(
        jogador.coleta_eficiente_ticks,
        TICKS_BUFF_COLETA_EFICIENTE - 1,
    );
    assert_eq!(
        jogador.coleta_eficiente_recarga_ticks,
        RECARGA_COLETA_EFICIENTE_TICKS - 1,
    );
    assert_eq!(jogador.folego, folego_apos_ativacao);
    assert_eq!(jogador.seq, 1);
    assert_eq!(jogador.request_id, 1);
}

#[test]
fn coleta_eficiente_recusa_destino_fora_do_ponto_do_jogador() {
    const PONTO: (f64, f64) = (0.25, 0.5);
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    agendar_mover(&mut mundo, 1, 1, 1, PONTO);
    mundo.avancar_tick();

    let sem_destino = ValidacaoComandos::validar(&mundo, 1, "coleta_eficiente", 2, 2, None);
    assert_eq!(sem_destino, Err(CodigoRecusa::DestinoInvalido));
    let fora_do_ponto =
        ValidacaoComandos::validar(&mundo, 1, "coleta_eficiente", 2, 2, Some((0.0, 0.0)));
    assert_eq!(fora_do_ponto, Err(CodigoRecusa::DestinoInvalido));
    let aceito = ValidacaoComandos::validar(&mundo, 1, "coleta_eficiente", 2, 2, Some(PONTO));
    assert!(aceito.is_ok());
}

#[test]
fn coleta_eficiente_recusa_folego_insuficiente() {
    const PONTO: (f64, f64) = (0.0, 0.0);
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_COLETA_EFICIENTE_FOLEGO - 1;
    }

    let recusado = ValidacaoComandos::validar(&mundo, 1, "coleta_eficiente", 1, 1, Some(PONTO));
    assert_eq!(recusado, Err(CodigoRecusa::FolegoInsuficiente));

    // Comando forjado não debita Fôlego nem ativa o buff.
    mundo.agendar_comando(comando_coleta_eficiente(1, 1, 1, PONTO));
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.coleta_eficiente_ticks, 0);
    assert_eq!(jogador.coleta_eficiente_recarga_ticks, 0);
    assert_eq!(jogador.folego, CUSTO_COLETA_EFICIENTE_FOLEGO - 1);
    assert_eq!(jogador.seq, 0);
}

#[test]
fn coleta_eficiente_em_recarga_e_recusada_ate_o_fim_da_recarga() {
    const PONTO: (f64, f64) = (0.0, 0.0);
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.coleta_eficiente_recarga_ticks = 1;
    }

    let recusado = ValidacaoComandos::validar(&mundo, 1, "coleta_eficiente", 1, 1, Some(PONTO));
    assert_eq!(recusado, Err(CodigoRecusa::ColetaEficienteEmRecarga));

    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].coleta_eficiente_recarga_ticks, 0);
    assert!(ValidacaoComandos::validar(&mundo, 1, "coleta_eficiente", 1, 1, Some(PONTO)).is_ok());
}

#[test]
fn coleta_eficiente_decrementa_exatamente_e_altera_o_hash() {
    const PONTO: (f64, f64) = (0.0, 0.0);
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    agendar_coleta_eficiente(&mut mundo, 1, 1, 1, PONTO);
    mundo.avancar_tick();

    for _ in 0..TICKS_BUFF_COLETA_EFICIENTE {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].coleta_eficiente_ticks, 0);
    assert_eq!(
        mundo.jogadores[&1].coleta_eficiente_recarga_ticks,
        RECARGA_COLETA_EFICIENTE_TICKS - TICKS_BUFF_COLETA_EFICIENTE,
    );

    for _ in 0..(RECARGA_COLETA_EFICIENTE_TICKS - TICKS_BUFF_COLETA_EFICIENTE) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].coleta_eficiente_recarga_ticks, 0);
    agendar_coleta_eficiente(&mut mundo, 1, 2, 2, PONTO);
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].coleta_eficiente_ticks,
        TICKS_BUFF_COLETA_EFICIENTE,
    );
    assert_eq!(
        mundo.jogadores[&1].coleta_eficiente_recarga_ticks,
        RECARGA_COLETA_EFICIENTE_TICKS,
    );

    let mut base = Mundo::new();
    base.adicionar_jogador(1);
    let hash_base = base.hash_estado();
    assert_eq!(hash_base.len(), 64);

    let mut com_buff = Mundo::new();
    com_buff.adicionar_jogador(1);
    if let Some(jogador) = com_buff.jogadores.get_mut(&1) {
        jogador.coleta_eficiente_ticks = 7;
    }
    assert_ne!(com_buff.hash_estado(), hash_base);

    let mut em_recarga = Mundo::new();
    em_recarga.adicionar_jogador(1);
    if let Some(jogador) = em_recarga.jogadores.get_mut(&1) {
        jogador.coleta_eficiente_recarga_ticks = 11;
    }
    assert_ne!(em_recarga.hash_estado(), hash_base);

    let mut copia = Mundo::new();
    copia.adicionar_jogador(1);
    if let Some(jogador) = copia.jogadores.get_mut(&1) {
        jogador.coleta_eficiente_ticks = 7;
    }
    assert_eq!(copia.hash_estado(), com_buff.hash_estado());
}

#[test]
fn sinalizar_alavanca_fora_de_alcance_e_recusado() {
    let mut mundo = mundo_com_alavancas();
    posicionar(&mut mundo, (5.0, 5.0));

    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "sinalizar_alavanca", 1, 1, None),
        Err(CodigoRecusa::AlavancaForaDeAlcance)
    );
}

#[test]
fn sinalizar_alavanca_fora_de_alcance_nao_avanca_monotonicos() {
    let mut mundo = mundo_com_alavancas();
    posicionar(&mut mundo, (5.0, 5.0));

    mundo.agendar_comando(comando_sinalizar_alavanca(1, 7, 7));
    mundo.avancar_tick();

    assert_eq!(mundo.jogadores[&1].seq, 0);
    assert_eq!(mundo.jogadores[&1].request_id, 0);
}

#[test]
fn sequencia_correta_captura_a_ilha() {
    let mut mundo = mundo_com_alavancas();
    let hash_inicial = mundo.hash_estado();
    let mut seq = 0;

    for (indice, posicao) in [(1, (0.0, 0.0)), (2, (10.0, 0.0)), (3, (20.0, 0.0))] {
        posicionar(&mut mundo, posicao);
        seq += 1;
        agendar_sinalizar_alavanca(&mut mundo, seq, seq);
        mundo.avancar_tick();
        assert_eq!(mundo.desafios_alavanca[&1].progresso, indice);
    }

    let desafio = &mundo.desafios_alavanca[&1];
    assert!(desafio.capturada);
    assert!(mundo.ilhas[&1].controlada);
    assert_eq!(mundo.ilhas[&1].controle_ticks, TICKS_CONTROLE_ILHA);
    assert!(mundo
        .sinais
        .iter()
        .any(|sinal| sinal.as_str() == "ilha_convertida:1"));
    assert_ne!(mundo.hash_estado(), hash_inicial);

    // Sem Súdito convertido, a ilha capturada pelo desafio permanece controlada.
    for _ in 0..5 {
        mundo.avancar_tick();
    }
    assert!(mundo.ilhas[&1].controlada);
}

#[test]
fn alavanca_fora_de_ordem_reinicia_a_sequencia() {
    let mut mundo = mundo_com_alavancas();
    let mut seq = 0;

    posicionar(&mut mundo, (0.0, 0.0));
    seq += 1;
    agendar_sinalizar_alavanca(&mut mundo, seq, seq);
    mundo.avancar_tick();
    assert_eq!(mundo.desafios_alavanca[&1].progresso, 1);

    posicionar(&mut mundo, (20.0, 0.0));
    seq += 1;
    agendar_sinalizar_alavanca(&mut mundo, seq, seq);
    mundo.avancar_tick();

    let desafio = &mundo.desafios_alavanca[&1];
    assert_eq!(desafio.progresso, 0);
    assert_eq!(desafio.bloqueado_ticks, TICKS_REINICIO_ALAVANCA);
    assert!(!desafio.capturada);
    assert!(!mundo.ilhas[&1].controlada);
    assert!(mundo
        .sinais
        .iter()
        .any(|sinal| sinal.as_str() == "alavanca_reiniciada:1"));
}

#[test]
fn janela_de_oito_segundos_reinicia_progresso() {
    let mut mundo = mundo_com_alavancas();
    posicionar(&mut mundo, (0.0, 0.0));
    agendar_sinalizar_alavanca(&mut mundo, 1, 1);
    mundo.avancar_tick();
    assert_eq!(mundo.desafios_alavanca[&1].progresso, 1);

    for _ in 0..=TICKS_JANELA_ALAVANCA {
        mundo.avancar_tick();
    }

    assert_eq!(mundo.desafios_alavanca[&1].progresso, 0);
}

#[test]
fn limite_de_quarenta_e_cinco_segundos_reinicia_o_desafio() {
    let mut mundo = mundo_com_alavancas();
    assert_eq!(
        mundo.desafios_alavanca[&1].ticks_restantes,
        TICKS_LIMITE_ALAVANCA
    );

    for _ in 0..TICKS_LIMITE_ALAVANCA {
        mundo.avancar_tick();
    }

    let desafio = &mundo.desafios_alavanca[&1];
    assert_eq!(desafio.ticks_restantes, TICKS_LIMITE_ALAVANCA);
    assert_eq!(desafio.progresso, 0);
    assert!(!desafio.capturada);
}

/// Monta um `Mundo` com o ponto de coleta na origem e dois peers.
fn mundo_com_ponto_coleta() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    mundo.adicionar_ponto_coleta(1, (0.0, 0.0));
    mundo
}

/// Valida e agenda um `coletar_ponto` no ponto fixo a partir do peer.
fn agendar_coleta_ponto(mundo: &mut Mundo, peer_id: u64, seq: i64) {
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "coletar_ponto",
        seq,
        seq,
        Some((0.0, 0.0)),
    )
    .is_ok());
    mundo.agendar_comando(Comando {
        peer_id,
        acao: "coletar_ponto".to_string(),
        seq,
        request_id: seq,
        destino: Some((0.0, 0.0)),
    });
}

/// Avança `ticks` ticks no mundo.
fn avancar_ticks(mundo: &mut Mundo, ticks: i64) {
    for _ in 0..ticks {
        mundo.avancar_tick();
    }
}

#[test]
fn coletar_ponto_credita_cinco_materiais_por_ciclo() {
    let mut mundo = mundo_com_ponto_coleta();
    posicionar(&mut mundo, (0.0, 0.0));
    agendar_coleta_ponto(&mut mundo, 1, 1);

    avancar_ticks(&mut mundo, TICKS_CICLO_PONTO_COLETA - 1);
    assert_eq!(
        mundo.jogadores[&1].materiais, 0,
        "o crédito só acontece ao completar o ciclo"
    );

    avancar_ticks(&mut mundo, 1);
    assert_eq!(mundo.jogadores[&1].materiais, MATERIAIS_POR_CICLO_PONTO);
    assert_eq!(
        mundo.pontos_coleta[&1].ciclos_restantes,
        CICLOS_ESTOQUE_PONTO - 1
    );
    assert_eq!(mundo.pontos_coleta[&1].ciclo_ticks, 0);
}

#[test]
fn ponto_esgota_apos_tres_ciclos_e_recarrega_em_vinte_segundos() {
    let mut mundo = mundo_com_ponto_coleta();
    posicionar(&mut mundo, (0.0, 0.0));
    agendar_coleta_ponto(&mut mundo, 1, 1);

    avancar_ticks(&mut mundo, TICKS_CICLO_PONTO_COLETA * 3);
    assert_eq!(mundo.jogadores[&1].materiais, MATERIAIS_POR_CICLO_PONTO * 3);
    let ponto = mundo.pontos_coleta[&1];
    assert_eq!(ponto.ciclos_restantes, 0);
    assert_eq!(ponto.recarga_ticks, TICKS_RECARGA_PONTO_COLETA);
    assert_eq!(ponto.coletor, None);
    assert!(mundo.sinais.contains(&"ponto_esgotado:1".to_owned()));

    avancar_ticks(&mut mundo, TICKS_RECARGA_PONTO_COLETA);
    let recarregado = mundo.pontos_coleta[&1];
    assert_eq!(recarregado.ciclos_restantes, CICLOS_ESTOQUE_PONTO);
    assert_eq!(recarregado.recarga_ticks, 0);
}

#[test]
fn coletar_ponto_fora_do_ponto_e_recusado_sem_credito() {
    let mut mundo = mundo_com_ponto_coleta();
    posicionar(&mut mundo, (5.0, 0.0));

    let recusa = ValidacaoComandos::validar(&mundo, 1, "coletar_ponto", 1, 1, Some((0.0, 0.0)));
    assert!(matches!(recusa, Err(CodigoRecusa::DestinoInvalido)));
    assert_eq!(mundo.jogadores[&1].materiais, 0);
}

#[test]
fn comando_de_coleta_forjado_sem_ponto_nao_credita() {
    let mut mundo = mundo_com_ponto_coleta();
    posicionar(&mut mundo, (5.0, 0.0));

    // Sem validação, o núcleo ainda assim ignora o comando: o ponto está longe.
    mundo.agendar_comando(Comando {
        peer_id: 1,
        acao: "coletar_ponto".to_string(),
        seq: 1,
        request_id: 1,
        destino: Some((0.0, 0.0)),
    });
    avancar_ticks(&mut mundo, TICKS_CICLO_PONTO_COLETA);

    assert_eq!(mundo.jogadores[&1].materiais, 0);
    assert_eq!(
        mundo.pontos_coleta[&1].ciclos_restantes,
        CICLOS_ESTOQUE_PONTO
    );
}

#[test]
fn sair_do_ponto_cancela_o_ciclo_sem_credito() {
    let mut mundo = mundo_com_ponto_coleta();
    posicionar(&mut mundo, (0.0, 0.0));
    agendar_coleta_ponto(&mut mundo, 1, 1);

    avancar_ticks(&mut mundo, TICKS_CICLO_PONTO_COLETA / 2);
    posicionar(&mut mundo, (5.0, 0.0));
    avancar_ticks(&mut mundo, TICKS_CICLO_PONTO_COLETA);

    assert_eq!(mundo.jogadores[&1].materiais, 0);
    assert_eq!(mundo.pontos_coleta[&1].ciclo_ticks, 0);
    assert_eq!(mundo.pontos_coleta[&1].coletor, None);
    assert_eq!(
        mundo.pontos_coleta[&1].ciclos_restantes,
        CICLOS_ESTOQUE_PONTO
    );
}

#[test]
fn ponto_esgotado_recusa_com_codigo_tipado() {
    let mut mundo = mundo_com_ponto_coleta();
    posicionar(&mut mundo, (0.0, 0.0));
    agendar_coleta_ponto(&mut mundo, 1, 1);
    avancar_ticks(&mut mundo, TICKS_CICLO_PONTO_COLETA * 3);

    let recusa = ValidacaoComandos::validar(&mundo, 1, "coletar_ponto", 2, 2, Some((0.0, 0.0)));
    assert!(matches!(recusa, Err(CodigoRecusa::PontoDeColetaEsgotado)));
}

#[test]
fn segundo_peer_nao_acelera_nem_recebe_o_ciclo_do_coletor() {
    let mut mundo = mundo_com_ponto_coleta();
    posicionar(&mut mundo, (0.0, 0.0));
    if let Some(segundo) = mundo.jogadores.get_mut(&2) {
        segundo.posicao = (0.0, 0.0);
    }
    agendar_coleta_ponto(&mut mundo, 1, 1);
    avancar_ticks(&mut mundo, 10);

    agendar_coleta_ponto(&mut mundo, 2, 1);
    avancar_ticks(&mut mundo, TICKS_CICLO_PONTO_COLETA - 10);

    assert_eq!(mundo.jogadores[&1].materiais, MATERIAIS_POR_CICLO_PONTO);
    assert_eq!(mundo.jogadores[&2].materiais, 0);
    assert_eq!(mundo.pontos_coleta[&1].coletor, Some(1));
}

#[test]
fn hash_reflete_estoque_e_coletor_do_ponto() {
    let mut mundo = mundo_com_ponto_coleta();
    posicionar(&mut mundo, (0.0, 0.0));
    let inicial = mundo.hash_estado();

    agendar_coleta_ponto(&mut mundo, 1, 1);
    avancar_ticks(&mut mundo, 1);
    let em_curso = mundo.hash_estado();
    assert_ne!(inicial, em_curso, "o coletor entra no hash");

    avancar_ticks(&mut mundo, TICKS_CICLO_PONTO_COLETA - 1);
    let apos_ciclo = mundo.hash_estado();
    assert_ne!(em_curso, apos_ciclo, "estoque e ciclo entram no hash");
}

#[test]
fn coletar_ponto_dispensa_nivel_e_exige_destino() {
    assert!(acao_exige_destino("coletar_ponto"));
    assert!(ACOES_PERMITIDAS.contains(&"coletar_ponto"));
    assert!(
        ValidacaoComandos::validar(&Mundo::new(), 1, "coletar_ponto", 1, 1, None).is_err(),
        "peer ausente é recusado antes do destino"
    );
}

#[test]
fn critico_ilha_meio_esta_na_whitelist_sem_exigir_destino() {
    assert!(ACOES_PERMITIDAS.contains(&"intentar_critico_ilha_meio"));
    assert!(!acao_exige_destino("intentar_critico_ilha_meio"));
}

#[test]
fn critico_ilha_meio_valido_altera_hash_e_registra_tick() {
    fn aplicar_critico(mundo: &mut Mundo) {
        mundo.agendar_comando(Comando {
            peer_id: 1,
            acao: "intentar_critico_ilha_meio".to_owned(),
            seq: 1,
            request_id: 1,
            destino: None,
        });
        mundo.avancar_tick();
    }

    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let inicial = mundo.hash_estado();
    let folego_inicial = mundo.jogadores[&1].folego;
    let antes = (
        mundo.suditos.len(),
        mundo.pnjs.len(),
        mundo.nos.len(),
        mundo.ilhas.len(),
    );

    aplicar_critico(&mut mundo);

    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.critico_ilha_meio, Some(0));
    assert_eq!(jogador.folego, folego_inicial - CUSTO_CRITICO_FOLEGO);
    assert_eq!(jogador.seq, 1);
    assert_eq!(jogador.request_id, 1);
    assert_eq!(jogador.vida, 100);
    assert_eq!(jogador.materiais, 0);
    assert_eq!(jogador.suprimentos, 0);
    assert!(mundo.resultado.is_none());
    assert_eq!(
        (
            mundo.suditos.len(),
            mundo.pnjs.len(),
            mundo.nos.len(),
            mundo.ilhas.len()
        ),
        antes,
        "suditos, pnjs, nós e ilhas inalterados"
    );
    assert_ne!(mundo.hash_estado(), inicial, "o crítico entra no hash");

    let mut gemeo = Mundo::new();
    gemeo.adicionar_jogador(1);
    aplicar_critico(&mut gemeo);
    assert_eq!(
        gemeo.hash_estado(),
        mundo.hash_estado(),
        "mesmo roteiro, mesmo hash"
    );
}

#[test]
fn critico_repetido_recusa_sem_mudar_registro_nem_monotonicos() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.agendar_comando(Comando {
        peer_id: 1,
        acao: "intentar_critico_ilha_meio".to_owned(),
        seq: 1,
        request_id: 1,
        destino: None,
    });
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].critico_ilha_meio, Some(0));

    mundo.agendar_comando(Comando {
        peer_id: 1,
        acao: "intentar_critico_ilha_meio".to_owned(),
        seq: 2,
        request_id: 2,
        destino: None,
    });
    mundo.avancar_tick();

    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.critico_ilha_meio, Some(0));
    assert_eq!(jogador.seq, 1, "recusa não avança o monotônico");
    assert_eq!(jogador.request_id, 1);
}

#[test]
fn critico_sem_folego_e_partida_encerrada_sao_recusados_pelo_validador() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_CRITICO_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "intentar_critico_ilha_meio", 1, 1, None),
        Err(CodigoRecusa::FolegoInsuficiente)
    );
    mundo.agendar_comando(Comando {
        peer_id: 1,
        acao: "intentar_critico_ilha_meio".to_owned(),
        seq: 1,
        request_id: 1,
        destino: None,
    });
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.critico_ilha_meio, None);
    assert_eq!(jogador.seq, 0, "recusa no tick não avança monotônicos");
    assert_eq!(jogador.folego, CUSTO_CRITICO_FOLEGO - 1);

    let mut encerrada = Mundo::new();
    encerrada.adicionar_jogador(1);
    encerrada.resultado = Some(ResultadoPartida::Vitoria);
    assert_eq!(
        ValidacaoComandos::validar(&encerrada, 1, "intentar_critico_ilha_meio", 1, 1, None),
        Err(CodigoRecusa::AcaoBloqueada)
    );

    let mut morto = Mundo::new();
    morto.adicionar_jogador(1);
    if let Some(jogador) = morto.jogadores.get_mut(&1) {
        jogador.vida = 0;
    }
    assert_eq!(
        ValidacaoComandos::validar(&morto, 1, "intentar_critico_ilha_meio", 1, 1, None),
        Err(CodigoRecusa::AcaoBloqueada)
    );
}

#[test]
fn critico_silenciado_e_recusado_sem_avancar_monotonicos() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 10;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "intentar_critico_ilha_meio", 1, 1, None),
        Err(CodigoRecusa::AcaoBloqueada)
    );

    mundo.agendar_comando(Comando {
        peer_id: 1,
        acao: "intentar_critico_ilha_meio".to_owned(),
        seq: 1,
        request_id: 1,
        destino: None,
    });
    mundo.avancar_tick();
    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.critico_ilha_meio, None);
    assert_eq!(jogador.seq, 0);
}

#[test]
fn critico_duplicado_no_mesmo_tick_aplica_uma_vez() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    let folego_inicial = mundo.jogadores[&1].folego;
    for seq in [1, 2] {
        mundo.agendar_comando(Comando {
            peer_id: 1,
            acao: "intentar_critico_ilha_meio".to_owned(),
            seq,
            request_id: seq,
            destino: None,
        });
    }
    mundo.avancar_tick();

    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.critico_ilha_meio, Some(0));
    assert_eq!(jogador.seq, 1, "o duplicado no mesmo tick não avança");
    assert_eq!(jogador.folego, folego_inicial - CUSTO_CRITICO_FOLEGO);
}

#[test]
fn hash_isola_a_serializacao_do_critico() {
    let mut com = Mundo::new();
    com.adicionar_jogador(1);
    com.agendar_comando(Comando {
        peer_id: 1,
        acao: "intentar_critico_ilha_meio".to_owned(),
        seq: 1,
        request_id: 1,
        destino: None,
    });
    com.avancar_tick();

    // Mesmo tick, monotônicos e Fôlego; única diferença: o campo serializado.
    let mut sem = Mundo::new();
    sem.adicionar_jogador(1);
    if let Some(jogador) = sem.jogadores.get_mut(&1) {
        jogador.seq = 1;
        jogador.request_id = 1;
        jogador.folego -= CUSTO_CRITICO_FOLEGO;
    }
    sem.avancar_tick();

    assert_eq!(com.jogadores[&1].folego, sem.jogadores[&1].folego);
    assert_eq!(com.jogadores[&1].critico_ilha_meio, Some(0));
    assert_eq!(sem.jogadores[&1].critico_ilha_meio, None);
    assert_ne!(
        com.hash_estado(),
        sem.hash_estado(),
        "sem serializar o campo, os hashes seriam iguais"
    );
}

#[test]
fn critico_nao_altera_colecoes_do_espelho_semeado() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    insurgencia_sim::semear_espelho_local(&mut mundo);
    mundo.adicionar_pnj(1, (1.0, 1.0));
    let antes = (
        mundo.suditos.keys().copied().collect::<Vec<_>>(),
        mundo.pnjs.keys().copied().collect::<Vec<_>>(),
        mundo.nos.keys().copied().collect::<Vec<_>>(),
        mundo.ilhas.keys().copied().collect::<Vec<_>>(),
    );
    assert!(
        !antes.0.is_empty() && !antes.1.is_empty() && !antes.2.is_empty() && !antes.3.is_empty(),
        "espelho semeado com todas as coleções não vazias"
    );

    mundo.agendar_comando(Comando {
        peer_id: 1,
        acao: "intentar_critico_ilha_meio".to_owned(),
        seq: 1,
        request_id: 1,
        destino: None,
    });
    mundo.avancar_tick();

    assert_eq!(
        (
            mundo.suditos.keys().copied().collect::<Vec<_>>(),
            mundo.pnjs.keys().copied().collect::<Vec<_>>(),
            mundo.nos.keys().copied().collect::<Vec<_>>(),
            mundo.ilhas.keys().copied().collect::<Vec<_>>(),
        ),
        antes,
        "ids das coleções inalterados pelo crítico"
    );
    assert!(mundo.resultado.is_none());
    assert!(mundo.jogadores[&1].critico_ilha_meio.is_some());
}

fn mundo_com_jogador_nivel2() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.nivel = 2;
    }
    mundo
}

fn agendar_fuga(mundo: &mut Mundo, seq: i64) {
    mundo.agendar_comando(Comando {
        peer_id: 1,
        acao: "fuga_pelas_sombras".to_owned(),
        seq,
        request_id: seq,
        destino: None,
    });
}

#[test]
fn fuga_valida_aplica_90_debita_recarga_e_decai_um_por_tick() {
    let mut mundo = mundo_com_jogador_nivel2();
    let folego_inicial = mundo.jogadores[&1].folego;
    let inicial = mundo.hash_estado();

    agendar_fuga(&mut mundo, 1);
    mundo.avancar_tick();

    let jogador = &mundo.jogadores[&1];
    assert_eq!(jogador.invisivel_ticks, TICKS_FUGA_BASE);
    assert_eq!(jogador.fuga_recarga_ticks, RECARGA_FUGA_TICKS);
    assert_eq!(jogador.folego, folego_inicial - CUSTO_FUGA_FOLEGO);
    assert_eq!(jogador.seq, 1);
    assert_ne!(mundo.hash_estado(), inicial, "a fuga entra no hash");

    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].invisivel_ticks, TICKS_FUGA_BASE - 1);
    assert_eq!(
        mundo.jogadores[&1].fuga_recarga_ticks,
        RECARGA_FUGA_TICKS - 1
    );

    let mut gemeo = mundo_com_jogador_nivel2();
    agendar_fuga(&mut gemeo, 1);
    gemeo.avancar_tick();
    gemeo.avancar_tick();
    assert_eq!(gemeo.hash_estado(), mundo.hash_estado());
}

#[test]
fn fuga_junto_a_barricada_aplica_150() {
    let mut mundo = mundo_com_jogador_nivel2();
    mundo.barreiras.insert(
        1,
        barreira_teste(1, 1, (2.0, 0.0), PV_BARREIRA, TICKS_DURACAO_BARREIRA),
    );

    agendar_fuga(&mut mundo, 1);
    mundo.avancar_tick();

    assert_eq!(mundo.jogadores[&1].invisivel_ticks, TICKS_FUGA_ESTRUTURA);

    // Exatamente 3 m também estende; 3,5 m, não.
    for (distancia, esperado) in [(3.0, TICKS_FUGA_ESTRUTURA), (3.5, TICKS_FUGA_BASE)] {
        let mut cada = mundo_com_jogador_nivel2();
        cada.barreiras.insert(
            1,
            barreira_teste(1, 1, (distancia, 0.0), PV_BARREIRA, TICKS_DURACAO_BARREIRA),
        );
        agendar_fuga(&mut cada, 1);
        cada.avancar_tick();
        assert_eq!(cada.jogadores[&1].invisivel_ticks, esperado);
    }
}

#[test]
fn fuga_recusas_tipadas_sem_debito_nem_monotonicos() {
    // Fôlego insuficiente (validador e tick).
    let mut sem_folego = mundo_com_jogador_nivel2();
    if let Some(jogador) = sem_folego.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_FUGA_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&sem_folego, 1, "fuga_pelas_sombras", 1, 1, None),
        Err(CodigoRecusa::FolegoInsuficiente)
    );
    agendar_fuga(&mut sem_folego, 1);
    sem_folego.avancar_tick();
    assert_eq!(sem_folego.jogadores[&1].invisivel_ticks, 0);
    assert_eq!(sem_folego.jogadores[&1].seq, 0);
    assert_eq!(sem_folego.jogadores[&1].folego, CUSTO_FUGA_FOLEGO - 1);

    // Em recarga.
    let mut recarga = mundo_com_jogador_nivel2();
    if let Some(jogador) = recarga.jogadores.get_mut(&1) {
        jogador.fuga_recarga_ticks = 10;
    }
    assert_eq!(
        ValidacaoComandos::validar(&recarga, 1, "fuga_pelas_sombras", 1, 1, None),
        Err(CodigoRecusa::FugaEmRecarga)
    );

    // Silenciado e nível 1 (W exige 2).
    let mut silenciado = mundo_com_jogador_nivel2();
    if let Some(jogador) = silenciado.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 5;
    }
    assert_eq!(
        ValidacaoComandos::validar(&silenciado, 1, "fuga_pelas_sombras", 1, 1, None),
        Err(CodigoRecusa::AcaoBloqueada)
    );
    let mut nivel1 = Mundo::new();
    nivel1.adicionar_jogador(1);
    assert_eq!(
        ValidacaoComandos::validar(&nivel1, 1, "fuga_pelas_sombras", 1, 1, None),
        Err(CodigoRecusa::AcaoBloqueada)
    );

    // Partida encerrada e whitelist sem destino.
    let mut encerrada = mundo_com_jogador_nivel2();
    encerrada.resultado = Some(ResultadoPartida::Vitoria);
    assert_eq!(
        ValidacaoComandos::validar(&encerrada, 1, "fuga_pelas_sombras", 1, 1, None),
        Err(CodigoRecusa::AcaoBloqueada)
    );

    // Dirigidas pelo tick: nenhuma recusa debita, avança monotônicos ou aplica.
    for (rotulo, montar) in [
        (
            "recarga",
            (|mundo: &mut Mundo| {
                if let Some(jogador) = mundo.jogadores.get_mut(&1) {
                    jogador.fuga_recarga_ticks = 10;
                }
            }) as fn(&mut Mundo),
        ),
        (
            "silenciado",
            (|mundo: &mut Mundo| {
                if let Some(jogador) = mundo.jogadores.get_mut(&1) {
                    jogador.silenciado_ticks = 5;
                }
            }) as fn(&mut Mundo),
        ),
        (
            "encerrada",
            (|mundo: &mut Mundo| {
                mundo.resultado = Some(ResultadoPartida::Vitoria);
            }) as fn(&mut Mundo),
        ),
        (
            "morto",
            (|mundo: &mut Mundo| {
                if let Some(jogador) = mundo.jogadores.get_mut(&1) {
                    jogador.vida = 0;
                }
            }) as fn(&mut Mundo),
        ),
    ] {
        let mut mundo = mundo_com_jogador_nivel2();
        montar(&mut mundo);
        let folego_inicial = mundo.jogadores[&1].folego;
        agendar_fuga(&mut mundo, 1);
        mundo.avancar_tick();
        let jogador = &mundo.jogadores[&1];
        assert_eq!(jogador.invisivel_ticks, 0, "{rotulo}: não aplica");
        assert_eq!(jogador.seq, 0, "{rotulo}: seq não avança");
        assert_eq!(jogador.request_id, 0, "{rotulo}: request_id não avança");
        assert_eq!(jogador.folego, folego_inicial, "{rotulo}: sem débito");
    }

    assert!(ACOES_PERMITIDAS.contains(&"fuga_pelas_sombras"));
    assert!(!acao_exige_destino("fuga_pelas_sombras"));
}

#[test]
fn fuga_quebra_ao_atacar_e_a_outra_acao_mas_nao_ao_mover() {
    // `mover` não quebra: só o decaimento de 1 tick.
    let mut movendo = mundo_com_jogador_nivel2();
    agendar_fuga(&mut movendo, 1);
    movendo.avancar_tick();
    agendar_mover(&mut movendo, 1, 2, 2, (0.5, 0.0));
    movendo.avancar_tick();
    assert_eq!(movendo.jogadores[&1].invisivel_ticks, TICKS_FUGA_BASE - 1);
    assert_eq!(
        movendo.jogadores[&1].posicao,
        (0.5, 0.0),
        "o mover foi aplicado"
    );

    // Outra habilidade instantânea (crítico) quebra no mesmo tick.
    let mut criticando = mundo_com_jogador_nivel2();
    agendar_fuga(&mut criticando, 1);
    criticando.avancar_tick();
    criticando.agendar_comando(Comando {
        peer_id: 1,
        acao: "intentar_critico_ilha_meio".to_owned(),
        seq: 2,
        request_id: 2,
        destino: None,
    });
    criticando.avancar_tick();
    assert_eq!(criticando.jogadores[&1].invisivel_ticks, 0);
    assert!(criticando.jogadores[&1].critico_ilha_meio.is_some());

    // `atacar_forte` (ramo void) também quebra ao aplicar o dano.
    let mut atacando = mundo_com_jogador_nivel2();
    atacando.adicionar_jogador(2);
    posicionar(&mut atacando, (0.0, 0.0));
    if let Some(alvo) = atacando.jogadores.get_mut(&2) {
        alvo.posicao = (1.0, 0.0);
    }
    agendar_fuga(&mut atacando, 1);
    atacando.avancar_tick();
    assert_eq!(atacando.jogadores[&1].invisivel_ticks, TICKS_FUGA_BASE);
    atacando.agendar_comando(Comando {
        peer_id: 1,
        acao: "atacar_forte".to_owned(),
        seq: 2,
        request_id: 2,
        destino: Some((1.0, 0.0)),
    });
    atacando.avancar_tick();
    assert_eq!(atacando.jogadores[&1].invisivel_ticks, 0);
    concluir_ataque_forte(&mut atacando);
    assert!(atacando.jogadores[&2].vida < 100, "o ataque foi aplicado");
}

#[test]
fn fuga_quebra_tambem_por_escudo_e_sincronia_e_nao_por_canalizacao_nem_recusa() {
    // Escudo aplicado (ramo booleano) quebra e protege.
    let mut escudando = mundo_com_jogador_nivel2();
    agendar_fuga(&mut escudando, 1);
    escudando.avancar_tick();
    escudando.agendar_comando(Comando {
        peer_id: 1,
        acao: "escudo".to_owned(),
        seq: 2,
        request_id: 2,
        destino: Some((0.0, 0.0)),
    });
    escudando.avancar_tick();
    assert_eq!(escudando.jogadores[&1].invisivel_ticks, 0);
    assert_eq!(escudando.jogadores[&1].escudo_pv, ABSORCAO_ESCUDO);

    // Sinalizar sincronia (ramo void) quebra ao registrar.
    let mut sinalizando = mundo_com_jogador_nivel2();
    agendar_fuga(&mut sinalizando, 1);
    sinalizando.avancar_tick();
    sinalizando.agendar_comando(Comando {
        peer_id: 1,
        acao: "sinalizar_sincronia".to_owned(),
        seq: 2,
        request_id: 2,
        destino: None,
    });
    sinalizando.avancar_tick();
    assert_eq!(sinalizando.jogadores[&1].invisivel_ticks, 0);
    assert_eq!(sinalizando.jogadores[&1].seq, 2);

    // Canalização iniciada (construir barreira) não quebra: só decai 1 tick.
    let mut construindo = mundo_com_jogador_nivel2();
    if let Some(jogador) = construindo.jogadores.get_mut(&1) {
        jogador.materiais = CUSTO_BARREIRA_MATERIAIS;
    }
    agendar_fuga(&mut construindo, 1);
    construindo.avancar_tick();
    construindo.agendar_comando(Comando {
        peer_id: 1,
        acao: "construir_barreira".to_owned(),
        seq: 2,
        request_id: 2,
        destino: Some((0.0, 0.0)),
    });
    construindo.avancar_tick();
    assert_eq!(
        construindo.jogadores[&1].invisivel_ticks,
        TICKS_FUGA_BASE - 1
    );
    assert!(construindo.jogadores[&1].construcao_ticks > 0);

    // Ataque recusado por Fôlego não quebra nem danifica.
    let mut recusado = mundo_com_jogador_nivel2();
    recusado.adicionar_jogador(2);
    if let Some(alvo) = recusado.jogadores.get_mut(&2) {
        alvo.posicao = (1.0, 0.0);
    }
    agendar_fuga(&mut recusado, 1);
    recusado.avancar_tick();
    if let Some(jogador) = recusado.jogadores.get_mut(&1) {
        jogador.folego = 10;
    }
    recusado.agendar_comando(Comando {
        peer_id: 1,
        acao: "atacar_forte".to_owned(),
        seq: 2,
        request_id: 2,
        destino: Some((1.0, 0.0)),
    });
    recusado.avancar_tick();
    assert_eq!(recusado.jogadores[&1].invisivel_ticks, TICKS_FUGA_BASE - 1);
    assert_eq!(recusado.jogadores[&2].vida, 100);

    // Peer morto sinalizando não quebra: só o decaimento de 1 tick.
    let mut morto = mundo_com_jogador_nivel2();
    if let Some(jogador) = morto.jogadores.get_mut(&1) {
        jogador.vida = 0;
        jogador.invisivel_ticks = 10;
    }
    morto.agendar_comando(Comando {
        peer_id: 1,
        acao: "sinalizar_sincronia".to_owned(),
        seq: 1,
        request_id: 1,
        destino: None,
    });
    morto.avancar_tick();
    assert_eq!(morto.jogadores[&1].invisivel_ticks, 9);
}

#[test]
fn fuga_quebra_ao_atacar_no_com_dano_aplicado() {
    let mut mundo = mundo_com_jogador_nivel2();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.nivel = 6;
    }
    mundo.adicionar_no(1, (0.0, 0.0));
    let resistencia_inicial = mundo.resistencia_ideologica;

    agendar_fuga(&mut mundo, 1);
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].invisivel_ticks, TICKS_FUGA_BASE);

    mundo.agendar_comando(Comando {
        peer_id: 1,
        acao: "atacar_no".to_owned(),
        seq: 2,
        request_id: 2,
        destino: Some((0.0, 0.0)),
    });
    mundo.avancar_tick();

    assert_eq!(mundo.jogadores[&1].invisivel_ticks, 0);
    assert!(
        mundo.resistencia_ideologica < resistencia_inicial,
        "o dano ao Nó foi aplicado"
    );
}

#[test]
fn hash_isola_os_campos_da_fuga() {
    let mut com = mundo_com_jogador_nivel2();
    agendar_fuga(&mut com, 1);
    com.avancar_tick();

    // Mundo equivalente por campos públicos: difere só nos dois campos novos.
    let mut equivalente = mundo_com_jogador_nivel2();
    if let Some(jogador) = equivalente.jogadores.get_mut(&1) {
        jogador.seq = 1;
        jogador.request_id = 1;
        jogador.folego -= CUSTO_FUGA_FOLEGO;
        jogador.invisivel_ticks = TICKS_FUGA_BASE + 1;
        jogador.fuga_recarga_ticks = RECARGA_FUGA_TICKS + 1;
    }
    equivalente.avancar_tick();
    assert_eq!(
        equivalente.hash_estado(),
        com.hash_estado(),
        "preset equivalente produz o mesmo estado"
    );

    let mut sem_campos = mundo_com_jogador_nivel2();
    if let Some(jogador) = sem_campos.jogadores.get_mut(&1) {
        jogador.seq = 1;
        jogador.request_id = 1;
        jogador.folego -= CUSTO_FUGA_FOLEGO;
    }
    sem_campos.avancar_tick();
    assert_eq!(sem_campos.jogadores[&1].folego, com.jogadores[&1].folego);
    assert_eq!(sem_campos.jogadores[&1].seq, com.jogadores[&1].seq);
    assert_ne!(
        sem_campos.hash_estado(),
        com.hash_estado(),
        "sem serializar invisível/recarga, os hashes seriam iguais"
    );

    // Um campo de cada vez: omitir qualquer um deles da serialização diverge.
    for (invisivel_preset, recarga_preset) in
        [(TICKS_FUGA_BASE + 1, 0), (0, RECARGA_FUGA_TICKS + 1)]
    {
        let mut variante = mundo_com_jogador_nivel2();
        if let Some(jogador) = variante.jogadores.get_mut(&1) {
            jogador.seq = 1;
            jogador.request_id = 1;
            jogador.folego -= CUSTO_FUGA_FOLEGO;
            jogador.invisivel_ticks = invisivel_preset;
            jogador.fuga_recarga_ticks = recarga_preset;
        }
        variante.avancar_tick();
        assert_eq!(variante.jogadores[&1].seq, com.jogadores[&1].seq);
        assert_eq!(variante.jogadores[&1].folego, com.jogadores[&1].folego);
        assert_ne!(variante.hash_estado(), com.hash_estado());
    }
}

#[test]
fn fuga_expira_e_reusa_apos_a_recarga() {
    let mut mundo = mundo_com_jogador_nivel2();
    agendar_fuga(&mut mundo, 1);
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].invisivel_ticks, TICKS_FUGA_BASE);

    avancar_ticks(&mut mundo, TICKS_FUGA_BASE);
    assert_eq!(mundo.jogadores[&1].invisivel_ticks, 0);

    avancar_ticks(&mut mundo, RECARGA_FUGA_TICKS - TICKS_FUGA_BASE);
    assert_eq!(mundo.jogadores[&1].fuga_recarga_ticks, 0);

    agendar_fuga(&mut mundo, 2);
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].invisivel_ticks, TICKS_FUGA_BASE);
    assert_eq!(mundo.jogadores[&1].seq, 2);
}

fn mundo_ferido_nivel3(vida: i64) -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.nivel = 3;
        jogador.vida = vida;
    }
    mundo
}

#[test]
fn resiliencia_base_recupera_um_a_cada_quinze_ticks() {
    let mut mundo = mundo_ferido_nivel3(50);

    avancar_ticks(&mut mundo, TICKS_RESILIENCIA_BASE - 1);
    assert_eq!(mundo.jogadores[&1].vida, 50);
    assert_eq!(
        mundo.jogadores[&1].resiliencia_ticks,
        TICKS_RESILIENCIA_BASE - 1
    );

    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].vida, 51);
    assert_eq!(mundo.jogadores[&1].resiliencia_ticks, 0);
}

#[test]
fn resiliencia_junto_ao_ponto_recupera_um_a_cada_seis_ticks() {
    let mut mundo = mundo_com_ponto_coleta();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.nivel = 3;
        jogador.vida = 50;
    }

    avancar_ticks(&mut mundo, TICKS_RESILIENCIA_AURA - 1);
    assert_eq!(mundo.jogadores[&1].vida, 50);

    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].vida, 51);

    // Exatamente no alcance (4 m) a aura vale; além, acumula na base sem curar.
    for (distancia, esperado_vida, esperado_res) in [
        (ALCANCE_RECURSO_NATURAL_M, 51, 0),
        (4.5, 50, TICKS_RESILIENCIA_AURA),
    ] {
        let mut cada = Mundo::new();
        cada.adicionar_jogador(1);
        cada.adicionar_ponto_coleta(1, (distancia, 0.0));
        if let Some(jogador) = cada.jogadores.get_mut(&1) {
            jogador.nivel = 3;
            jogador.vida = 50;
        }
        avancar_ticks(&mut cada, TICKS_RESILIENCIA_AURA);
        assert_eq!(cada.jogadores[&1].vida, esperado_vida);
        assert_eq!(cada.jogadores[&1].resiliencia_ticks, esperado_res);
    }
}

#[test]
fn resiliencia_nao_acumula_com_nivel_baixo_morte_ou_gas_e_sem_burst_no_teto() {
    // Nível 2: nada acumula (acumulador presetado é preservado, não zerado).
    let mut nivel2 = mundo_ferido_nivel3(50);
    if let Some(jogador) = nivel2.jogadores.get_mut(&1) {
        jogador.nivel = 2;
        jogador.resiliencia_ticks = 7;
    }
    avancar_ticks(&mut nivel2, TICKS_RESILIENCIA_BASE);
    assert_eq!(nivel2.jogadores[&1].vida, 50);
    assert_eq!(nivel2.jogadores[&1].resiliencia_ticks, 7);

    // Morto: nada acumula.
    let mut morto = mundo_ferido_nivel3(0);
    if let Some(jogador) = morto.jogadores.get_mut(&1) {
        jogador.resiliencia_ticks = 7;
    }
    avancar_ticks(&mut morto, TICKS_RESILIENCIA_BASE);
    assert_eq!(morto.jogadores[&1].vida, 0);
    assert_eq!(morto.jogadores[&1].resiliencia_ticks, 7);

    // Gás congela o acúmulo (presetado preservado) enquanto o dano incide:
    // 20 ticks a 8 hp/s = 8 de dano exato sobre os 50 iniciais.
    let mut gas = mundo_ferido_nivel3(50);
    if let Some(jogador) = gas.jogadores.get_mut(&1) {
        jogador.gas_lacrimogeneo_ticks = 30;
        jogador.resiliencia_ticks = 7;
    }
    avancar_ticks(&mut gas, 20);
    assert_eq!(gas.jogadores[&1].vida, 42);
    assert_eq!(gas.jogadores[&1].resiliencia_ticks, 7);

    // Teto: acumulador zera em vida cheia; dano depois não cura em burst.
    let mut teto = mundo_ferido_nivel3(VIDA_MAXIMA - 1);
    avancar_ticks(&mut teto, TICKS_RESILIENCIA_BASE + 5);
    assert_eq!(teto.jogadores[&1].vida, VIDA_MAXIMA);
    assert_eq!(teto.jogadores[&1].resiliencia_ticks, 0);
    teto.aplicar_dano_a_jogador(1, 10);
    assert_eq!(teto.jogadores[&1].vida, VIDA_MAXIMA - 10);
    avancar_ticks(&mut teto, TICKS_RESILIENCIA_BASE - 1);
    assert_eq!(teto.jogadores[&1].vida, VIDA_MAXIMA - 10);
    teto.avancar_tick();
    assert_eq!(teto.jogadores[&1].vida, VIDA_MAXIMA - 9);
}

#[test]
fn resiliencia_continua_durante_coleta_e_entra_no_hash() {
    // Canalização de coleta ativa (estado preset) não suspende a resiliência.
    let mut coletando = mundo_ferido_nivel3(50);
    if let Some(jogador) = coletando.jogadores.get_mut(&1) {
        jogador.coleta_ticks = 10;
        jogador.coleta_ponto = Some((0.0, 0.0));
    }
    avancar_ticks(&mut coletando, TICKS_RESILIENCIA_BASE);
    assert_eq!(coletando.jogadores[&1].vida, 51);

    // Isolamento: pares iguais exceto o acumulador serializado.
    let mut com = mundo_ferido_nivel3(50);
    if let Some(jogador) = com.jogadores.get_mut(&1) {
        jogador.resiliencia_ticks = TICKS_RESILIENCIA_BASE - 1;
    }
    com.avancar_tick();
    let mut sem = mundo_ferido_nivel3(51);
    sem.avancar_tick();
    assert_eq!(sem.jogadores[&1].vida, 51);
    assert_eq!(sem.jogadores[&1].resiliencia_ticks, 1);
    assert_eq!(com.jogadores[&1].resiliencia_ticks, 0);
    assert_eq!(com.jogadores[&1].folego, sem.jogadores[&1].folego);
    assert_ne!(
        com.hash_estado(),
        sem.hash_estado(),
        "sem serializar o acumulador, os hashes seriam iguais"
    );
}

/// Mundo com alavancas, 2 jogadores e os 4 guardas base longe do desafio.
fn mundo_com_base_e_dois_jogadores() -> Mundo {
    let mut mundo = mundo_com_alavancas();
    mundo.adicionar_jogador(2);
    for id in 1..=4 {
        mundo.adicionar_pnj(id, (50.0, 50.0));
    }
    mundo
}

/// Quantidade de PNJs extras da penalidade que estão ativos.
fn guardas_extras_ativos(mundo: &Mundo) -> usize {
    [101_u64, 102, 103, 104]
        .iter()
        .filter(|&&id| mundo.pnjs.get(&id).is_some_and(|pnj| pnj.ativo))
        .count()
}

#[test]
fn penalidade_dobra_guardas_com_segundo_aliado_da_mesma_equipe() {
    let mut mundo = mundo_com_base_e_dois_jogadores();
    posicionar(&mut mundo, (0.0, 0.0));
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.posicao = (0.5, 0.0);
    }
    let hash_antes = mundo.hash_estado();
    mundo.avancar_tick();
    assert_eq!(guardas_extras_ativos(&mundo), 4);
    assert!(mundo.desafios_alavanca[&1].penalidade_ativa);
    assert!(mundo
        .sinais
        .iter()
        .any(|sinal| sinal.as_str() == "penalidade_topo:1"));
    assert_ne!(mundo.hash_estado(), hash_antes);
}

#[test]
fn penalidade_respeita_solo_equipe_e_latch() {
    let mut mundo = mundo_com_base_e_dois_jogadores();
    posicionar(&mut mundo, (0.0, 0.0));
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.posicao = (100.0, 100.0);
    }
    // Solo: nenhum extra, mesmo junto à alavanca.
    for _ in 0..3 {
        mundo.avancar_tick();
    }
    assert_eq!(guardas_extras_ativos(&mundo), 0);
    // Segundo jogador de OUTRA equipe na vizinhança: não dispara.
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.posicao = (0.5, 0.0);
        jogador.equipe = 1;
    }
    mundo.avancar_tick();
    assert_eq!(guardas_extras_ativos(&mundo), 0);
    // Mesma equipe: dispara; terceiro aliado não dobra de novo.
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.equipe = 0;
    }
    mundo.adicionar_jogador(3);
    if let Some(jogador) = mundo.jogadores.get_mut(&3) {
        jogador.posicao = (1.0, 0.0);
    }
    mundo.avancar_tick();
    assert_eq!(guardas_extras_ativos(&mundo), 4);
    // Latch: aliados saem, os extras permanecem.
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.posicao = (100.0, 100.0);
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&3) {
        jogador.posicao = (100.0, 100.0);
    }
    mundo.avancar_tick();
    assert_eq!(guardas_extras_ativos(&mundo), 4);
    assert!(mundo.desafios_alavanca[&1].penalidade_ativa);
}

#[test]
fn penalidade_desativa_quando_a_ilha_e_capturada() {
    let mut mundo = mundo_com_base_e_dois_jogadores();
    posicionar(&mut mundo, (0.0, 0.0));
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.posicao = (0.5, 0.0);
    }
    mundo.avancar_tick();
    assert_eq!(guardas_extras_ativos(&mundo), 4);

    let mut seq = 0;
    for posicao in [(0.0, 0.0), (10.0, 0.0), (20.0, 0.0)] {
        posicionar(&mut mundo, posicao);
        seq += 1;
        agendar_sinalizar_alavanca(&mut mundo, seq, seq);
        mundo.avancar_tick();
    }
    assert!(mundo.desafios_alavanca[&1].capturada);
    mundo.avancar_tick();
    assert_eq!(guardas_extras_ativos(&mundo), 0);
    assert!(!mundo.desafios_alavanca[&1].penalidade_ativa);
}

#[test]
fn penalidade_eh_por_ilha_e_revive_semente_morta() {
    // Duas ilhas de alavancas, dois pares de aliados (mesma equipe 0).
    let mut mundo = Mundo::new();
    mundo.adicionar_ilha(1);
    mundo.adicionar_ilha(2);
    for peer_id in 1..=4 {
        mundo.adicionar_jogador(peer_id);
    }
    for (indice, x) in [0.0, 10.0, 20.0].into_iter().enumerate() {
        let base = u64::try_from(indice).unwrap_or(0);
        mundo.adicionar_alavanca(base + 1, 1, (x, 0.0));
        mundo.adicionar_alavanca(base + 4, 2, (x, 50.0));
    }
    // Seed morto ocupando um id reservado: a ativação o revive cheio.
    mundo.adicionar_pnj(101, (0.0, -1.2));
    if let Some(pnj) = mundo.pnjs.get_mut(&101) {
        pnj.pv = 0;
        pnj.ativo = false;
    }
    let colocar = |mundo: &mut Mundo, peer_id: u64, posicao: (f64, f64)| {
        if let Some(jogador) = mundo.jogadores.get_mut(&peer_id) {
            jogador.posicao = posicao;
        }
    };
    colocar(&mut mundo, 1, (0.0, 0.0));
    colocar(&mut mundo, 2, (0.5, 0.0));
    colocar(&mut mundo, 3, (0.0, 50.0));
    colocar(&mut mundo, 4, (0.5, 50.0));
    mundo.avancar_tick();
    assert!(mundo.desafios_alavanca[&1].penalidade_ativa);
    assert!(mundo.desafios_alavanca[&2].penalidade_ativa);
    assert_eq!(guardas_extras_ativos(&mundo), 4);
    assert_eq!(mundo.pnjs[&101].pv, PV_PNJ);

    // Captura a ilha 1 (peer 1 nas três alavancas): extras seguem ativos
    // porque a ilha 2 mantém o latch (ids são globais).
    let mut seq = 0;
    for posicao in [(0.0, 0.0), (10.0, 0.0), (20.0, 0.0)] {
        posicionar(&mut mundo, posicao);
        seq += 1;
        agendar_sinalizar_alavanca(&mut mundo, seq, seq);
        mundo.avancar_tick();
    }
    assert!(mundo.desafios_alavanca[&1].capturada);
    mundo.avancar_tick();
    assert!(!mundo.desafios_alavanca[&1].penalidade_ativa);
    assert!(mundo.desafios_alavanca[&2].penalidade_ativa);
    assert_eq!(guardas_extras_ativos(&mundo), 4);
}

/// Monta um `Mundo` solo para a Carga de Piquete, com o Guerreiro no nível 3.
fn mundo_para_carga() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 3);
    mundo
}

/// Monta um comando `carga_piquete` com os monotônicos preenchidos.
#[must_use]
fn comando_carga(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "carga_piquete".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda carga somente após validá-la contra o estado corrente.
fn agendar_carga(mundo: &mut Mundo, peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) {
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "carga_piquete",
        seq,
        request_id,
        Some(ponto),
    )
    .is_ok());
    mundo.agendar_comando(comando_carga(peer_id, seq, request_id, ponto));
}

/// Reposiciona um jogador já inserido no mundo.
fn reposicionar_jogador_carga(mundo: &mut Mundo, peer_id: u64, ponto: (f64, f64)) {
    if let Some(jogador) = mundo.jogadores.get_mut(&peer_id) {
        jogador.posicao = ponto;
    }
}

#[test]
fn carga_desloca_conjurador_e_empurra_no_corredor() {
    let mut mundo = mundo_para_carga();
    mundo.adicionar_jogador(2);
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    reposicionar_jogador_carga(&mut mundo, 2, (3.0, 0.0));
    agendar_carga(&mut mundo, 1, 1, 1, (6.0, 0.0));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].posicao, (6.0, 0.0));
    assert_eq!(mundo.jogadores[&2].posicao, (3.0 + EMPURRAO_CARGA_M, 0.0));
    assert_eq!(mundo.jogadores[&2].lentidao_ticks, TICKS_LENTIDAO);
    assert_eq!(mundo.jogadores[&1].carga_recarga_ticks, RECARGA_CARGA_TICKS);
    assert_eq!(mundo.jogadores[&1].folego, FOLEGO_MAXIMO - CUSTO_CARGA);
    assert_eq!(mundo.jogadores[&1].seq, 1);
    assert!(mundo.sinais.iter().any(|sinal| sinal == "carga_piquete:1"));
}

#[test]
fn carga_respeita_largura_do_corredor() {
    let mut mundo = mundo_para_carga();
    mundo.adicionar_jogador(2);
    mundo.adicionar_jogador(3);
    mundo.adicionar_jogador(4);
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    reposicionar_jogador_carga(&mut mundo, 2, (3.0, 2.0));
    reposicionar_jogador_carga(&mut mundo, 3, (-2.0, 0.0));
    reposicionar_jogador_carga(&mut mundo, 4, (3.0, LARGURA_CORREDOR_CARGA_M));
    agendar_carga(&mut mundo, 1, 1, 1, (ALCANCE_CARGA_M, 0.0));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&2].posicao, (3.0, 2.0));
    assert_eq!(mundo.jogadores[&2].lentidao_ticks, 0);
    assert_eq!(mundo.jogadores[&3].posicao, (-2.0, 0.0));
    assert_eq!(mundo.jogadores[&3].lentidao_ticks, 0);
    assert_eq!(
        mundo.jogadores[&4].posicao,
        (3.0 + EMPURRAO_CARGA_M, LARGURA_CORREDOR_CARGA_M)
    );
    assert_eq!(mundo.jogadores[&4].lentidao_ticks, TICKS_LENTIDAO);
}

/// Guardas: alcance/origem/destino, Fôlego, recarga, nível, silêncio e NaN.
#[test]
fn carga_guards_e_recarga() {
    let mut mundo = mundo_para_carga();
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    assert_eq!(
        ValidacaoComandos::validar(
            &mundo,
            1,
            "carga_piquete",
            1,
            1,
            Some((ALCANCE_CARGA_M + 0.5, 0.0))
        ),
        Err(CodigoRecusa::DestinoInvalido)
    );
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "carga_piquete", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "carga_piquete", 1, 1, None),
        Err(CodigoRecusa::DestinoInvalido)
    );
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "carga_piquete", 1, 1, Some((f64::NAN, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_CARGA - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "carga_piquete", 1, 1, Some((6.0, 0.0))),
        Err(CodigoRecusa::FolegoInsuficiente)
    );

    let mut nivel_baixo = Mundo::new();
    nivel_baixo.adicionar_jogador(1);
    assert_eq!(
        ValidacaoComandos::validar(&nivel_baixo, 1, "carga_piquete", 1, 1, Some((6.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );

    let mut em_recarga = mundo_para_carga();
    reposicionar_jogador_carga(&mut em_recarga, 1, (0.0, 0.0));
    agendar_carga(&mut em_recarga, 1, 1, 1, (6.0, 0.0));
    em_recarga.avancar_tick();
    assert_eq!(
        ValidacaoComandos::validar(&em_recarga, 1, "carga_piquete", 2, 2, Some((0.0, 0.0))),
        Err(CodigoRecusa::CargaEmRecarga)
    );

    let mut silenciado = mundo_para_carga();
    reposicionar_jogador_carga(&mut silenciado, 1, (0.0, 0.0));
    if let Some(jogador) = silenciado.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 10;
    }
    silenciado.agendar_comando(comando_carga(1, 1, 1, (6.0, 0.0)));
    silenciado.avancar_tick();
    assert_eq!(silenciado.jogadores[&1].posicao, (0.0, 0.0));
    assert_eq!(silenciado.jogadores[&1].carga_recarga_ticks, 0);
}

#[test]
fn lentidao_limita_mover_e_expira() {
    let mut mundo = mundo_para_carga();
    mundo.adicionar_jogador(2);
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    reposicionar_jogador_carga(&mut mundo, 2, (3.0, 0.0));
    agendar_carga(&mut mundo, 1, 1, 1, (6.0, 0.0));
    mundo.avancar_tick();
    // Vítima em (5, 0) lenta: 0,9 m recusado (>1,0×0,85), 0,8 m aceito.
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((5.9, 0.0))),
        Err(CodigoRecusa::MovimentoForaDoLimite)
    );
    assert!(ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((5.8, 0.0))).is_ok());
    for _ in 0..TICKS_LENTIDAO {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&2].lentidao_ticks, 0);
    assert!(ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((5.9, 0.0))).is_ok());
}

#[test]
fn hash_estado_cobre_carga_piquete() {
    let mut primeiro = mundo_para_carga();
    let mut segundo = mundo_para_carga();
    for mundo in [&mut primeiro, &mut segundo] {
        mundo.adicionar_jogador(2);
        reposicionar_jogador_carga(mundo, 1, (0.0, 0.0));
        reposicionar_jogador_carga(mundo, 2, (3.0, 0.0));
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    agendar_carga(&mut primeiro, 1, 1, 1, (6.0, 0.0));
    primeiro.avancar_tick();
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    agendar_carga(&mut segundo, 1, 1, 1, (6.0, 0.0));
    segundo.avancar_tick();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.carga_recarga_ticks = 0;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.carga_recarga_ticks = RECARGA_CARGA_TICKS;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = primeiro.jogadores.get_mut(&2) {
        jogador.lentidao_ticks = 0;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
}

/// Monta um `Mundo` com o peer 1 em nível 2 (slot W desbloqueado).
fn mundo_para_ferramentas() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 2);
    mundo
}

/// Monta um comando `ferramentas_agricolas` (sem destino) com os monotônicos.
#[must_use]
fn comando_ferramentas(peer_id: u64, seq: i64, request_id: i64) -> Comando {
    Comando {
        peer_id,
        acao: "ferramentas_agricolas".to_string(),
        seq,
        request_id,
        destino: None,
    }
}

/// Agenda a troca somente após validá-la contra o estado corrente.
fn agendar_ferramentas(mundo: &mut Mundo, peer_id: u64, seq: i64, request_id: i64) {
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "ferramentas_agricolas",
        seq,
        request_id,
        None
    )
    .is_ok());
    mundo.agendar_comando(comando_ferramentas(peer_id, seq, request_id));
}

#[test]
fn ferramentas_alterna_posturas_com_custo_recarga_e_sinal() {
    let mut mundo = mundo_para_ferramentas();
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    assert_eq!(mundo.jogadores[&1].postura, None);
    agendar_ferramentas(&mut mundo, 1, 1, 1);
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].postura, Some(PosturaAgricola::Enxada));
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_FERRAMENTAS_FOLEGO
    );
    assert_eq!(
        mundo.jogadores[&1].ferramentas_recarga_ticks,
        RECARGA_FERRAMENTAS_TICKS
    );
    assert!(mundo
        .sinais
        .iter()
        .any(|sinal| sinal == "ferramentas_agricolas:1:enxada"));
    // Decay exato de 1/tick (um decréscimo duplo falharia aqui).
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].ferramentas_recarga_ticks,
        RECARGA_FERRAMENTAS_TICKS - 1
    );
    for _ in 0..RECARGA_FERRAMENTAS_TICKS - 1 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].ferramentas_recarga_ticks, 0);
    agendar_ferramentas(&mut mundo, 1, 2, 2);
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].postura,
        Some(PosturaAgricola::Familiaridade)
    );
    assert!(mundo
        .sinais
        .iter()
        .any(|sinal| sinal == "ferramentas_agricolas:1:familiaridade"));
}

/// Guardas: nível 2, Fôlego, recarga; sem destino; silêncio não bloqueia.
#[test]
fn ferramentas_guards_e_recusa() {
    assert!(!acao_exige_destino("ferramentas_agricolas"));

    let mut nivel_baixo = Mundo::new();
    nivel_baixo.adicionar_jogador(1);
    assert_eq!(
        ValidacaoComandos::validar(&nivel_baixo, 1, "ferramentas_agricolas", 1, 1, None),
        Err(CodigoRecusa::AcaoBloqueada)
    );

    let mut sem_folego = mundo_para_ferramentas();
    if let Some(jogador) = sem_folego.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_FERRAMENTAS_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&sem_folego, 1, "ferramentas_agricolas", 1, 1, None),
        Err(CodigoRecusa::FolegoInsuficiente)
    );

    let mut em_recarga = mundo_para_ferramentas();
    agendar_ferramentas(&mut em_recarga, 1, 1, 1);
    em_recarga.avancar_tick();
    assert_eq!(
        ValidacaoComandos::validar(&em_recarga, 1, "ferramentas_agricolas", 2, 2, None),
        Err(CodigoRecusa::FerramentasEmRecarga)
    );
    // Comando recusado pela recarga não alterna a postura no núcleo.
    em_recarga.agendar_comando(comando_ferramentas(1, 2, 2));
    em_recarga.avancar_tick();
    assert_eq!(
        em_recarga.jogadores[&1].postura,
        Some(PosturaAgricola::Enxada)
    );

    // Silenciado ainda troca (adaptação declarada: troca física).
    let mut silenciado = mundo_para_ferramentas();
    if let Some(jogador) = silenciado.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 10;
    }
    silenciado.agendar_comando(comando_ferramentas(1, 1, 1));
    silenciado.avancar_tick();
    assert_eq!(
        silenciado.jogadores[&1].postura,
        Some(PosturaAgricola::Enxada)
    );
}

#[test]
fn enxada_lentidao_em_jogador_via_atacar_forte() {
    let mut mundo = mundo_para_ferramentas();
    mundo.adicionar_jogador(2);
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    reposicionar_jogador_carga(&mut mundo, 2, (1.0, 0.0));
    agendar_ferramentas(&mut mundo, 1, 1, 1);
    mundo.avancar_tick();
    mundo.agendar_comando(Comando {
        peer_id: 1,
        acao: "atacar_forte".to_string(),
        seq: 2,
        request_id: 2,
        destino: Some((1.0, 0.0)),
    });
    mundo.avancar_tick();
    concluir_ataque_forte(&mut mundo);
    assert!(mundo.jogadores[&2].vida < VIDA_MAXIMA);
    assert_eq!(mundo.jogadores[&2].lentidao_ticks, TICKS_LENTIDAO_ENXADA);
    // Vítima lenta: 0,9 m recusado (>1,0×0,85), como na lentidão da Carga.
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 2, "mover", 9, 9, Some((1.9, 0.0))),
        Err(CodigoRecusa::MovimentoForaDoLimite)
    );

    // Controle: sem a postura Enxada, o mesmo ataque não inflige lentidão.
    let mut controle = mundo_para_ferramentas();
    controle.adicionar_jogador(2);
    reposicionar_jogador_carga(&mut controle, 1, (0.0, 0.0));
    reposicionar_jogador_carga(&mut controle, 2, (1.0, 0.0));
    controle.agendar_comando(Comando {
        peer_id: 1,
        acao: "atacar_forte".to_string(),
        seq: 1,
        request_id: 1,
        destino: Some((1.0, 0.0)),
    });
    controle.avancar_tick();
    concluir_ataque_forte(&mut controle);
    assert!(controle.jogadores[&2].vida < VIDA_MAXIMA);
    assert_eq!(controle.jogadores[&2].lentidao_ticks, 0);
}

#[test]
fn enxada_lentidao_em_pnj_e_cadencia() {
    let ponto_pnj = (1.5, 0.0);

    let mut mundo = mundo_para_ferramentas();
    mundo.adicionar_pnj(1, ponto_pnj);
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    agendar_ferramentas(&mut mundo, 1, 1, 1);
    mundo.avancar_tick();
    mundo.agendar_comando(comando_ataque_pnj(1, 2, 2, ponto_pnj));
    mundo.avancar_tick();
    assert_eq!(mundo.pnjs[&1].pv, PV_PNJ - DANO_ATAQUE);
    assert!(mundo.pnjs[&1].lentidao_ticks > 0);
    let antes = mundo.pnjs[&1].ataque_ticks;
    for _ in 0..10 {
        mundo.avancar_tick();
    }
    // Lento: cadência avança 4 em cada 5 ticks (8 em 10).
    assert_eq!(mundo.pnjs[&1].ataque_ticks - antes, 8);
    // Decay de 1/tick: após a lentidão expirar (60 ticks), a cadência volta a
    // avançar todo tick.
    for _ in 0..TICKS_LENTIDAO_ENXADA {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.pnjs[&1].lentidao_ticks, 0);
    let antes_cheio = mundo.pnjs[&1].ataque_ticks;
    for _ in 0..10 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.pnjs[&1].ataque_ticks - antes_cheio, 10);

    // Controle: sem Enxada, a cadência avança todo tick (10 em 10).
    let mut controle = mundo_para_ferramentas();
    controle.adicionar_pnj(1, ponto_pnj);
    reposicionar_jogador_carga(&mut controle, 1, (0.0, 0.0));
    controle.agendar_comando(comando_ataque_pnj(1, 1, 1, ponto_pnj));
    controle.avancar_tick();
    let antes_controle = controle.pnjs[&1].ataque_ticks;
    for _ in 0..10 {
        controle.avancar_tick();
    }
    assert_eq!(controle.pnjs[&1].ataque_ticks - antes_controle, 10);
}

#[test]
fn familiaridade_movimento_no_delta_e_resistencia() {
    let (px, py) = POSICAO_PONTO_COLETA;
    let mut mundo = mundo_para_ferramentas();
    mundo.adicionar_ponto_coleta(1, POSICAO_PONTO_COLETA);
    reposicionar_jogador_carga(&mut mundo, 1, POSICAO_PONTO_COLETA);
    agendar_ferramentas(&mut mundo, 1, 1, 1);
    mundo.avancar_tick();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.ferramentas_recarga_ticks = 0;
    }
    agendar_ferramentas(&mut mundo, 1, 2, 2);
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].postura,
        Some(PosturaAgricola::Familiaridade)
    );

    // Âncoras independentes dos valores sob teste (o destino usa as próprias
    // constantes abaixo, então elas precisam de prova separada).
    assert!((FATOR_MOVIMENTO_FAMILIARIDADE - 1.25).abs() < f64::EPSILON);
    assert!((FATOR_LENTIDAO_FAMILIARIDADE - 0.865).abs() < 1e-12);
    assert!((ALCANCE_DELTA_M - 15.0).abs() < f64::EPSILON);

    // No Delta: limite ×1,25 sem lentidão.
    let destino_rapido = (px + FATOR_MOVIMENTO_FAMILIARIDADE, py);
    assert!(ValidacaoComandos::validar(&mundo, 1, "mover", 9, 9, Some(destino_rapido)).is_ok());
    assert_eq!(
        ValidacaoComandos::validar(
            &mundo,
            1,
            "mover",
            9,
            9,
            Some((destino_rapido.0 + 0.01, py))
        ),
        Err(CodigoRecusa::MovimentoForaDoLimite)
    );
    // Sob lentidão no Delta: fator 0,865 (o limite cheio passa; 0,90 m recusa).
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.lentidao_ticks = TICKS_LENTIDAO_ENXADA;
    }
    // Margem de 0,005 abaixo do fator: 0,865 não é exato em binário e a
    // soma com `px` flutua um ULP acima do limite; 0,860 ainda prova >0,85.
    let destino_resistido = (px + FATOR_LENTIDAO_FAMILIARIDADE - 0.005, py);
    assert!(ValidacaoComandos::validar(&mundo, 1, "mover", 9, 9, Some(destino_resistido)).is_ok());
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "mover", 9, 9, Some((px + 0.90, py))),
        Err(CodigoRecusa::MovimentoForaDoLimite)
    );

    // Fronteira do Delta: a exatamente ALCANCE_DELTA_M do ponto ainda é Delta;
    // um passo além, o bônus some mesmo com a postura ativa.
    reposicionar_jogador_carga(&mut mundo, 1, (px + ALCANCE_DELTA_M, py));
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.lentidao_ticks = 0;
    }
    assert!(ValidacaoComandos::validar(
        &mundo,
        1,
        "mover",
        9,
        9,
        Some((px + ALCANCE_DELTA_M + FATOR_MOVIMENTO_FAMILIARIDADE, py))
    )
    .is_ok());
    reposicionar_jogador_carga(&mut mundo, 1, (px + ALCANCE_DELTA_M + 0.1, py));
    assert_eq!(
        ValidacaoComandos::validar(
            &mundo,
            1,
            "mover",
            9,
            9,
            Some((
                px + ALCANCE_DELTA_M + 0.1 + FATOR_MOVIMENTO_FAMILIARIDADE,
                py
            ))
        ),
        Err(CodigoRecusa::MovimentoForaDoLimite)
    );
}

#[test]
fn hash_estado_cobre_ferramentas_e_lentidao_pnj() {
    let mut primeiro = mundo_para_ferramentas();
    let mut segundo = mundo_para_ferramentas();
    for mundo in [&mut primeiro, &mut segundo] {
        mundo.adicionar_pnj(1, (1.5, 0.0));
        reposicionar_jogador_carga(mundo, 1, (0.0, 0.0));
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    agendar_ferramentas(&mut primeiro, 1, 1, 1);
    primeiro.avancar_tick();
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    agendar_ferramentas(&mut segundo, 1, 1, 1);
    segundo.avancar_tick();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.postura = None;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.postura = Some(PosturaAgricola::Enxada);
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.ferramentas_recarga_ticks = 77;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.ferramentas_recarga_ticks = RECARGA_FERRAMENTAS_TICKS;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(pnj) = segundo.pnjs.get_mut(&1) {
        pnj.lentidao_ticks = 30;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
}

/// Monta um `Mundo` com os peers 1–3 em nível 6, 15 Materiais e um Nó em (5, 0).
fn mundo_para_linha_defesa() -> Mundo {
    let mut mundo = Mundo::new();
    for peer in 1..=3 {
        mundo.adicionar_jogador(peer);
        garantir_nivel(&mut mundo, peer, 6);
        if let Some(jogador) = mundo.jogadores.get_mut(&peer) {
            jogador.materiais = CUSTO_LINHA_DEFESA_MATERIAIS;
        }
    }
    mundo.adicionar_no(1, (5.0, 0.0));
    mundo
}

/// Monta um comando `linha_defesa` com os monotônicos preenchidos.
#[must_use]
fn comando_linha(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "linha_defesa".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda a linha somente após validá-la contra o estado corrente.
fn agendar_linha(mundo: &mut Mundo, peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) {
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "linha_defesa",
        seq,
        request_id,
        Some(ponto)
    )
    .is_ok());
    mundo.agendar_comando(comando_linha(peer_id, seq, request_id, ponto));
}

#[test]
fn linha_defesa_cria_interdita_expira_e_entra_no_hash() {
    let mut mundo = mundo_para_linha_defesa();
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    let hash_antes = mundo.hash_estado();
    agendar_linha(&mut mundo, 1, 1, 1, (0.0, 8.0));
    mundo.avancar_tick();
    assert_eq!(mundo.linhas_defesa.len(), 1);
    let Some(linha) = mundo.linhas_defesa.values().next() else {
        panic!("linha criada")
    };
    assert_eq!(linha.inicio, (0.0, 0.0));
    assert_eq!(linha.fim, (0.0, 8.0));
    // A criação ocorre em `fase_skills`, depois do decay do tick: 240 cheios.
    assert_eq!(linha.ticks_restantes, TICKS_DURACAO_LINHA_DEFESA);
    assert!(mundo
        .sinais
        .iter()
        .any(|sinal| sinal.starts_with("linha_defesa:1:")));
    assert_ne!(mundo.hash_estado(), hash_antes);
    // Isola o hash das linhas ativas e da recarga (restauração exata):
    let hash_linha = mundo.hash_estado();
    if let Some(linha) = mundo.linhas_defesa.values_mut().next() {
        linha.ticks_restantes -= 1;
    }
    assert_ne!(mundo.hash_estado(), hash_linha);
    if let Some(linha) = mundo.linhas_defesa.values_mut().next() {
        linha.ticks_restantes += 1;
    }
    assert_eq!(mundo.hash_estado(), hash_linha);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.linha_defesa_recarga_ticks -= 1;
    }
    assert_ne!(mundo.hash_estado(), hash_linha);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.linha_defesa_recarga_ticks += 1;
    }
    assert_eq!(mundo.hash_estado(), hash_linha);
    // Interdita a travessia leste→oeste pela linha em x=0 (y entre 0 e 8):
    // 1 m exato, dentro do limite, mas cruzando.
    reposicionar_jogador_carga(&mut mundo, 2, (0.5, 4.0));
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((-0.5, 4.0))),
        Err(CodigoRecusa::CaminhoBloqueado)
    );
    // Sem cruzar a linha (mesmo lado), aceito como hoje.
    reposicionar_jogador_carga(&mut mundo, 2, (1.0, 4.0));
    assert!(ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((2.0, 4.0))).is_ok());
    // Expira após a duração e libera a passagem.
    for _ in 0..TICKS_DURACAO_LINHA_DEFESA {
        mundo.avancar_tick();
    }
    assert!(mundo.linhas_defesa.is_empty());
    reposicionar_jogador_carga(&mut mundo, 2, (1.0, 4.0));
    assert!(ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((0.5, 4.0))).is_ok());
}

#[test]
fn linha_defesa_resistencia_so_do_lado_equipe_e_raio() {
    let mut mundo = mundo_para_linha_defesa();
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    // Equipes: peer 1 e 2 na equipe 0; peer 3 na equipe 1.
    if let Some(jogador) = mundo.jogadores.get_mut(&3) {
        jogador.equipe = 1;
    }
    agendar_linha(&mut mundo, 1, 1, 1, (0.0, 8.0));
    mundo.avancar_tick();
    // Lado protegido = direita do vetor (0,0)→(0,8): x > 0 (produto vetorial negativo).
    reposicionar_jogador_carga(&mut mundo, 2, (4.0, 4.0));
    let _ = mundo.aplicar_dano_a_jogador(2, 100);
    assert_eq!(mundo.jogadores[&2].vida, VIDA_MAXIMA - 80);
    // Fora do lado protegido (x < 0): dano integral.
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.vida = VIDA_MAXIMA;
        jogador.posicao = (-4.0, 4.0);
    }
    let _ = mundo.aplicar_dano_a_jogador(2, 100);
    assert_eq!(mundo.jogadores[&2].vida, VIDA_MAXIMA - 100);
    // Outra equipe no lado protegido: dano integral.
    if let Some(jogador) = mundo.jogadores.get_mut(&3) {
        jogador.posicao = (4.0, 4.0);
    }
    let _ = mundo.aplicar_dano_a_jogador(3, 100);
    assert_eq!(mundo.jogadores[&3].vida, VIDA_MAXIMA - 100);
    // Aliado no lado protegido mas longe do segmento (>8 m): integral.
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.vida = VIDA_MAXIMA;
        jogador.posicao = (20.0, 4.0);
    }
    let _ = mundo.aplicar_dano_a_jogador(2, 100);
    assert_eq!(mundo.jogadores[&2].vida, VIDA_MAXIMA - 100);
}

/// Guardas: destino/alcance/zero, Fôlego, Materiais, recarga e nível.
#[test]
fn linha_defesa_guards_e_recarga() {
    let mut mundo = mundo_para_linha_defesa();
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "linha_defesa", 1, 1, None),
        Err(CodigoRecusa::DestinoInvalido)
    );
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "linha_defesa", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
    assert_eq!(
        ValidacaoComandos::validar(
            &mundo,
            1,
            "linha_defesa",
            1,
            1,
            Some((ALCANCE_LINHA_DEFESA_M + 1.0, 0.0))
        ),
        Err(CodigoRecusa::DestinoInvalido)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_LINHA_DEFESA_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "linha_defesa", 1, 1, Some((0.0, 8.0))),
        Err(CodigoRecusa::FolegoInsuficiente)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
        jogador.materiais = CUSTO_LINHA_DEFESA_MATERIAIS - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "linha_defesa", 1, 1, Some((0.0, 8.0))),
        Err(CodigoRecusa::SaldoInsuficiente)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.materiais = CUSTO_LINHA_DEFESA_MATERIAIS;
    }
    agendar_linha(&mut mundo, 1, 1, 1, (0.0, 8.0));
    mundo.avancar_tick();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
        jogador.materiais = CUSTO_LINHA_DEFESA_MATERIAIS;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "linha_defesa", 2, 2, Some((8.0, 0.0))),
        Err(CodigoRecusa::LinhaDefesaEmRecarga)
    );

    let mut nivel_baixo = Mundo::new();
    nivel_baixo.adicionar_jogador(1);
    assert_eq!(
        ValidacaoComandos::validar(&nivel_baixo, 1, "linha_defesa", 1, 1, Some((0.0, 2.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
}

#[test]
fn segmentos_se_cruzam_cobre_bordas() {
    use insurgencia_sim::segmentos_se_cruzam;
    // Cruzamento próprio.
    assert!(segmentos_se_cruzam(
        (0.0, 0.0),
        (2.0, 2.0),
        (0.0, 2.0),
        (2.0, 0.0)
    ));
    // Cruzamento em X de duas diagonais.
    assert!(segmentos_se_cruzam(
        (0.0, 0.0),
        (1.0, 1.0),
        (1.0, 0.0),
        (0.0, 1.0)
    ));
    // Paralelos sem cruzamento.
    assert!(!segmentos_se_cruzam(
        (0.0, 0.0),
        (2.0, 0.0),
        (0.0, 1.0),
        (2.0, 1.0)
    ));
    // Colineares/seguidos sem cruzamento próprio.
    assert!(!segmentos_se_cruzam(
        (0.0, 0.0),
        (1.0, 0.0),
        (2.0, 0.0),
        (3.0, 0.0)
    ));
    // Completamente afastados.
    assert!(!segmentos_se_cruzam(
        (0.0, 0.0),
        (1.0, 0.0),
        (5.0, 5.0),
        (6.0, 6.0)
    ));
    // Atravessar de um lado ao outro cruza.
    assert!(segmentos_se_cruzam(
        (-1.0, 0.5),
        (1.0, 0.5),
        (0.0, 0.0),
        (0.0, 1.0)
    ));
    // Terminar exatamente SOBRE a linha não conta como interseção própria
    // (decisão: o conjurador parte sobre ela; senão congelaria no extremo).
    assert!(!segmentos_se_cruzam(
        (0.5, 0.5),
        (0.0, 0.5),
        (0.0, 0.0),
        (0.0, 1.0)
    ));
    // Partir de cima da linha também não.
    assert!(!segmentos_se_cruzam(
        (0.0, 0.5),
        (0.5, 0.5),
        (0.0, 0.0),
        (0.0, 1.0)
    ));
}

/// Monta um `Mundo` com o peer 1 em nível 6 e um Nó em (3, 0).
fn mundo_para_sabotagem() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 6);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.materiais = CUSTO_SABOTAGEM_MATERIAIS;
    }
    mundo.adicionar_no(1, (3.0, 0.0));
    mundo
}

/// Monta um comando `sabotagem_estrutural` com os monotônicos preenchidos.
#[must_use]
fn comando_sabotagem(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "sabotagem_estrutural".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda a sabotagem somente após validá-la contra o estado corrente.
fn agendar_sabotagem(
    mundo: &mut Mundo,
    peer_id: u64,
    seq: i64,
    request_id: i64,
    ponto: (f64, f64),
) {
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "sabotagem_estrutural",
        seq,
        request_id,
        Some(ponto)
    )
    .is_ok());
    mundo.agendar_comando(comando_sabotagem(peer_id, seq, request_id, ponto));
}

#[test]
fn sabotagem_canaliza_e_aplica_dano_inoperancia_e_sinal() {
    let mut mundo = mundo_para_sabotagem();
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.materiais = CUSTO_SABOTAGEM_MATERIAIS;
    }
    let resistencia_antes = mundo.resistencia_ideologica;
    agendar_sabotagem(&mut mundo, 1, 1, 1, (3.0, 0.0));
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_SABOTAGEM_FOLEGO
    );
    assert_eq!(
        mundo.jogadores[&1].sabotagem_recarga_ticks,
        RECARGA_SABOTAGEM_TICKS
    );
    assert_eq!(mundo.jogadores[&1].sabotagem_no_alvo, Some(1));
    assert_eq!(mundo.jogadores[&1].materiais, CUSTO_SABOTAGEM_MATERIAIS);
    // 119 ticks: canalização incompleta, nada aplicado.
    for _ in 0..TICKS_SABOTAGEM - 1 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].sabotagem_ticks, TICKS_SABOTAGEM - 1);
    assert_eq!(mundo.nos[&1].inativo_ticks, 0);
    assert_eq!(mundo.jogadores[&1].materiais, CUSTO_SABOTAGEM_MATERIAIS);
    // 120º tick: completion.
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].sabotagem_no_alvo, None);
    assert_eq!(mundo.jogadores[&1].sabotagem_ticks, 0);
    assert_eq!(mundo.jogadores[&1].materiais, 0);
    assert_eq!(mundo.nos[&1].inativo_ticks, TICKS_INOPERANCIA_SABOTAGEM);
    assert_eq!(
        mundo.resistencia_ideologica,
        resistencia_antes - DANO_MAXIMO_NOS
    );
    assert!(mundo
        .sinais
        .iter()
        .any(|sinal| sinal == "sabotagem_estrutural:1:1"));
}

#[test]
fn sabotagem_cancela_por_mover_dano_silencio_e_alvo_convertido() {
    // mover (Materiais intactos no cancelamento)
    let mut mundo = mundo_para_sabotagem();
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    agendar_sabotagem(&mut mundo, 1, 1, 1, (3.0, 0.0));
    mundo.avancar_tick();
    mundo.agendar_comando(comando_mover(1, 2, 2, (1.0, 0.0)));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].sabotagem_no_alvo, None);
    assert_eq!(mundo.jogadores[&1].sabotagem_ticks, 0);
    assert_eq!(mundo.jogadores[&1].materiais, CUSTO_SABOTAGEM_MATERIAIS);

    // dano
    let mut mundo = mundo_para_sabotagem();
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    agendar_sabotagem(&mut mundo, 1, 1, 1, (3.0, 0.0));
    mundo.avancar_tick();
    let _ = mundo.aplicar_dano_a_jogador(1, 5);
    assert_eq!(mundo.jogadores[&1].sabotagem_no_alvo, None);

    // silêncio
    let mut mundo = mundo_para_sabotagem();
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    agendar_sabotagem(&mut mundo, 1, 1, 1, (3.0, 0.0));
    mundo.avancar_tick();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 5;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].sabotagem_no_alvo, None);

    // alvo convertido
    let mut mundo = mundo_para_sabotagem();
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    agendar_sabotagem(&mut mundo, 1, 1, 1, (3.0, 0.0));
    mundo.avancar_tick();
    if let Some(no) = mundo.nos.get_mut(&1) {
        no.convertido = true;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].sabotagem_no_alvo, None);

    // morte
    let mut mundo = mundo_para_sabotagem();
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    agendar_sabotagem(&mut mundo, 1, 1, 1, (3.0, 0.0));
    mundo.avancar_tick();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.vida = 0;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].sabotagem_no_alvo, None);
    assert_eq!(mundo.jogadores[&1].materiais, CUSTO_SABOTAGEM_MATERIAIS);

    // saída de alcance
    let mut mundo = mundo_para_sabotagem();
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    agendar_sabotagem(&mut mundo, 1, 1, 1, (3.0, 0.0));
    mundo.avancar_tick();
    reposicionar_jogador_carga(&mut mundo, 1, (3.0 + ALCANCE_SABOTAGEM_M + 1.0, 0.0));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].sabotagem_no_alvo, None);

    // Materiais gastos durante a canalização: cancela no completion, sem efeito
    let mut mundo = mundo_para_sabotagem();
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    agendar_sabotagem(&mut mundo, 1, 1, 1, (3.0, 0.0));
    mundo.avancar_tick();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.materiais = 0;
    }
    let resistencia_antes = mundo.resistencia_ideologica;
    for _ in 0..TICKS_SABOTAGEM {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].sabotagem_no_alvo, None);
    assert_eq!(mundo.nos[&1].inativo_ticks, 0);
    assert_eq!(mundo.resistencia_ideologica, resistencia_antes);
    assert!(!mundo
        .sinais
        .iter()
        .any(|sinal| sinal == "sabotagem_estrutural:1:1"));
}

/// Guardas: alvo/alcance, Fôlego, Materiais, recarga, nível e silêncio.
#[test]
fn sabotagem_guards_e_recarga() {
    let mut mundo = mundo_para_sabotagem();
    reposicionar_jogador_carga(&mut mundo, 1, (0.0, 0.0));
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "sabotagem_estrutural", 1, 1, None),
        Err(CodigoRecusa::DestinoInvalido)
    );
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "sabotagem_estrutural", 1, 1, Some((9.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
    // Nó a 6 m: fora do alcance de 5 m.
    mundo.adicionar_no(2, (6.0, 0.0));
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "sabotagem_estrutural", 1, 1, Some((6.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.materiais = CUSTO_SABOTAGEM_MATERIAIS;
        jogador.folego = CUSTO_SABOTAGEM_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "sabotagem_estrutural", 1, 1, Some((3.0, 0.0))),
        Err(CodigoRecusa::FolegoInsuficiente)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_SABOTAGEM_FOLEGO;
        jogador.materiais = CUSTO_SABOTAGEM_MATERIAIS - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "sabotagem_estrutural", 1, 1, Some((3.0, 0.0))),
        Err(CodigoRecusa::SaldoInsuficiente)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.materiais = CUSTO_SABOTAGEM_MATERIAIS;
    }
    agendar_sabotagem(&mut mundo, 1, 1, 1, (3.0, 0.0));
    mundo.avancar_tick();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
        jogador.materiais = CUSTO_SABOTAGEM_MATERIAIS;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "sabotagem_estrutural", 2, 2, Some((3.0, 0.0))),
        Err(CodigoRecusa::SabotagemEmRecarga)
    );

    let mut nivel_baixo = Mundo::new();
    nivel_baixo.adicionar_jogador(1);
    nivel_baixo.adicionar_no(1, (3.0, 0.0));
    assert_eq!(
        ValidacaoComandos::validar(
            &nivel_baixo,
            1,
            "sabotagem_estrutural",
            1,
            1,
            Some((3.0, 0.0))
        ),
        Err(CodigoRecusa::AcaoBloqueada)
    );

    // Silenciado: o núcleo não inicia (bloqueada por silêncio).
    let mut silenciado = mundo_para_sabotagem();
    reposicionar_jogador_carga(&mut silenciado, 1, (0.0, 0.0));
    if let Some(jogador) = silenciado.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 10;
        jogador.materiais = CUSTO_SABOTAGEM_MATERIAIS;
    }
    silenciado.agendar_comando(comando_sabotagem(1, 1, 1, (3.0, 0.0)));
    silenciado.avancar_tick();
    assert_eq!(silenciado.jogadores[&1].sabotagem_no_alvo, None);
    assert_eq!(silenciado.jogadores[&1].sabotagem_recarga_ticks, 0);
}

#[test]
fn hash_estado_cobre_sabotagem() {
    let mut primeiro = mundo_para_sabotagem();
    let mut segundo = mundo_para_sabotagem();
    for mundo in [&mut primeiro, &mut segundo] {
        reposicionar_jogador_carga(mundo, 1, (0.0, 0.0));
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    agendar_sabotagem(&mut primeiro, 1, 1, 1, (3.0, 0.0));
    primeiro.avancar_tick();
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    agendar_sabotagem(&mut segundo, 1, 1, 1, (3.0, 0.0));
    segundo.avancar_tick();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.sabotagem_ticks = 7;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.sabotagem_ticks = 0;
        jogador.sabotagem_no_alvo = None;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.sabotagem_no_alvo = Some(1);
        jogador.sabotagem_recarga_ticks = 0;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
}

/// Monta um `Mundo` com os peers 1–3 (nível 1) e um Súdito em (3, 0).
fn mundo_para_discurso() -> Mundo {
    let mut mundo = Mundo::new();
    for peer in 1..=3 {
        mundo.adicionar_jogador(peer);
        if let Some(jogador) = mundo.jogadores.get_mut(&peer) {
            jogador.posicao = (0.0, 0.0);
        }
    }
    // Peer 2 é aliado da equipe 0; peer 3 é da equipe 1.
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.posicao = (5.0, 0.0);
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&3) {
        jogador.posicao = (5.0, 0.0);
        jogador.equipe = 1;
    }
    mundo.adicionar_sudito(1, (3.0, 0.0));
    mundo
}

/// Monta um comando `discurso_inspirador` (sem destino) com os monotônicos.
#[must_use]
fn comando_discurso(peer_id: u64, seq: i64, request_id: i64) -> Comando {
    Comando {
        peer_id,
        acao: "discurso_inspirador".to_string(),
        seq,
        request_id,
        destino: None,
    }
}

#[test]
fn discurso_concede_moral_a_aliados_em_alcance_e_a_suditos() {
    let mut mundo = mundo_para_discurso();
    assert!(!acao_exige_destino("discurso_inspirador"));
    assert!(ValidacaoComandos::validar(&mundo, 1, "discurso_inspirador", 1, 1, None).is_ok());
    mundo.agendar_comando(comando_discurso(1, 1, 1));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].moral_ticks, TICKS_MORAL);
    assert_eq!(mundo.jogadores[&2].moral_ticks, TICKS_MORAL);
    // Outra equipe não recebe moral.
    assert_eq!(mundo.jogadores[&3].moral_ticks, 0);
    // Súdito em alcance recebe moral.
    assert_eq!(mundo.suditos[&1].moral_ticks, TICKS_MORAL);
    assert_eq!(
        mundo.jogadores[&1].discurso_recarga_ticks,
        RECARGA_DISCURSO_TICKS
    );
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_DISCURSO_FOLEGO
    );
    assert!(mundo
        .sinais
        .iter()
        .any(|sinal| sinal == "discurso_inspirador:1"));
    // Fronteira de 8 m é inclusiva.
    let mut borda = mundo_para_discurso();
    if let Some(jogador) = borda.jogadores.get_mut(&2) {
        jogador.posicao = (ALCANCE_DISCURSO_M, 0.0);
    }
    borda.agendar_comando(comando_discurso(1, 1, 1));
    borda.avancar_tick();
    assert_eq!(borda.jogadores[&2].moral_ticks, TICKS_MORAL);
    // Reaplicação atribui, não acumula.
    if let Some(jogador) = borda.jogadores.get_mut(&1) {
        jogador.discurso_recarga_ticks = 0;
        jogador.folego = FOLEGO_MAXIMO;
    }
    borda.avancar_tick();
    borda.agendar_comando(comando_discurso(1, 2, 2));
    borda.avancar_tick();
    assert_eq!(borda.jogadores[&2].moral_ticks, TICKS_MORAL);
    // Fora de alcance não recebe moral.
    let mut longe = mundo_para_discurso();
    if let Some(jogador) = longe.jogadores.get_mut(&2) {
        jogador.posicao = (ALCANCE_DISCURSO_M + 1.0, 0.0);
    }
    longe.agendar_comando(comando_discurso(1, 1, 1));
    longe.avancar_tick();
    assert_eq!(longe.jogadores[&2].moral_ticks, 0);
}

#[test]
fn discurso_moral_amplia_mover_e_expira() {
    let mut mundo = mundo_para_discurso();
    mundo.agendar_comando(comando_discurso(1, 1, 1));
    mundo.avancar_tick();
    // Aliado em (5,0) com moral: 1,2 m aceito, 1,21 recusado.
    assert!(ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((6.19, 0.0))).is_ok());
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((6.21, 0.0))),
        Err(CodigoRecusa::MovimentoForaDoLimite)
    );
    // Sob lentidão o moral compõe (0,85 × 1,2 = 1,02).
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.lentidao_ticks = TICKS_LENTIDAO;
    }
    assert!(ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((6.01, 0.0))).is_ok());
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((6.03, 0.0))),
        Err(CodigoRecusa::MovimentoForaDoLimite)
    );
    // Familiaridade × moral compõem (1,25 × 1,2 = 1,5).
    let mut delta = mundo_para_discurso();
    delta.adicionar_ponto_coleta(1, (0.0, 0.0));
    if let Some(jogador) = delta.jogadores.get_mut(&2) {
        jogador.postura = Some(insurgencia_sim::PosturaAgricola::Familiaridade);
        jogador.posicao = (0.0, 0.0);
    }
    delta.agendar_comando(comando_discurso(1, 1, 1));
    delta.avancar_tick();
    assert!(ValidacaoComandos::validar(&delta, 2, "mover", 1, 1, Some((1.49, 0.0))).is_ok());
    assert_eq!(
        ValidacaoComandos::validar(&delta, 2, "mover", 1, 1, Some((1.51, 0.0))),
        Err(CodigoRecusa::MovimentoForaDoLimite)
    );
    // Expira após TICKS_MORAL: volta ao limite cheio de 1 m.
    for _ in 0..TICKS_MORAL {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&2].moral_ticks, 0);
    assert!(ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((6.0, 0.0))).is_ok());
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((6.02, 0.0))),
        Err(CodigoRecusa::MovimentoForaDoLimite)
    );
}

#[test]
fn discurso_sudito_sob_moral_panfleta_e_converte_no_limiar() {
    let mut mundo = mundo_para_discurso();
    mundo.agendar_comando(comando_discurso(1, 1, 1));
    mundo.avancar_tick();
    let moral = mundo.suditos[&1].moral_ticks;
    assert!(moral > 0);
    for _ in 0..10 {
        mundo.avancar_tick();
    }
    // 10 ticks de moral acelerado (o cast foi no tick anterior).
    assert!(mundo.suditos[&1].propaganda_ticks >= 10);
    // Continua até o limiar existente de conversão.
    for _ in 0..TICKS_MORAL {
        mundo.avancar_tick();
    }
    assert!(mundo.suditos[&1].convertido);
    // Súdito fora do alcance não panfleta.
    let mut longe = mundo_para_discurso();
    if let Some(sudito) = longe.suditos.get_mut(&1) {
        sudito.posicao = (ALCANCE_DISCURSO_M + 1.0, 0.0);
    }
    longe.agendar_comando(comando_discurso(1, 1, 1));
    longe.avancar_tick();
    for _ in 0..10 {
        longe.avancar_tick();
    }
    assert_eq!(longe.suditos[&1].propaganda_ticks, 0);
    assert_eq!(longe.suditos[&1].moral_ticks, 0);
}

/// Guardas: Fôlego, recarga, silêncio; sem destino.
#[test]
fn discurso_guards_e_recarga() {
    let mut mundo = mundo_para_discurso();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_DISCURSO_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "discurso_inspirador", 1, 1, None),
        Err(CodigoRecusa::FolegoInsuficiente)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
    }
    mundo.agendar_comando(comando_discurso(1, 1, 1));
    mundo.avancar_tick();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "discurso_inspirador", 2, 2, None),
        Err(CodigoRecusa::DiscursoEmRecarga)
    );
    // Silenciado: o núcleo não aplica.
    let mut silenciado = mundo_para_discurso();
    if let Some(jogador) = silenciado.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 10;
    }
    silenciado.agendar_comando(comando_discurso(1, 1, 1));
    silenciado.avancar_tick();
    assert_eq!(silenciado.jogadores[&1].discurso_recarga_ticks, 0);
    assert_eq!(silenciado.jogadores[&1].moral_ticks, 0);
}

#[test]
fn hash_estado_cobre_discurso() {
    let mut primeiro = mundo_para_discurso();
    let mut segundo = mundo_para_discurso();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    primeiro.agendar_comando(comando_discurso(1, 1, 1));
    primeiro.avancar_tick();
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    segundo.agendar_comando(comando_discurso(1, 1, 1));
    segundo.avancar_tick();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.moral_ticks -= 1;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.moral_ticks += 1;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.discurso_recarga_ticks -= 1;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.discurso_recarga_ticks += 1;
    }
    if let Some(sudito) = segundo.suditos.get_mut(&1) {
        sudito.moral_ticks -= 1;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
}

/// Monta um `Mundo` com o peer 1 em nível 6 e 20 Suprimentos.
fn mundo_para_revolta() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    garantir_nivel(&mut mundo, 1, 6);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.suprimentos = CUSTO_REVOLTA_SUPRIMENTOS;
    }
    mundo
}

/// Monta um comando `a_revolta` (sem destino) com os monotônicos.
#[must_use]
fn comando_revolta(peer_id: u64, seq: i64, request_id: i64) -> Comando {
    Comando {
        peer_id,
        acao: "a_revolta".to_string(),
        seq,
        request_id,
        destino: None,
    }
}

#[test]
fn revolta_invoca_paramilitares_e_expira() {
    let mut mundo = mundo_para_revolta();
    assert!(!acao_exige_destino("a_revolta"));
    assert!(ValidacaoComandos::validar(&mundo, 1, "a_revolta", 1, 1, None).is_ok());
    mundo.agendar_comando(comando_revolta(1, 1, 1));
    mundo.avancar_tick();
    assert_eq!(mundo.paramilitares.len(), PARAMILITARES_POR_REVOLTA);
    assert!(mundo.paramilitares.values().all(|m| m.pv == PV_PARAMILITAR));
    assert_eq!(mundo.jogadores[&1].suprimentos, 0);
    assert_eq!(
        mundo.jogadores[&1].revolta_recarga_ticks,
        RECARGA_REVOLTA_TICKS
    );
    assert!(mundo.sinais.iter().any(|sinal| sinal == "a_revolta:1:3"));
    for _ in 0..TICKS_PARAMILITAR {
        mundo.avancar_tick();
    }
    assert!(mundo.paramilitares.is_empty());
}

#[test]
fn paramilitar_ataca_inimigo_mais_proximo_sem_atingir_aliado() {
    let mut mundo = mundo_para_revolta();
    mundo.adicionar_jogador(2); // inimigo (equipe 1)
    mundo.adicionar_jogador(3); // aliado (equipe 0)
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.equipe = 1;
        jogador.posicao = (0.0, 3.0); // a 1 m do paramilitar (0,2)
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&3) {
        jogador.posicao = (2.0, -1.0); // a 1 m do paramilitar (2,-2)
    }
    mundo.agendar_comando(comando_revolta(1, 1, 1));
    mundo.avancar_tick();
    for _ in 0..TICKS_ATAQUE_PNJ {
        mundo.avancar_tick();
    }
    assert!(mundo.jogadores[&2].vida < VIDA_MAXIMA);
    assert_eq!(mundo.jogadores[&3].vida, VIDA_MAXIMA);
}

/// Guardas: Fôlego, Suprimentos, recarga, nível e silêncio.
#[test]
fn revolta_guards_e_recarga() {
    let mut mundo = mundo_para_revolta();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_REVOLTA_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "a_revolta", 1, 1, None),
        Err(CodigoRecusa::FolegoInsuficiente)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
        jogador.suprimentos = CUSTO_REVOLTA_SUPRIMENTOS - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "a_revolta", 1, 1, None),
        Err(CodigoRecusa::SaldoInsuficiente)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.suprimentos = CUSTO_REVOLTA_SUPRIMENTOS;
    }
    mundo.agendar_comando(comando_revolta(1, 1, 1));
    mundo.avancar_tick();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
        jogador.suprimentos = CUSTO_REVOLTA_SUPRIMENTOS;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "a_revolta", 2, 2, None),
        Err(CodigoRecusa::RevoltaEmRecarga)
    );

    let mut nivel_baixo = Mundo::new();
    nivel_baixo.adicionar_jogador(1);
    assert_eq!(
        ValidacaoComandos::validar(&nivel_baixo, 1, "a_revolta", 1, 1, None),
        Err(CodigoRecusa::AcaoBloqueada)
    );

    let mut silenciado = mundo_para_revolta();
    if let Some(jogador) = silenciado.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 10;
    }
    silenciado.agendar_comando(comando_revolta(1, 1, 1));
    silenciado.avancar_tick();
    assert!(silenciado.paramilitares.is_empty());
    assert_eq!(silenciado.jogadores[&1].revolta_recarga_ticks, 0);
}

#[test]
fn hash_estado_cobre_revolta_e_paramilitares() {
    let mut primeiro = mundo_para_revolta();
    let mut segundo = mundo_para_revolta();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    primeiro.agendar_comando(comando_revolta(1, 1, 1));
    primeiro.avancar_tick();
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    segundo.agendar_comando(comando_revolta(1, 1, 1));
    segundo.avancar_tick();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(paramilitar) = segundo.paramilitares.values_mut().next() {
        paramilitar.pv -= 1;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(paramilitar) = segundo.paramilitares.values_mut().next() {
        paramilitar.pv += 1;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.revolta_recarga_ticks -= 1;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
}

/// Monta um `Mundo` com os peers 1–3 em nível 6 e um Nó em (5, 0).
fn mundo_para_plano() -> Mundo {
    let mut mundo = Mundo::new();
    for peer in 1..=3 {
        mundo.adicionar_jogador(peer);
        garantir_nivel(&mut mundo, peer, 6);
        if let Some(jogador) = mundo.jogadores.get_mut(&peer) {
            jogador.posicao = (0.0, 0.0);
        }
    }
    mundo.adicionar_no(1, (5.0, 0.0));
    mundo
}

/// Monta um comando `plano_mestre` com os monotônicos preenchidos.
#[must_use]
fn comando_plano(peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) -> Comando {
    Comando {
        peer_id,
        acao: "plano_mestre".to_string(),
        seq,
        request_id,
        destino: Some(ponto),
    }
}

/// Agenda o plano somente após validá-lo contra o estado corrente.
fn agendar_plano(mundo: &mut Mundo, peer_id: u64, seq: i64, request_id: i64, ponto: (f64, f64)) {
    assert!(ValidacaoComandos::validar(
        mundo,
        peer_id,
        "plano_mestre",
        seq,
        request_id,
        Some(ponto)
    )
    .is_ok());
    mundo.agendar_comando(comando_plano(peer_id, seq, request_id, ponto));
}

#[test]
fn plano_canaliza_tres_segundos_e_enfraquece_o_no_ate_o_teto() {
    let mut mundo = mundo_para_plano();
    agendar_plano(&mut mundo, 1, 1, 1, (5.0, 0.0));
    mundo.avancar_tick();
    // Metade do custo no início.
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_PLANO_FOLEGO / 2
    );
    assert_eq!(mundo.jogadores[&1].plano_recarga_ticks, RECARGA_PLANO_TICKS);
    assert_eq!(mundo.jogadores[&1].plano_no_alvo, Some(1));
    for _ in 0..TICKS_PLANO - 1 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.nos[&1].enfraquecimento, 0);
    // Força Fôlego na metade restante para provar o débito do completion.
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_PLANO_FOLEGO / 2;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.nos[&1].enfraquecimento, 1);
    assert!(
        mundo.jogadores[&1].folego <= 1,
        "a segunda metade do custo deve ser debitada no completion"
    );
    assert!(mundo.sinais.iter().any(|sinal| sinal == "plano_mestre:1:1"));
    // Acumula até o teto de 3 e a 4ª aplicação não passa disso.
    for i in 0..4_i64 {
        if let Some(jogador) = mundo.jogadores.get_mut(&1) {
            jogador.plano_recarga_ticks = 0;
            jogador.folego = FOLEGO_MAXIMO;
        }
        agendar_plano(&mut mundo, 1, 10 + i, 10 + i, (5.0, 0.0));
        for _ in 0..TICKS_PLANO {
            mundo.avancar_tick();
        }
    }
    assert_eq!(mundo.nos[&1].enfraquecimento, MAX_ENFRAQUECIMENTO_NO);
}

#[test]
fn plano_interrompido_consome_apenas_metade() {
    let mut mundo = mundo_para_plano();
    agendar_plano(&mut mundo, 1, 1, 1, (5.0, 0.0));
    mundo.avancar_tick();
    mundo.agendar_comando(comando_mover(1, 2, 2, (1.0, 0.0)));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].plano_no_alvo, None);
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_PLANO_FOLEGO / 2
    );
    assert_eq!(mundo.nos[&1].enfraquecimento, 0);
}

#[test]
fn plano_reduz_o_dano_dos_pnj() {
    let ataque_de_pnj = |enfraquecimento: u8| {
        let mut mundo = mundo_para_plano();
        if let Some(no) = mundo.nos.get_mut(&1) {
            no.enfraquecimento = enfraquecimento;
        }
        mundo.adicionar_pnj(1, (1.0, 0.0));
        let vida_antes = mundo.jogadores[&1].vida;
        for _ in 0..TICKS_ATAQUE_PNJ {
            mundo.avancar_tick();
        }
        vida_antes - mundo.jogadores[&1].vida
    };
    let sem = ataque_de_pnj(0);
    let com = ataque_de_pnj(MAX_ENFRAQUECIMENTO_NO);
    assert_eq!(sem, DANO_ATAQUE_PNJ);
    assert_eq!(
        com,
        DANO_ATAQUE_PNJ
            - DANO_ATAQUE_PNJ * REDUCAO_PNJ_POR_ENFRAQUECIMENTO * i64::from(MAX_ENFRAQUECIMENTO_NO)
                / 100
    );
    assert!(com < sem);
}

/// Guardas: destino/alcance, Fôlego, recarga, nível e silêncio.
#[test]
fn plano_guards_e_recarga() {
    let mut mundo = mundo_para_plano();
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "plano_mestre", 1, 1, None),
        Err(CodigoRecusa::DestinoInvalido)
    );
    mundo.adicionar_no(2, (ALCANCE_PLANO_M + 1.0, 0.0));
    assert_eq!(
        ValidacaoComandos::validar(
            &mundo,
            1,
            "plano_mestre",
            1,
            1,
            Some((ALCANCE_PLANO_M + 1.0, 0.0))
        ),
        Err(CodigoRecusa::DestinoInvalido)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_PLANO_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "plano_mestre", 1, 1, Some((5.0, 0.0))),
        Err(CodigoRecusa::FolegoInsuficiente)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
    }
    agendar_plano(&mut mundo, 1, 1, 1, (5.0, 0.0));
    mundo.avancar_tick();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "plano_mestre", 2, 2, Some((5.0, 0.0))),
        Err(CodigoRecusa::PlanoEmRecarga)
    );

    let mut nivel_baixo = Mundo::new();
    nivel_baixo.adicionar_jogador(1);
    nivel_baixo.adicionar_no(1, (5.0, 0.0));
    assert_eq!(
        ValidacaoComandos::validar(&nivel_baixo, 1, "plano_mestre", 1, 1, Some((5.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );

    let mut silenciado = mundo_para_plano();
    if let Some(jogador) = silenciado.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 10;
    }
    silenciado.agendar_comando(comando_plano(1, 1, 1, (5.0, 0.0)));
    silenciado.avancar_tick();
    assert_eq!(silenciado.jogadores[&1].plano_recarga_ticks, 0);
    assert_eq!(silenciado.jogadores[&1].plano_no_alvo, None);
}

#[test]
fn hash_estado_cobre_plano_e_enfraquecimento() {
    let mut primeiro = mundo_para_plano();
    let mut segundo = mundo_para_plano();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    agendar_plano(&mut primeiro, 1, 1, 1, (5.0, 0.0));
    primeiro.avancar_tick();
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    agendar_plano(&mut segundo, 1, 1, 1, (5.0, 0.0));
    segundo.avancar_tick();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.plano_ticks += 1;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = segundo.jogadores.get_mut(&1) {
        jogador.plano_ticks -= 1;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(no) = segundo.nos.get_mut(&1) {
        no.enfraquecimento = 1;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
}

/// Regras do Módulo de exemplo (o hash entra em `MODULO_JSON_TESTE`).
const REGRAS_MODULO: &[u8] = b"regras do modulo de exemplo\n";
/// `module.json` válido com `HASH_AQUI` substituído pelo SHA-256 de `REGRAS_MODULO`.
const MODULO_JSON_TESTE: &str = r#"{
    "contract_version": "1.0.0",
    "module_id": "insurgencia.exemplo",
    "display_name": "Módulo de exemplo",
    "protocol_version": 1,
    "content_hash": "HASH_AQUI",
    "content_files": ["module.json", "regras.cfg"],
    "rules": "regras.cfg"
}"#;

/// SHA-256 hexadecimal de `REGRAS_MODULO`, calculado uma vez no teste.
fn hash_regras_modulo() -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(REGRAS_MODULO))
}

#[test]
fn carregar_modulo_aceita_regras_com_hash_correto() {
    let json = MODULO_JSON_TESTE.replace("HASH_AQUI", &hash_regras_modulo());
    let modulo = carregar_modulo(&json, |nome| {
        assert_eq!(nome, "regras.cfg");
        Ok(REGRAS_MODULO.to_vec())
    })
    .expect("módulo válido");
    assert_eq!(modulo.module_id, "insurgencia.exemplo");
    assert_eq!(modulo.rules, "regras.cfg");
}

#[test]
fn carregar_modulo_recusa_leitura_e_hash_divergente() {
    let json = MODULO_JSON_TESTE.replace("HASH_AQUI", &hash_regras_modulo());
    let erro = carregar_modulo(&json, |_| Err(std::io::Error::other("disco")))
        .expect_err("falha de leitura");
    assert!(matches!(erro, ErroModulo::Leitura { .. }));
    assert_eq!(codigo_erro_modulo(&erro), "MODULO_LEITURA");

    let erro =
        carregar_modulo(&json, |_| Ok(b"outras regras".to_vec())).expect_err("hash divergente");
    assert!(matches!(
        erro,
        ErroModulo::Compatibilidade(ErroCompatibilidade::HashModuloDivergente)
    ));
    // Código literal estável do contrato (REJEICAO_HASH), não a mensagem legível.
    assert_eq!(codigo_erro_modulo(&erro), "HASH_MODULO_DIVERGENTE");
}

#[test]
fn carregar_modulo_nao_le_regras_quando_contrato_recusa() {
    let json = MODULO_JSON_TESTE.replace("HASH_AQUI", &hash_regras_modulo());
    let divergente = json.replace("\"protocol_version\": 1", "\"protocol_version\": 2");
    let erro = carregar_modulo(&divergente, |_| panic!("não deveria ler as regras"))
        .expect_err("versão divergente");
    assert!(matches!(
        erro,
        ErroModulo::Compatibilidade(ErroCompatibilidade::VersaoProtocoloDivergente)
    ));
}

/// Monta um `Mundo` com Ouro de time e um posto neutro na origem.
fn mundo_para_escambo() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_ponto_coleta(1, (0.0, 0.0));
    mundo.ouro = CUSTO_ESCAMBO_OURO;
    mundo
}

/// Valida e agenda um `escambo` no posto fixo, avançando um tick.
fn agendar_escambo(mundo: &mut Mundo, acao: &str, seq: i64) {
    assert!(
        ValidacaoComandos::validar(mundo, 1, acao, seq, seq, Some((0.0, 0.0))).is_ok(),
        "validação deveria aceitar {acao}"
    );
    mundo.agendar_comando(Comando {
        peer_id: 1,
        acao: acao.to_string(),
        seq,
        request_id: seq,
        destino: Some((0.0, 0.0)),
    });
    mundo.avancar_tick();
}

#[test]
fn escambo_materiais_troca_vinte_de_ouro_por_quinze_materiais() {
    let mut mundo = mundo_para_escambo();
    agendar_escambo(&mut mundo, "escambo_materiais", 1);
    assert_eq!(mundo.ouro, 0);
    assert_eq!(mundo.jogadores[&1].materiais, ESCAMBO_MATERIAIS);
    assert_eq!(
        mundo.jogadores[&1].escambo_recarga_ticks,
        RECARGA_ESCAMBO_TICKS
    );
}

#[test]
fn escambo_libera_apos_a_recarga_e_debita_folego() {
    let mut mundo = mundo_para_escambo();
    let folego_inicial = mundo.jogadores[&1].folego;
    agendar_escambo(&mut mundo, "escambo_materiais", 1);
    assert_eq!(
        mundo.jogadores[&1].folego,
        folego_inicial - CUSTO_ESCAMBO_FOLEGO
    );
    for _ in 0..RECARGA_ESCAMBO_TICKS {
        mundo.avancar_tick();
    }
    mundo.ouro = CUSTO_ESCAMBO_OURO;
    agendar_escambo(&mut mundo, "escambo_suprimentos", 2);
    assert_eq!(mundo.jogadores[&1].suprimentos, ESCAMBO_SUPRIMENTOS);
}

#[test]
fn escambo_suprimentos_troca_vinte_de_ouro_por_quinze_suprimentos() {
    let mut mundo = mundo_para_escambo();
    agendar_escambo(&mut mundo, "escambo_suprimentos", 1);
    assert_eq!(mundo.ouro, 0);
    assert_eq!(mundo.jogadores[&1].suprimentos, ESCAMBO_SUPRIMENTOS);
    assert_eq!(mundo.jogadores[&1].materiais, 0);
}

#[test]
fn escambo_sem_ouro_suficiente_e_recusado() {
    let mut mundo = mundo_para_escambo();
    mundo.ouro = CUSTO_ESCAMBO_OURO - 1;
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "escambo_materiais", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::SaldoInsuficiente)
    );
    assert_eq!(mundo.ouro, CUSTO_ESCAMBO_OURO - 1);
    assert_eq!(mundo.jogadores[&1].materiais, 0);
}

#[test]
fn escambo_fora_do_alcance_do_posto_e_recusado() {
    let mut mundo = mundo_para_escambo();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.posicao = (10.0, 0.0);
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "escambo_materiais", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
}

#[test]
fn escambo_em_recarga_e_recusado() {
    let mut mundo = mundo_para_escambo();
    agendar_escambo(&mut mundo, "escambo_materiais", 1);
    mundo.ouro = CUSTO_ESCAMBO_OURO;
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "escambo_suprimentos", 2, 2, Some((0.0, 0.0))),
        Err(CodigoRecusa::EscamboEmRecarga)
    );
}

#[test]
fn abate_de_pnj_credita_ouro_ao_time() {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_pnj(1, (0.0, 0.0));
    if let Some(pnj) = mundo.pnjs.get_mut(&1) {
        pnj.pv = 1;
    }
    mundo.agendar_comando(Comando {
        peer_id: 1,
        acao: "atacar_pnj".to_string(),
        seq: 1,
        request_id: 1,
        destino: Some((0.0, 0.0)),
    });
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, OURO_POR_ABATE_PNJ);
}

#[test]
fn hash_estado_cobre_o_ouro_do_time() {
    let mut primeiro = Mundo::new();
    primeiro.adicionar_jogador(1);
    let mut segundo = Mundo::new();
    segundo.adicionar_jogador(1);
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    primeiro.ouro = 1;
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
}

/// Monta um `Mundo` com jogador, ponto de coleta na origem e Ouro de sobra.
fn mundo_para_monopolio() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_ponto_coleta(1, (0.0, 0.0));
    mundo.ouro = 100;
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        // Slot E exige nível 3 (`nivel_minimo_para_acao`).
        jogador.nivel = 3;
    }
    mundo
}

#[test]
fn monopolio_local_compra_ponto_e_rende_ouro() {
    let mut mundo = mundo_para_monopolio();
    let folego_inicial = mundo.jogadores[&1].folego;
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "monopolio_local", 1, 1, Some((0.0, 0.0))),
        Ok(())
    );
    mundo.agendar_comando(Comando {
        peer_id: 1,
        acao: "monopolio_local".to_string(),
        seq: 1,
        request_id: 1,
        destino: Some((0.0, 0.0)),
    });
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, 100 - CUSTO_MONOPOLIO_OURO);
    assert_eq!(
        mundo.jogadores[&1].folego,
        folego_inicial - CUSTO_MONOPOLIO_FOLEGO
    );
    assert_eq!(
        mundo.jogadores[&1].monopolio_recarga_ticks,
        RECARGA_MONOPOLIO_TICKS
    );
    // `avancar_pontos_coleta` roda depois de `fase_skills`: o tick da compra
    // já desconta um tick do monopólio.
    assert_eq!(
        mundo.pontos_coleta[&1].monopolio_ticks,
        DURACAO_MONOPOLIO_TICKS - 1
    );
    assert_eq!(mundo.pontos_coleta[&1].monopolio_dono, Some(1));
    for _ in 0..DURACAO_MONOPOLIO_TICKS {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.ouro, 70 + 8 * OURO_MONOPOLIO_POR_SEGUNDO);
    assert_eq!(mundo.pontos_coleta[&1].monopolio_ticks, 0);
    assert_eq!(mundo.pontos_coleta[&1].monopolio_dono, None);
}

#[test]
fn monopolio_local_recusa_sem_ouro_folego_e_fora_de_alcance() {
    let mut mundo = mundo_para_monopolio();
    mundo.ouro = CUSTO_MONOPOLIO_OURO - 1;
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "monopolio_local", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::SaldoInsuficiente)
    );
    mundo.ouro = 100;
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_MONOPOLIO_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "monopolio_local", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::FolegoInsuficiente)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
        jogador.posicao = (ALCANCE_MONOPOLIO_M + 1.0, 0.0);
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "monopolio_local", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "monopolio_local", 1, 1, Some((50.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "monopolio_local", 1, 1, None),
        Err(CodigoRecusa::DestinoInvalido)
    );
}

#[test]
fn monopolio_local_recusa_recarga_e_ponto_ja_monopolizado() {
    let mut mundo = mundo_para_monopolio();
    if let Some(ponto) = mundo.pontos_coleta.get_mut(&1) {
        ponto.monopolio_ticks = DURACAO_MONOPOLIO_TICKS;
        ponto.monopolio_dono = Some(1);
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.monopolio_recarga_ticks = 1;
    }
    // Ordem da validação: recarga antes de ponto ocupado.
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "monopolio_local", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::MonopolioEmRecarga)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.monopolio_recarga_ticks = 0;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "monopolio_local", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::MonopolioAtivo)
    );
}

#[test]
fn monopolio_bloqueia_coleta_de_outro_jogador() {
    let mut mundo = mundo_para_monopolio();
    mundo.adicionar_jogador(2);
    if let Some(ponto) = mundo.pontos_coleta.get_mut(&1) {
        ponto.monopolio_ticks = DURACAO_MONOPOLIO_TICKS;
        ponto.monopolio_dono = Some(1);
    }
    mundo.agendar_comando(Comando {
        peer_id: 2,
        acao: "coletar_ponto".to_string(),
        seq: 1,
        request_id: 1,
        destino: Some((0.0, 0.0)),
    });
    mundo.avancar_tick();
    assert_eq!(mundo.pontos_coleta[&1].coletor, None);
    mundo.agendar_comando(Comando {
        peer_id: 1,
        acao: "coletar_ponto".to_string(),
        seq: 1,
        request_id: 1,
        destino: Some((0.0, 0.0)),
    });
    mundo.avancar_tick();
    assert_eq!(mundo.pontos_coleta[&1].coletor, Some(1));
}

#[test]
fn monopolio_local_uma_ativacao_por_jogador_por_tick() {
    let mut mundo = mundo_para_monopolio();
    mundo.adicionar_ponto_coleta(2, (5.0, 0.0));
    for (seq, destino) in [(1, (0.0, 0.0)), (2, (5.0, 0.0))] {
        mundo.agendar_comando(Comando {
            peer_id: 1,
            acao: "monopolio_local".to_string(),
            seq,
            request_id: seq,
            destino: Some(destino),
        });
    }
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, 100 - CUSTO_MONOPOLIO_OURO);
    // `avancar_pontos_coleta` roda depois de `fase_skills`: o tick da compra
    // já desconta um tick do monopólio.
    assert_eq!(
        mundo.pontos_coleta[&1].monopolio_ticks,
        DURACAO_MONOPOLIO_TICKS - 1
    );
    assert_eq!(mundo.pontos_coleta[&2].monopolio_ticks, 0);
}

#[test]
fn hash_estado_cobre_o_monopolio() {
    let mut primeiro = mundo_para_monopolio();
    let segundo = mundo_para_monopolio();
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(ponto) = primeiro.pontos_coleta.get_mut(&1) {
        ponto.monopolio_ticks = 1;
        ponto.monopolio_dono = Some(1);
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(ponto) = primeiro.pontos_coleta.get_mut(&1) {
        ponto.monopolio_ticks = 0;
        ponto.monopolio_dono = None;
    }
    assert_eq!(primeiro.hash_estado(), segundo.hash_estado());
    if let Some(jogador) = primeiro.jogadores.get_mut(&1) {
        jogador.monopolio_recarga_ticks = 1;
    }
    assert_ne!(primeiro.hash_estado(), segundo.hash_estado());
}

use insurgencia_sim::{
    Rota, ALCANCE_ROTAS_M, CUSTO_ROTAS_FOLEGO, DURACAO_ROTAS_TICKS, MAX_TRAVESSIAS_ROTA,
    OURO_POR_TRAVESSIA_ROTA, RECARGA_ROTAS_TICKS, TICKS_CANALIZACAO_ROTAS,
};

/// Monta um mundo com dois aliados (equipe 0) e um inimigo (equipe 1).
fn mundo_para_rotas() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    mundo.adicionar_jogador(3);
    if let Some(jogador) = mundo.jogadores.get_mut(&3) {
        jogador.equipe = 1;
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        // Slot W exige nível 2 (`nivel_minimo_para_acao`).
        jogador.nivel = 2;
    }
    mundo
}

/// Monta um comando `rotas_comerciais` com os monotônicos preenchidos.
fn comando_rotas(peer_id: u64, seq: i64, destino: Option<(f64, f64)>) -> Comando {
    Comando {
        peer_id,
        acao: "rotas_comerciais".to_string(),
        seq,
        request_id: seq,
        destino,
    }
}

/// Insere uma rota ativa direto no mundo, sem pagar a canalização.
fn inserir_rota(mundo: &mut Mundo, inicio: (f64, f64), fim: (f64, f64), equipe: u8) {
    let id = mundo.proxima_rota_id;
    mundo.proxima_rota_id += 1;
    mundo.rotas.insert(
        id,
        Rota {
            id,
            dono: 1,
            equipe,
            inicio,
            fim,
            ticks_restantes: DURACAO_ROTAS_TICKS,
            travessias: 0,
        },
    );
}

/// Posiciona o jogador em `origem` e agenda `mover` até `destino`.
fn mover_de(mundo: &mut Mundo, peer_id: u64, seq: i64, origem: (f64, f64), destino: (f64, f64)) {
    if let Some(jogador) = mundo.jogadores.get_mut(&peer_id) {
        jogador.posicao = origem;
    }
    mundo.agendar_comando(comando_mover(peer_id, seq, seq, destino));
}

#[test]
fn rotas_comerciais_esta_na_whitelist_e_exige_destino() {
    assert!(ACOES_PERMITIDAS.contains(&"rotas_comerciais"));
    assert!(acao_exige_destino("rotas_comerciais"));
    let mundo = mundo_para_rotas();
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "rotas_comerciais", 1, 1, None),
        Err(CodigoRecusa::DestinoInvalido)
    );
}

#[test]
fn rotas_canaliza_60_ticks_e_cria_passagem_de_600_ticks() {
    let mut mundo = mundo_para_rotas();
    let folego_inicial = mundo.jogadores[&1].folego;
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "rotas_comerciais", 1, 1, Some((10.0, 0.0))),
        Ok(())
    );
    mundo.agendar_comando(comando_rotas(1, 1, Some((10.0, 0.0))));
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].folego,
        folego_inicial - CUSTO_ROTAS_FOLEGO
    );
    assert_eq!(
        mundo.jogadores[&1].rota_recarga_ticks,
        RECARGA_ROTAS_TICKS - 1
    );
    assert!(mundo.rotas.is_empty());
    // No 59º tick a rota ainda não existe; no 60º, sim.
    for _ in 1..(TICKS_CANALIZACAO_ROTAS - 1) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].rota_ticks, TICKS_CANALIZACAO_ROTAS - 1);
    assert!(mundo.rotas.is_empty());
    mundo.avancar_tick();
    assert_eq!(mundo.rotas.len(), 1);
    let rota = mundo.rotas.values().next().expect("rota criada");
    assert_eq!(rota.dono, 1);
    assert_eq!(rota.equipe, 0);
    assert_eq!(rota.inicio, (0.0, 0.0));
    assert_eq!(rota.fim, (10.0, 0.0));
    assert_eq!(rota.ticks_restantes, DURACAO_ROTAS_TICKS);
    assert_eq!(rota.travessias, 0);
}

#[test]
fn rotas_recusa_sem_folego_fora_de_alcance_e_sem_destino() {
    let mut mundo = mundo_para_rotas();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_ROTAS_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "rotas_comerciais", 1, 1, Some((5.0, 0.0))),
        Err(CodigoRecusa::FolegoInsuficiente)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
    }
    assert_eq!(
        ValidacaoComandos::validar(
            &mundo,
            1,
            "rotas_comerciais",
            1,
            1,
            Some((ALCANCE_ROTAS_M + 1.0, 0.0))
        ),
        Err(CodigoRecusa::DestinoInvalido)
    );
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "rotas_comerciais", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
    // O alcance é inclusivo: exatamente 12 m é aceito.
    assert_eq!(
        ValidacaoComandos::validar(
            &mundo,
            1,
            "rotas_comerciais",
            1,
            1,
            Some((ALCANCE_ROTAS_M, 0.0))
        ),
        Ok(())
    );
}

#[test]
fn rotas_em_recarga_e_recusada_ate_o_fim() {
    let mut mundo = mundo_para_rotas();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.rota_recarga_ticks = 2;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "rotas_comerciais", 1, 1, Some((5.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].rota_recarga_ticks, 1);
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].rota_recarga_ticks, 0);
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "rotas_comerciais", 1, 1, Some((5.0, 0.0))),
        Ok(())
    );
}

#[test]
fn rotas_dano_durante_canalizacao_cancela_sem_devolver_folego() {
    let mut mundo = mundo_para_rotas();
    mundo.agendar_comando(comando_rotas(1, 1, Some((10.0, 0.0))));
    mundo.avancar_tick();
    assert!(mundo.jogadores[&1].rota_destino.is_some());
    mundo.aplicar_dano_a_jogador(1, 5);
    assert_eq!(mundo.jogadores[&1].rota_destino, None);
    assert_eq!(mundo.jogadores[&1].rota_ticks, 0);
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_ROTAS_FOLEGO
    );
    for _ in 0..TICKS_CANALIZACAO_ROTAS {
        mundo.avancar_tick();
    }
    assert!(mundo.rotas.is_empty());
}

#[test]
fn rotas_mover_durante_canalizacao_cancela() {
    let mut mundo = mundo_para_rotas();
    mundo.agendar_comando(comando_rotas(1, 1, Some((10.0, 0.0))));
    mundo.avancar_tick();
    assert!(mundo.jogadores[&1].rota_destino.is_some());
    mundo.agendar_comando(comando_mover(1, 2, 2, (1.0, 0.0)));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].rota_destino, None);
    assert!(mundo.rotas.is_empty());
}

#[test]
fn rotas_silenciado_e_recusado_e_cancela_canalizacao() {
    let mut mundo = mundo_para_rotas();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "rotas_comerciais", 1, 1, Some((5.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 0;
    }
    mundo.agendar_comando(comando_rotas(1, 1, Some((10.0, 0.0))));
    mundo.avancar_tick();
    assert!(mundo.jogadores[&1].rota_destino.is_some());
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 2;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].rota_destino, None);
}

#[test]
fn rotas_recusa_com_partida_encerrada() {
    let mut mundo = mundo_para_rotas();
    mundo.resultado = Some(ResultadoPartida::Vitoria);
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "rotas_comerciais", 1, 1, Some((5.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
}

#[test]
fn rotas_travessia_aliada_credita_10_de_ouro_nas_duas_direcoes() {
    let mut mundo = mundo_para_rotas();
    inserir_rota(&mut mundo, (0.0, 0.0), (10.0, 0.0), 0);
    mundo.ouro = 0;
    mover_de(&mut mundo, 2, 1, (5.0, -1.0), (5.0, 1.0));
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, OURO_POR_TRAVESSIA_ROTA);
    assert_eq!(mundo.rotas[&1].travessias, 1);
    // Sentido inverso também atravessa.
    mover_de(&mut mundo, 2, 2, (5.0, 1.0), (5.0, -1.0));
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, 2 * OURO_POR_TRAVESSIA_ROTA);
    assert_eq!(mundo.rotas[&1].travessias, 2);
}

#[test]
fn rotas_limite_de_oito_travessias() {
    let mut mundo = mundo_para_rotas();
    inserir_rota(&mut mundo, (0.0, 0.0), (10.0, 0.0), 0);
    if let Some(rota) = mundo.rotas.get_mut(&1) {
        rota.travessias = MAX_TRAVESSIAS_ROTA - 1;
    }
    mundo.ouro = 0;
    // A 8ª travessia ainda credita.
    mover_de(&mut mundo, 2, 1, (5.0, -1.0), (5.0, 1.0));
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, OURO_POR_TRAVESSIA_ROTA);
    assert_eq!(mundo.rotas[&1].travessias, MAX_TRAVESSIAS_ROTA);
    // A 9ª não credita nem incrementa.
    mover_de(&mut mundo, 2, 2, (5.0, 1.0), (5.0, -1.0));
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, OURO_POR_TRAVESSIA_ROTA);
    assert_eq!(mundo.rotas[&1].travessias, MAX_TRAVESSIAS_ROTA);
}

#[test]
fn rotas_inimigo_nao_credita() {
    let mut mundo = mundo_para_rotas();
    inserir_rota(&mut mundo, (0.0, 0.0), (10.0, 0.0), 0);
    mundo.ouro = 0;
    mover_de(&mut mundo, 3, 1, (5.0, -1.0), (5.0, 1.0));
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, 0);
    assert_eq!(mundo.rotas[&1].travessias, 0);
}

#[test]
fn rotas_expira_apos_a_duracao() {
    let mut mundo = mundo_para_rotas();
    mundo.agendar_comando(comando_rotas(1, 1, Some((10.0, 0.0))));
    for _ in 0..TICKS_CANALIZACAO_ROTAS {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.rotas.len(), 1);
    let id = *mundo.rotas.keys().next().expect("rota criada");
    for _ in 0..(DURACAO_ROTAS_TICKS - 1) {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.rotas[&id].ticks_restantes, 1);
    mundo.avancar_tick();
    assert!(mundo.rotas.is_empty());
}

#[test]
fn hash_estado_cobre_rotas() {
    let base = mundo_para_rotas();
    let igual = mundo_para_rotas();
    assert_eq!(base.hash_estado(), igual.hash_estado());

    // Campos do jogador: cada um muda o hash.
    for campo in 0..3 {
        let mut mundo = mundo_para_rotas();
        if let Some(jogador) = mundo.jogadores.get_mut(&1) {
            match campo {
                0 => jogador.rota_ticks = 1,
                1 => jogador.rota_destino = Some((1.0, 0.0)),
                _ => jogador.rota_recarga_ticks = 1,
            }
        }
        assert_ne!(base.hash_estado(), mundo.hash_estado(), "campo {campo}");
    }

    // Campos da rota: ticks restantes e travessias.
    let mut com_rota = mundo_para_rotas();
    inserir_rota(&mut com_rota, (0.0, 0.0), (10.0, 0.0), 0);
    assert_ne!(base.hash_estado(), com_rota.hash_estado());
    for campo in 0..2 {
        let mut mundo = mundo_para_rotas();
        inserir_rota(&mut mundo, (0.0, 0.0), (10.0, 0.0), 0);
        if let Some(rota) = mundo.rotas.get_mut(&1) {
            if campo == 0 {
                rota.ticks_restantes -= 1;
            } else {
                rota.travessias = 1;
            }
        }
        assert_ne!(com_rota.hash_estado(), mundo.hash_estado(), "rota {campo}");
    }
}

#[test]
fn rotas_exige_nivel_2() {
    let mut mundo = mundo_para_rotas();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.nivel = 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "rotas_comerciais", 1, 1, Some((5.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
}

use insurgencia_sim::{
    CUSTO_BOICOTE_FOLEGO, DURACAO_BOICOTE_TICKS, RECARGA_BOICOTE_TICKS, TICKS_CANALIZACAO_BOICOTE,
    TICKS_REVELADO_BOICOTE,
};

/// Mundo para o Boicote Geral: dois jogadores (equipes 0 e 1) e um ponto de
/// coleta no Delta.
fn mundo_para_boicote() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    mundo.adicionar_ponto_coleta(1, (0.0, 0.0));
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        // Slot R exige nível 6 (`nivel_minimo_para_acao`).
        jogador.nivel = 6;
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.equipe = 1;
    }
    mundo
}

/// Monta um comando `boicote_geral` com os monotônicos preenchidos.
fn comando_boicote(peer_id: u64, seq: i64, destino: Option<(f64, f64)>) -> Comando {
    Comando {
        peer_id,
        acao: "boicote_geral".to_string(),
        seq,
        request_id: seq,
        destino,
    }
}

/// Abre a janela de boicote diretamente, sem canalização.
fn abrir_boicote(mundo: &mut Mundo, equipe: u8) {
    mundo.boicote_ticks = DURACAO_BOICOTE_TICKS;
    mundo.boicote_equipe = equipe;
}

#[test]
fn boicote_esta_na_whitelist_e_exige_destino() {
    assert!(ACOES_PERMITIDAS.contains(&"boicote_geral"));
    assert!(acao_exige_destino("boicote_geral"));
    let mundo = mundo_para_boicote();
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "boicote_geral", 1, 1, None),
        Err(CodigoRecusa::DestinoInvalido)
    );
}

#[test]
fn boicote_canaliza_45_ticks_e_abre_janela_de_300() {
    let mut mundo = mundo_para_boicote();
    mundo.agendar_comando(comando_boicote(1, 1, Some((0.0, 0.0))));
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_BOICOTE_FOLEGO
    );
    assert_eq!(
        mundo.jogadores[&1].boicote_recarga_ticks,
        RECARGA_BOICOTE_TICKS - 1
    );
    assert_eq!(mundo.boicote_ticks, 0);
    for _ in 1..TICKS_CANALIZACAO_BOICOTE {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.boicote_ticks, DURACAO_BOICOTE_TICKS);
    assert_eq!(mundo.boicote_equipe, 0);
    assert_eq!(mundo.jogadores[&1].revelado_ticks, TICKS_REVELADO_BOICOTE);
    for _ in 0..DURACAO_BOICOTE_TICKS {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.boicote_ticks, 0);
}

#[test]
fn boicote_recusas() {
    let mut mundo = mundo_para_boicote();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_BOICOTE_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "boicote_geral", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::FolegoInsuficiente)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
    }
    // Fora do Delta (nenhum ponto por perto).
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "boicote_geral", 1, 1, Some((50.0, 50.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.boicote_recarga_ticks = 2;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "boicote_geral", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
    mundo.avancar_tick();
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].boicote_recarga_ticks, 0);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "boicote_geral", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 0;
        jogador.nivel = 5;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "boicote_geral", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.nivel = 6;
    }
    mundo.resultado = Some(ResultadoPartida::Vitoria);
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "boicote_geral", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
}

#[test]
fn boicote_cancela_por_dano_e_por_mover() {
    let mut mundo = mundo_para_boicote();
    mundo.agendar_comando(comando_boicote(1, 1, Some((0.0, 0.0))));
    mundo.avancar_tick();
    assert!(mundo.jogadores[&1].boicote_destino.is_some());
    mundo.aplicar_dano_a_jogador(1, 5);
    assert_eq!(mundo.jogadores[&1].boicote_destino, None);
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_BOICOTE_FOLEGO
    );
    let mut mundo = mundo_para_boicote();
    mundo.agendar_comando(comando_boicote(1, 1, Some((0.0, 0.0))));
    mundo.avancar_tick();
    mundo.agendar_comando(comando_mover(1, 2, 2, (1.0, 0.0)));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].boicote_destino, None);
}

#[test]
fn boicote_suspende_renda_de_monopolio_inimigo() {
    let mut mundo = mundo_para_boicote();
    if let Some(ponto) = mundo.pontos_coleta.get_mut(&1) {
        ponto.monopolio_ticks = 60;
        ponto.monopolio_dono = Some(2);
    }
    abrir_boicote(&mut mundo, 0);
    let ouro_inicial = mundo.ouro;
    for _ in 0..30 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.ouro, ouro_inicial);
    // Aliado do conjurador continua rendendo.
    if let Some(ponto) = mundo.pontos_coleta.get_mut(&1) {
        ponto.monopolio_ticks = 60;
        ponto.monopolio_dono = Some(1);
    }
    let ouro_aliado = mundo.ouro;
    for _ in 0..30 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.ouro, ouro_aliado + OURO_MONOPOLIO_POR_SEGUNDO);
}

#[test]
fn boicote_fecha_rota_inimiga_durante_a_janela() {
    let mut mundo = mundo_para_boicote();
    inserir_rota(&mut mundo, (0.0, 0.0), (10.0, 0.0), 1);
    abrir_boicote(&mut mundo, 0);
    mundo.ouro = 0;
    mover_de(&mut mundo, 2, 1, (5.0, -1.0), (5.0, 1.0));
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, 0);
    assert_eq!(mundo.rotas[&1].travessias, 0);
    // Rota aliada do conjurador continua creditando durante a janela.
    inserir_rota(&mut mundo, (0.0, 10.0), (10.0, 10.0), 0);
    let ouro_aliado = mundo.ouro;
    mover_de(&mut mundo, 1, 1, (5.0, 9.0), (5.0, 11.0));
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, ouro_aliado + OURO_POR_TRAVESSIA_ROTA);
    // Sem boicote, a travessia inimiga volta a creditar.
    mundo.boicote_ticks = 0;
    mover_de(&mut mundo, 2, 2, (5.0, 1.0), (5.0, -1.0));
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, ouro_aliado + 2 * OURO_POR_TRAVESSIA_ROTA);
    assert_eq!(mundo.rotas[&1].travessias, 1);
}

#[test]
fn boicote_congela_coleta_de_coletor_inimigo() {
    let mut mundo = mundo_para_boicote();
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.posicao = (0.0, 0.0);
    }
    mundo.agendar_comando(Comando {
        peer_id: 2,
        acao: "coletar_ponto".to_string(),
        seq: 1,
        request_id: 1,
        destino: Some((0.0, 0.0)),
    });
    mundo.avancar_tick();
    assert_eq!(mundo.pontos_coleta[&1].coletor, Some(2));
    abrir_boicote(&mut mundo, 0);
    let ciclo = mundo.pontos_coleta[&1].ciclo_ticks;
    mundo.avancar_tick();
    assert_eq!(mundo.pontos_coleta[&1].ciclo_ticks, ciclo);
    mundo.boicote_ticks = 0;
    mundo.avancar_tick();
    assert_eq!(mundo.pontos_coleta[&1].ciclo_ticks, ciclo + 1);
}

#[test]
fn hash_estado_cobre_o_boicote() {
    let base = mundo_para_boicote();
    let igual = mundo_para_boicote();
    assert_eq!(base.hash_estado(), igual.hash_estado());
    let mut com_janela = mundo_para_boicote();
    abrir_boicote(&mut com_janela, 1);
    assert_ne!(base.hash_estado(), com_janela.hash_estado());
    for campo in 0..3 {
        let mut mundo = mundo_para_boicote();
        if let Some(jogador) = mundo.jogadores.get_mut(&1) {
            match campo {
                0 => jogador.boicote_ticks = 1,
                1 => jogador.boicote_destino = Some((0.0, 0.0)),
                _ => jogador.boicote_recarga_ticks = 1,
            }
        }
        assert_ne!(base.hash_estado(), mundo.hash_estado(), "campo {campo}");
    }
}

#[test]
fn boicote_uma_ativacao_por_jogador_por_tick() {
    let mut mundo = mundo_para_boicote();
    for seq in 1..=2 {
        mundo.agendar_comando(comando_boicote(1, seq, Some((0.0, 0.0))));
    }
    mundo.avancar_tick();
    assert_eq!(
        mundo.jogadores[&1].folego,
        FOLEGO_MAXIMO - CUSTO_BOICOTE_FOLEGO
    );
}

#[test]
fn boicote_retoma_renda_apos_a_janela() {
    let mut mundo = mundo_para_boicote();
    if let Some(ponto) = mundo.pontos_coleta.get_mut(&1) {
        ponto.monopolio_ticks = 90;
        ponto.monopolio_dono = Some(2);
    }
    abrir_boicote(&mut mundo, 0);
    mundo.boicote_ticks = 1;
    mundo.avancar_tick();
    assert_eq!(mundo.boicote_ticks, 0);
    let ouro_retomada = mundo.ouro;
    for _ in 0..30 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.ouro, ouro_retomada + OURO_MONOPOLIO_POR_SEGUNDO);
}

#[test]
fn boicote_novo_cast_substitui_a_janela() {
    let mut mundo = mundo_para_boicote();
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.nivel = 6;
    }
    abrir_boicote(&mut mundo, 0);
    mundo.boicote_ticks = 100;
    mundo.agendar_comando(comando_boicote(2, 1, Some((0.0, 0.0))));
    for _ in 0..TICKS_CANALIZACAO_BOICOTE {
        mundo.avancar_tick();
    }
    // Decisão de protótipo: a última conjuração substitui a janela anterior.
    assert_eq!(mundo.boicote_equipe, 1);
    assert_eq!(mundo.boicote_ticks, DURACAO_BOICOTE_TICKS);
}

#[test]
fn boicote_canalizacao_cancela_por_silencio_ou_morte() {
    let mut mundo = mundo_para_boicote();
    mundo.agendar_comando(comando_boicote(1, 1, Some((0.0, 0.0))));
    mundo.avancar_tick();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 2;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].boicote_destino, None);
    let mut mundo = mundo_para_boicote();
    mundo.agendar_comando(comando_boicote(1, 1, Some((0.0, 0.0))));
    mundo.avancar_tick();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.vida = 0;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].boicote_destino, None);
}

#[test]
fn hash_estado_isola_a_equipe_do_boicote() {
    let base = mundo_para_boicote();
    let mut equipe = mundo_para_boicote();
    equipe.boicote_equipe = 1;
    assert_ne!(base.hash_estado(), equipe.hash_estado());
}

#[test]
fn boicote_jogador_morto_nao_inicia() {
    let mut mundo = mundo_para_boicote();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.vida = 0;
    }
    mundo.agendar_comando(comando_boicote(1, 1, Some((0.0, 0.0))));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].boicote_destino, None);
    assert_eq!(mundo.jogadores[&1].folego, FOLEGO_MAXIMO);
}

use insurgencia_sim::{
    Oficina, ALCANCE_OFICINA_M, CURA_BANDAGEM, CUSTO_OFICINA_FOLEGO, CUSTO_OFICINA_MATERIAIS,
    DURACAO_ALAVANCA_TICKS, DURACAO_OFICINA_TICKS, PRECO_ALAVANCA_MATERIAIS, PRECO_ALAVANCA_OURO,
    PRECO_BANDAGEM_MATERIAIS, PRECO_BANDAGEM_OURO, PRECO_RACAO_OURO, PRECO_RACAO_SUPRIMENTOS,
    RAIO_OFICINA_M, RECARGA_OFICINA_TICKS, TICKS_CANALIZACAO_OFICINA,
};

/// Mundo para a Oficina: dois jogadores (equipes 0 e 1) com saldo.
fn mundo_para_oficina() -> Mundo {
    let mut mundo = Mundo::new();
    mundo.adicionar_jogador(1);
    mundo.adicionar_jogador(2);
    mundo.ouro = 500;
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.nivel = 2;
        jogador.materiais = 200;
        jogador.suprimentos = 200;
    }
    if let Some(jogador) = mundo.jogadores.get_mut(&2) {
        jogador.equipe = 1;
        jogador.materiais = 200;
    }
    mundo
}

/// Insere uma banca ativa direto no mundo.
fn abrir_oficina(mundo: &mut Mundo, equipe: u8) {
    mundo.oficinas.insert(
        1,
        Oficina {
            id: 1,
            dono: 1,
            equipe,
            posicao: (0.0, 0.0),
            ticks_restantes: DURACAO_OFICINA_TICKS,
        },
    );
    mundo.proxima_oficina_id = 2;
}

/// Monta um comando com destino.
fn comando_com_destino(peer_id: u64, acao: &str, seq: i64, destino: Option<(f64, f64)>) -> Comando {
    Comando {
        peer_id,
        acao: acao.to_string(),
        seq,
        request_id: seq,
        destino,
    }
}

#[test]
fn oficina_skills_estao_na_whitelist_e_exigem_destino() {
    for acao in [
        "oficina_de_campo",
        "comprar_bandagem",
        "comprar_alavanca",
        "comprar_racao",
    ] {
        assert!(ACOES_PERMITIDAS.contains(&acao), "{acao}");
        assert!(acao_exige_destino(acao), "{acao}");
    }
    let mundo = mundo_para_oficina();
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "oficina_de_campo", 1, 1, None),
        Err(CodigoRecusa::DestinoInvalido)
    );
}

#[test]
fn oficina_canaliza_60_ticks_e_cria_banca_de_1350() {
    let mut mundo = mundo_para_oficina();
    let folego = mundo.jogadores[&1].folego;
    mundo.agendar_comando(comando_com_destino(
        1,
        "oficina_de_campo",
        1,
        Some((1.0, 0.0)),
    ));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].folego, folego - CUSTO_OFICINA_FOLEGO);
    assert_eq!(mundo.jogadores[&1].materiais, 200 - CUSTO_OFICINA_MATERIAIS);
    assert_eq!(
        mundo.jogadores[&1].oficina_recarga_ticks,
        RECARGA_OFICINA_TICKS - 1
    );
    assert!(mundo.oficinas.is_empty());
    for _ in 1..TICKS_CANALIZACAO_OFICINA {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.oficinas.len(), 1);
    let banca = &mundo.oficinas[&1];
    assert_eq!(banca.posicao, (1.0, 0.0));
    assert_eq!(banca.ticks_restantes, DURACAO_OFICINA_TICKS);
    for _ in 0..DURACAO_OFICINA_TICKS {
        mundo.avancar_tick();
    }
    assert!(mundo.oficinas.is_empty());
}

#[test]
fn oficina_recusas() {
    let mut mundo = mundo_para_oficina();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = CUSTO_OFICINA_FOLEGO - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "oficina_de_campo", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::FolegoInsuficiente)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.folego = FOLEGO_MAXIMO;
        jogador.materiais = CUSTO_OFICINA_MATERIAIS - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "oficina_de_campo", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::SaldoInsuficiente)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.materiais = 200;
    }
    assert_eq!(
        ValidacaoComandos::validar(
            &mundo,
            1,
            "oficina_de_campo",
            1,
            1,
            Some((ALCANCE_OFICINA_M + 1.0, 0.0))
        ),
        Err(CodigoRecusa::DestinoInvalido)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.oficina_recarga_ticks = 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "oficina_de_campo", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.oficina_recarga_ticks = 0;
        jogador.silenciado_ticks = 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "oficina_de_campo", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.silenciado_ticks = 0;
        jogador.nivel = 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "oficina_de_campo", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.nivel = 2;
    }
    mundo.resultado = Some(ResultadoPartida::Vitoria);
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "oficina_de_campo", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
}

#[test]
fn oficina_canalizacao_cancela_por_dano_e_mover() {
    let mut mundo = mundo_para_oficina();
    mundo.agendar_comando(comando_com_destino(
        1,
        "oficina_de_campo",
        1,
        Some((0.0, 0.0)),
    ));
    mundo.avancar_tick();
    assert!(mundo.jogadores[&1].oficina_destino.is_some());
    mundo.aplicar_dano_a_jogador(1, 5);
    assert_eq!(mundo.jogadores[&1].oficina_destino, None);
    let mut mundo = mundo_para_oficina();
    mundo.agendar_comando(comando_com_destino(
        1,
        "oficina_de_campo",
        1,
        Some((0.0, 0.0)),
    ));
    mundo.avancar_tick();
    mundo.agendar_comando(comando_mover(1, 2, 2, (1.0, 0.0)));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].oficina_destino, None);
}

#[test]
fn bandagem_debita_e_cura_com_cap() {
    let mut mundo = mundo_para_oficina();
    abrir_oficina(&mut mundo, 0);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.vida = 20;
    }
    mundo.agendar_comando(comando_com_destino(
        1,
        "comprar_bandagem",
        1,
        Some((0.0, 0.0)),
    ));
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, 500 - PRECO_BANDAGEM_OURO);
    assert_eq!(
        mundo.jogadores[&1].materiais,
        200 - PRECO_BANDAGEM_MATERIAIS
    );
    assert_eq!(
        mundo.jogadores[&1].vida,
        (20 + CURA_BANDAGEM).min(VIDA_MAXIMA)
    );
    // Cap em VIDA_MAXIMA.
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.vida = VIDA_MAXIMA - 1;
    }
    mundo.agendar_comando(comando_com_destino(
        1,
        "comprar_bandagem",
        2,
        Some((0.0, 0.0)),
    ));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].vida, VIDA_MAXIMA);
}

#[test]
fn alavanca_debita_e_aumenta_o_dano_ao_no() {
    // Sem o buff.
    let mut sem = Mundo::new();
    sem.adicionar_jogador(1);
    sem.adicionar_no(1, (0.5, 0.0));
    posicionar_jogador(&mut sem, 1, 1, (0.5, 0.0));
    agendar_no(&mut sem, 1, "atacar_no", 10, 10, (0.5, 0.0));
    sem.avancar_tick();
    let delta_sem = RESISTENCIA_INICIAL - sem.resistencia_ideologica;
    // Com o buff, comprado na banca.
    let mut com = mundo_para_oficina();
    abrir_oficina(&mut com, 0);
    com.adicionar_no(1, (0.5, 0.0));
    posicionar_jogador(&mut com, 1, 6, (0.5, 0.0));
    com.agendar_comando(comando_com_destino(
        1,
        "comprar_alavanca",
        1,
        Some((0.0, 0.0)),
    ));
    com.avancar_tick();
    assert_eq!(com.jogadores[&1].alavanca_ticks, DURACAO_ALAVANCA_TICKS - 1);
    assert_eq!(com.ouro, 500 - PRECO_ALAVANCA_OURO);
    assert_eq!(com.jogadores[&1].materiais, 200 - PRECO_ALAVANCA_MATERIAIS);
    agendar_no(&mut com, 1, "atacar_no", 10, 10, (0.5, 0.0));
    com.avancar_tick();
    let delta_com = RESISTENCIA_INICIAL - com.resistencia_ideologica;
    assert_eq!(delta_com, delta_sem + delta_sem / 10);
}

#[test]
fn racao_debita_e_acelera_a_resiliencia() {
    let mut mundo = mundo_para_oficina();
    abrir_oficina(&mut mundo, 0);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.nivel = 3;
        jogador.vida = 50;
    }
    mundo.agendar_comando(comando_com_destino(1, "comprar_racao", 1, Some((0.0, 0.0))));
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, 500 - PRECO_RACAO_OURO);
    assert_eq!(
        mundo.jogadores[&1].suprimentos,
        200 - PRECO_RACAO_SUPRIMENTOS
    );
    let vida = mundo.jogadores[&1].vida;
    // Limiar base 15 reduzido a 12 (5/6): 12 ticks bastam para +1 de vida.
    for _ in 0..12 {
        mundo.avancar_tick();
    }
    assert_eq!(mundo.jogadores[&1].vida, vida + 1);
}

#[test]
fn compras_exigem_banca_aliada_e_alcance() {
    let mut mundo = mundo_para_oficina();
    // Sem banca.
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "comprar_bandagem", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
    // Banca inimiga.
    abrir_oficina(&mut mundo, 1);
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "comprar_bandagem", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
    // Banca aliada, mas destino fora do raio.
    if let Some(banca) = mundo.oficinas.get_mut(&1) {
        banca.equipe = 0;
    }
    assert_eq!(
        ValidacaoComandos::validar(
            &mundo,
            1,
            "comprar_bandagem",
            1,
            1,
            Some((RAIO_OFICINA_M + 1.0, 0.0))
        ),
        Err(CodigoRecusa::DestinoInvalido)
    );
    // Banca expirada (removida).
    mundo.oficinas.clear();
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "comprar_bandagem", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
}

#[test]
fn compras_recusam_saldo_insuficiente() {
    let mut mundo = mundo_para_oficina();
    abrir_oficina(&mut mundo, 0);
    mundo.ouro = PRECO_BANDAGEM_OURO - 1;
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "comprar_bandagem", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::SaldoInsuficiente)
    );
    mundo.ouro = 500;
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.suprimentos = PRECO_RACAO_SUPRIMENTOS - 1;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "comprar_racao", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::SaldoInsuficiente)
    );
}

#[test]
fn oficina_uma_compra_por_jogador_por_tick() {
    let mut mundo = mundo_para_oficina();
    abrir_oficina(&mut mundo, 0);
    mundo.agendar_comando(comando_com_destino(
        1,
        "comprar_bandagem",
        1,
        Some((0.0, 0.0)),
    ));
    mundo.agendar_comando(comando_com_destino(1, "comprar_racao", 2, Some((0.0, 0.0))));
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, 500 - PRECO_BANDAGEM_OURO);
    assert_eq!(mundo.jogadores[&1].racao_ticks, 0);
}

#[test]
fn hash_estado_cobre_a_oficina() {
    let base = mundo_para_oficina();
    let igual = mundo_para_oficina();
    assert_eq!(base.hash_estado(), igual.hash_estado());
    let mut com_banca = mundo_para_oficina();
    abrir_oficina(&mut com_banca, 0);
    assert_ne!(base.hash_estado(), com_banca.hash_estado());
    for campo in 0..5 {
        let mut mundo = mundo_para_oficina();
        if let Some(jogador) = mundo.jogadores.get_mut(&1) {
            match campo {
                0 => jogador.oficina_ticks = 1,
                1 => jogador.oficina_destino = Some((0.0, 0.0)),
                2 => jogador.oficina_recarga_ticks = 1,
                3 => jogador.alavanca_ticks = 1,
                _ => jogador.racao_ticks = 1,
            }
        }
        assert_ne!(base.hash_estado(), mundo.hash_estado(), "campo {campo}");
    }
}

#[test]
fn compras_exigem_jogador_junto_da_banca() {
    let mut mundo = mundo_para_oficina();
    abrir_oficina(&mut mundo, 0);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.posicao = (RAIO_OFICINA_M + 1.0, 0.0);
    }
    // Destino na banca, mas o comprador está longe dela.
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "comprar_bandagem", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::DestinoInvalido)
    );
}

#[test]
fn comprador_morto_nao_compra() {
    let mut mundo = mundo_para_oficina();
    abrir_oficina(&mut mundo, 0);
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.vida = 0;
    }
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "comprar_bandagem", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::AcaoBloqueada)
    );
    mundo.agendar_comando(comando_com_destino(
        1,
        "comprar_bandagem",
        1,
        Some((0.0, 0.0)),
    ));
    mundo.avancar_tick();
    assert_eq!(mundo.ouro, 500);
    assert_eq!(mundo.jogadores[&1].vida, 0);
}

#[test]
fn buffs_da_oficina_expiram() {
    let mut mundo = mundo_para_oficina();
    if let Some(jogador) = mundo.jogadores.get_mut(&1) {
        jogador.alavanca_ticks = 1;
        jogador.racao_ticks = 1;
    }
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].alavanca_ticks, 0);
    assert_eq!(mundo.jogadores[&1].racao_ticks, 0);
}

#[test]
fn comprar_item_sem_destino_recusa() {
    let mut mundo = mundo_para_oficina();
    abrir_oficina(&mut mundo, 0);
    for acao in ["comprar_bandagem", "comprar_alavanca", "comprar_racao"] {
        assert_eq!(
            ValidacaoComandos::validar(&mundo, 1, acao, 1, 1, None),
            Err(CodigoRecusa::DestinoInvalido),
            "{acao}"
        );
    }
}

#[test]
fn item_tier_2_e_desconhecido() {
    assert!(!ACOES_PERMITIDAS.contains(&"comprar_capacete"));
    let mundo = mundo_para_oficina();
    assert_eq!(
        ValidacaoComandos::validar(&mundo, 1, "comprar_capacete", 1, 1, Some((0.0, 0.0))),
        Err(CodigoRecusa::AcaoDesconhecida)
    );
}

#[test]
fn compras_nao_gastam_folego() {
    let mut mundo = mundo_para_oficina();
    abrir_oficina(&mut mundo, 0);
    let folego = mundo.jogadores[&1].folego;
    mundo.agendar_comando(comando_com_destino(
        1,
        "comprar_bandagem",
        1,
        Some((0.0, 0.0)),
    ));
    mundo.avancar_tick();
    assert_eq!(mundo.jogadores[&1].folego, folego);
}

#[test]
fn hash_estado_cobre_cada_campo_da_banca() {
    let mut base = mundo_para_oficina();
    abrir_oficina(&mut base, 0);
    let hash = base.hash_estado();
    for campo in 0..4 {
        let mut mundo = mundo_para_oficina();
        abrir_oficina(&mut mundo, 0);
        if let Some(banca) = mundo.oficinas.get_mut(&1) {
            match campo {
                0 => banca.posicao = (1.0, 0.0),
                1 => banca.ticks_restantes -= 1,
                2 => banca.dono = 2,
                _ => banca.equipe = 1,
            }
        }
        assert_ne!(hash, mundo.hash_estado(), "campo {campo}");
    }
}
