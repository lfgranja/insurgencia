#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

//! Simulação autoritativa e determinística do Núcleo Insurgência.
//!
//! Espelha a máquina de estados de `nucleo/mundo.gd` e a validação de
//! `nucleo/sim/validacao.gd`, sem depender da engine.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub use insurgencia_contratos::manifesto::{ErroCompatibilidade, ModuloExterno};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Passo fixo da simulação, em segundos (`1 / 30`).
pub const PASSO_SEGUNDOS: f64 = 1.0 / 30.0;

/// Ticks necessários para concluir uma coleta de materiais (6 s a 30 Hz).
pub const TICKS_COLETA: i64 = 180;

/// Custo de Fôlego de `coleta_eficiente`: `[HIPÓTESE]`/GDD §10.2:646, protótipo, não cânone.
pub const CUSTO_COLETA_EFICIENTE_FOLEGO: i64 = 15;

/// Custo de Fôlego do crítico da Ilha Meio: `[HIPÓTESE]`, protótipo, não cânone (ciclo 067, BF-009a).
pub const CUSTO_CRITICO_FOLEGO: i64 = 5;

/// Custo de Fôlego da Fuga pelas Sombras: `[HIPÓTESE]`/GDD §10.4, protótipo, não cânone (ciclo 068, BF-002).
pub const CUSTO_FUGA_FOLEGO: i64 = 25;

/// Duração base da invisibilidade da Fuga pelas Sombras, em ticks (3 s × 30 Hz; `[HIPÓTESE]`/GDD §10.4).
pub const TICKS_FUGA_BASE: i64 = 90;

/// Duração da invisibilidade junto a estrutura/muro, em ticks (5 s × 30 Hz; `[HIPÓTESE]`/GDD §10.4).
pub const TICKS_FUGA_ESTRUTURA: i64 = 150;

/// Recarga da Fuga pelas Sombras, em ticks (12 s × 30 Hz; `[HIPÓTESE]`/GDD §10.4).
pub const RECARGA_FUGA_TICKS: i64 = 360;

/// Alcance até a estrutura/muro que estende a Fuga pelas Sombras, em metros (`[HIPÓTESE]`/GDD §10.4).
pub const ALCANCE_ESTRUTURA_FUGA_M: f64 = 3.0;

/// Duração do buff de `coleta_eficiente` em ticks (5 s × 30 Hz; `[HIPÓTESE]`/GDD §10.2:646).
pub const TICKS_BUFF_COLETA_EFICIENTE: i64 = 150;

/// Recarga de `coleta_eficiente` em ticks (10 s × 30 Hz; `[HIPÓTESE]`/GDD §10.2:646).
pub const RECARGA_COLETA_EFICIENTE_TICKS: i64 = 300;

/// Custo em materiais para construir uma barricada.
pub const CUSTO_BARREIRA_MATERIAIS: i64 = 20;

/// Ticks de canalização necessários para concluir uma barricada (1,5 s a 30 Hz).
pub const TICKS_CONSTRUCAO_BARREIRA: i64 = 45;

/// Pontos de vida de uma barricada recém-construída.
pub const PV_BARREIRA: i64 = 200;

/// Duração de uma barricada em ticks (12 s a 30 Hz).
pub const TICKS_DURACAO_BARREIRA: i64 = 360;

/// Largura da barricada em metros (GDD §10.3/§16: parede de 3 m).
///
/// A barreira é um ponto com PV; a metade desta largura é o raio de bloqueio
/// de passagem (`[HIPÓTESE]` de protótipo, sem orientação de parede).
pub const LARGURA_BARREIRA_M: f64 = 3.0;

/// Custo em materiais para construir uma ponte provisória.
pub const CUSTO_PONTE_MATERIAIS: i64 = 15;

/// Ticks de canalização necessários para concluir uma ponte provisória (1,5 s a 30 Hz).
pub const TICKS_CONSTRUCAO_PONTE: i64 = 45;

/// Pontos de vida de uma ponte recém-construída.
pub const PV_PONTE: i64 = 60;

/// Duração de uma ponte em ticks (45 s a 30 Hz).
pub const TICKS_DURACAO_PONTE: i64 = 1350;

/// Ticks de defesa ininterrupta necessários para um ponto de autogestão (10 s a 30 Hz).
pub const TICKS_AUTOGESTAO_POR_PONTO: i64 = 300;

/// Pontos de autogestão creditados por uma defesa completa de barricada.
pub const PONTOS_AUTOGESTAO_POR_DEFESA: i64 = 1;

/// Número máximo de barricadas ativas por jogador.
pub const MAX_BARREIRAS_POR_JOGADOR: usize = 2;

/// Ticks de exposição à Propaganda necessários para converter um Súdito (4 s a 30 Hz).
pub const TICKS_PROPAGANDA: i64 = 120;

/// Ticks de reversão da conversão de um Súdito após dano de jogador (3 s a 30 Hz).
pub const TICKS_REVERSAO_SUDITO: i64 = 90;

/// Ticks contínuos de presença de Súdito convertido para controlar uma ilha
/// (10 s a 30 Hz; derivação de protótipo, não número canônico).
pub const TICKS_CONTROLE_ILHA: i64 = 300;

/// Peers distintos que devem sinalizar na janela de sincronia cooperativa para
/// iniciar o desafio (`[HIPÓTESE]`/GDD §16.3/§16.4: o MVP/protótipo usa dois
/// jogadores nas duas placas em 5 s; o Módulo de produção mantém três em
/// `modulos/base/regras.cfg`, que o motor ainda não executa).
pub const SINALIZADORES_SINCRONIA: usize = 2;

/// Ticks da janela de sincronia cooperativa (5 s × 30 Hz; `[HIPÓTESE]`/GDD
/// §8/§12/§16.3, protótipo, não cânone): `SINALIZADORES_SINCRONIA` peers
/// distintos devem sinalizar dentro da janela para iniciar o desafio.
pub const TICKS_JANELA_SINCRONIA: u64 = 150;

/// Ticks em que uma tentativa incompleta de sincronia ainda pune a próxima
/// sinalização como entrada escalonada (5 s × 30 Hz; `[HIPÓTESE]`/GDD §7:311).
pub const TICKS_MEMORIA_ESCALONADA: u64 = TICKS_JANELA_SINCRONIA;

/// Dano por segundo do gás lacrimogêneo (`[HIPÓTESE]`/GDD §16.4, critério da
/// Ilha Meio: 8 pontos de dano por segundo).
pub const DANO_GAS_LACRIMOGENEO: i64 = 8;

/// Ticks de exposição contínua ao gás até a expulsão (3 s × 30 Hz;
/// `[HIPÓTESE]`/GDD §16.4).
pub const TICKS_GAS_LACRIMOGENEO: i64 = 90;

/// Décimos de dano de gás por segundo com escudo ativo.
///
/// Deriva de `DANO_GAS_LACRIMOGENEO` e de
/// `RESISTENCIA_CONTINUA_ESCUDO_PERCENT`, ativando a constante antes reservada
/// (`[HIPÓTESE]`/GDD §10.6:691).
pub const GAS_DECIMOS_COM_ESCUDO: i64 =
    DANO_GAS_LACRIMOGENEO * 10 * (100 - RESISTENCIA_CONTINUA_ESCUDO_PERCENT) / 100;

/// Ponto de expulsão da Ilha Meio, 6 m ao sul do conjunto de placas
/// (`[HIPÓTESE]`/protótipo, não cânone; simplificação espacial do MVP).
pub const POSICAO_EXPULSAO_SINCRONIA: (f64, f64) = (0.0, -6.0);

/// Ticks de um ciclo de coleta no ponto da Ilha Inferior (3 s × 30 Hz;
/// `[HIPÓTESE]`/GDD §7.4:1504).
pub const TICKS_CICLO_PONTO_COLETA: i64 = 90;

/// Materiais creditados ao coletor por ciclo completo do ponto
/// (`[HIPÓTESE]`/GDD §7.4:1504).
pub const MATERIAIS_POR_CICLO_PONTO: i64 = 5;

/// Ciclos de estoque do ponto antes de esgotar (`[HIPÓTESE]`/GDD §7.4:1504).
pub const CICLOS_ESTOQUE_PONTO: u8 = 3;

/// Recarga de um ponto esgotado (20 s × 30 Hz; `[HIPÓTESE]`/GDD §7.4:1504).
pub const TICKS_RECARGA_PONTO_COLETA: i64 = 600;

/// Alcance de interação com o ponto de coleta em metros
/// (`[HIPÓTESE]`/protótipo, não cânone; simplificação espacial do MVP).
pub const ALCANCE_PONTO_COLETA_M: f64 = 1.0;

/// Posição fixa do ponto de coleta da Ilha Inferior no espelho local
/// (`[HIPÓTESE]`/protótipo, não cânone).
pub const POSICAO_PONTO_COLETA: (f64, f64) = (-4.0, 4.0);

/// Número de alavancas do Desafio da Ilha Topo (`[HIPÓTESE]`/GDD §16, protótipo).
pub const TOTAL_ALAVANCAS: usize = 3;

/// Alcance de interação com uma alavanca: 2 m (`[HIPÓTESE]`/GDD:917).
pub const ALCANCE_ALAVANCA_M: f64 = 2.0;

/// Janela máxima entre duas alavancas da sequência: 8 s × 30 Hz (`[HIPÓTESE]`/GDD:1502).
pub const TICKS_JANELA_ALAVANCA: u64 = 240;

/// Reinício após alavanca fora de ordem: 2 s × 30 Hz (`[HIPÓTESE]`/GDD:1502).
pub const TICKS_REINICIO_ALAVANCA: u64 = 60;

/// Orçamento total do Desafio da Ilha Topo: 45 s × 30 Hz (`[HIPÓTESE]`/GDD:1502).
pub const TICKS_LIMITE_ALAVANCA: u64 = 1350;

/// Limite de ticks da partida: 20 min a 30 Hz (`[HIPÓTESE]`/protótipo, não cânone).
pub const TICKS_LIMITE_PARTIDA: i64 = 36_000;

/// Ticks por nível de papel material: 30 s a 30 Hz (`[HIPÓTESE]`/protótipo, não cânone).
pub const TICKS_POR_NIVEL: i64 = 900;

/// Nível máximo do protótipo (`[HIPÓTESE]`/GDD §10.1, não cânone).
pub const NIVEL_MAXIMO: u8 = 12;

/// Número máximo de ilhas distintas perdidas antes da dissolução da Comuna
/// (`[HIPÓTESE]`/protótipo, não cânone).
pub const MAX_RECONQUISTAS: usize = 3;

/// Número de Nós de Controle do protótipo (`[HIPÓTESE]` da GDD §6.2, nunca cânone).
pub const TOTAL_NOS: usize = 3;

/// Resistência Ideológica inicial (`[HIPÓTESE]`/derivação de protótipo, não cânone).
pub const RESISTENCIA_INICIAL: i64 = 100;

/// Resistência removida por cada Nó convertido (`[HIPÓTESE]`/protótipo, não cânone).
pub const CONTRIBUICAO_NO: i64 = 30;

/// Teto de dano por Nó (`[HIPÓTESE]`/protótipo, não cânone).
pub const DANO_MAXIMO_NOS: i64 = 20;

/// Piso da Resistência enquanto restar Nó não convertido (`[HIPÓTESE]`, não cânone).
pub const PISO_DANO_COM_NOS: i64 = 10;

/// Ticks de Propaganda para converter um Nó (20 s × 30 Hz; protótipo, não cânone).
pub const TICKS_PROPAGANDA_NO: i64 = 600;

/// Ticks de inatividade de um Nó após dano (20 s × 30 Hz; protótipo, não cânone).
pub const TICKS_INATIVIDADE_NO: i64 = 600;

/// Pulso final que encerra a Resistência (`[HIPÓTESE]`/protótipo, não cânone).
pub const PULSO_FINAL: i64 = 10;

/// Fôlego máximo por jogador: `[HIPÓTESE]` da GDD §10.1, escolha de protótipo, não cânone.
pub const FOLEGO_MAXIMO: i64 = 100;

/// Vida máxima do jogador (`[HIPÓTESE]`, protótipo — ciclo 069, BF-002).
pub const VIDA_MAXIMA: i64 = 100;

/// Ticks de acúmulo para recuperar 1 de vida fora de recurso natural (2%/s; `[HIPÓTESE]`/GDD §10.5).
pub const TICKS_RESILIENCIA_BASE: i64 = 15;

/// Ticks de acúmulo para recuperar 1 de vida junto a ponto de coleta (5%/s; `[HIPÓTESE]`/GDD §10.5).
pub const TICKS_RESILIENCIA_AURA: i64 = 6;

/// Alcance do recurso natural que acelera a resiliência, em metros (`[HIPÓTESE]`/GDD §10.5).
pub const ALCANCE_RECURSO_NATURAL_M: f64 = 4.0;

/// Ticks por +1 Fôlego fora de combate (10/s a 30 Hz): `[HIPÓTESE]`/protótipo, não cânone.
pub const TICKS_REGENERACAO_FORA_COMBATE: i64 = 3;

/// Ticks por +1 Fôlego em combate (5/s a 30 Hz): `[HIPÓTESE]`/protótipo, não cânone.
pub const TICKS_REGENERACAO_COMBATE: i64 = 6;

/// Custo de Fôlego de `atacar_forte`: `[HIPÓTESE]` de protótipo, não cânone.
pub const CUSTO_ATAQUE_FOLEGO: i64 = 30;

/// Dano de `atacar_forte`: `[HIPÓTESE]` de protótipo, não cânone.
pub const DANO_ATAQUE: i64 = 10;

/// Ticks de canalização de `atacar_forte` (1,2 s a 30 Hz; GDD §16.3/§16.4, `[HIPÓTESE]`).
pub const TICKS_CANALIZACAO_ATAQUE_FORTE: i64 = 36;

/// Ticks de recarga de `atacar_forte` (6 s a 30 Hz; GDD §16.3/§16.4, `[HIPÓTESE]`).
pub const RECARGA_ATAQUE_FORTE_TICKS: i64 = 180;

/// Alcance de contato do ataque, em metros: `[HIPÓTESE]`/protótipo, não cânone.
pub const ALCANCE_CONTATO_M: f64 = 2.0;

/// Duração do estado de combate em ticks (3 s a 30 Hz): `[HIPÓTESE]`/protótipo, não cânone.
pub const TICKS_COMBATE: i64 = 90;

/// Pontos de vida de um PNJ defensor: `[HIPÓTESE]`/protótipo (8 dmg/s por 3 s).
pub const PV_PNJ: i64 = 24;

/// Pontos de vida de um defensor de elite (2x o comum; `[HIPÓTESE]`/protótipo,
/// orçamento de poder mínimo da spec 133, não cânone).
pub const PV_PNJ_ELITE: i64 = PV_PNJ * 2;

/// Multiplicador de dano de um defensor de elite (`[HIPÓTESE]`/protótipo).
pub const MULTIPLICADOR_DANO_ELITE: i64 = 2;

/// Dano do PNJ ao jogador: `[HIPÓTESE]`/protótipo, nunca cânone.
pub const DANO_ATAQUE_PNJ: i64 = 8;

/// Ticks entre ataques do PNJ (3 s a 30 Hz): `[HIPÓTESE]`/derivação de protótipo.
pub const TICKS_ATAQUE_PNJ: i64 = 90;

/// Alcance do ataque do PNJ, em metros: derivação de `ALCANCE_CONTATO_M`.
pub const ALCANCE_ATAQUE_PNJ_M: f64 = ALCANCE_CONTATO_M;

/// Efetivo padrão de PNJs do protótipo (`[HIPÓTESE]`/GDD §8.1, não cânone).
pub const TOTAL_PNJS_PADRAO: usize = 4;

/// Raio de presença da penalidade de grupo, em metros: `[HIPÓTESE]` de
/// protótipo (o critério canônico fala em entrar na ilha, GDD §380).
pub const RAIO_PRESENCA_PENALIDADE_M: f64 = 4.0;

/// Ids reservados dos guardas extras da penalidade de grupo (nunca 1–4).
pub const IDS_PENALIDADE_GRUPO: [u64; 4] = [101, 102, 103, 104];

/// Nome alternativo do custo na spec 047 (`[HIPÓTESE]`/protótipo, não cânone).
pub const CUSTO_ATAQUE_FORTE: i64 = CUSTO_ATAQUE_FOLEGO;

/// Nome alternativo do dano na spec 047 (`[HIPÓTESE]`/protótipo, não cânone).
pub const DANO_ATAQUE_FORTE: i64 = DANO_ATAQUE;
/// Custo de Fôlego de `vandalismo` (`[HIPÓTESE]`/protótipo, não cânone).
pub const CUSTO_VANDALISMO_FOLEGO: i64 = 20;

/// Dano de `vandalismo` (`[HIPÓTESE]`/protótipo, não cânone).
pub const DANO_VANDALISMO: i64 = 120;

/// Ticks de silêncio imposto por `vandalismo` (`[HIPÓTESE]`/protótipo, não cânone).
pub const TICKS_SILENCIO_VANDALISMO: i64 = 45;

/// Recarga de `vandalismo` em ticks (`[HIPÓTESE]`/protótipo, não cânone).
pub const RECARGA_VANDALISMO_TICKS: i64 = 210;

/// Custo de Fôlego de `analise_materialista` (`[HIPÓTESE]`/GDD §10.2:554-559, protótipo).
pub const CUSTO_ANALISE_MATERIALISTA: i64 = 20;

/// Alcance de `analise_materialista`, em metros (`[HIPÓTESE]`/protótipo, não cânone).
pub const ALCANCE_ANALISE_MATERIALISTA_M: f64 = 12.0;

/// Duração da marca em ticks (5 s × 30 Hz; `[HIPÓTESE]`/protótipo, não cânone).
pub const TICKS_ANALISE_MATERIALISTA: i64 = 150;

/// Recarga em ticks (15 s × 30 Hz; `[HIPÓTESE]`/protótipo, não cânone).
pub const RECARGA_ANALISE_MATERIALISTA_TICKS: i64 = 450;

/// Bônus percentual de dano à marca (`[HIPÓTESE]`/GDD §10.2:554-559, protótipo).
pub const BONUS_DANO_ANALISE_PERCENT: i64 = 25;

/// Custo de Fôlego de `espalhar_rumores` (`[HIPÓTESE]`/GDD §10.4, protótipo).
pub const CUSTO_RUMORES: i64 = 30;

/// Alcance de `espalhar_rumores` até o ponto destino, em metros (`[HIPÓTESE]`/protótipo).
pub const ALCANCE_RUMORES_M: f64 = 10.0;

/// Raio da área confundida ao redor do destino, em metros (`[HIPÓTESE]`/protótipo).
pub const RAIO_RUMORES_M: f64 = 5.0;

/// Duração da confusão comum em ticks (4 s × 30 Hz; `[HIPÓTESE]`/protótipo).
pub const TICKS_RUMORES: i64 = 120;

/// Duração da confusão em defensor de elite em ticks (2 s × 30 Hz; `[HIPÓTESE]`/protótipo).
pub const TICKS_RUMORES_ELITE: i64 = 60;

/// Recarga de `espalhar_rumores` em ticks (16 s × 30 Hz; `[HIPÓTESE]`/protótipo).
pub const RECARGA_RUMORES_TICKS: i64 = 480;

/// Custo de Fôlego de `greve_geral` (`[HIPÓTESE]`/GDD §10.4, protótipo).
pub const CUSTO_GREVE: i64 = 45;

/// Alcance de `greve_geral` até o ponto destino, em metros (`[HIPÓTESE]`/protótipo).
pub const ALCANCE_GREVE_M: f64 = 25.0;

/// Recarga de `greve_geral` em ticks (120 s × 30 Hz; `[HIPÓTESE]`/protótipo).
pub const RECARGA_GREVE_TICKS: i64 = 3600;

/// Duração da inoperância das defesas em ticks (6 s × 30 Hz; `[HIPÓTESE]`/protótipo).
pub const TICKS_INOPERANTE: i64 = 180;

/// Duração do revelado do conjurador no mapa em ticks (8 s × 30 Hz; `[HIPÓTESE]`/protótipo).
pub const TICKS_REVELADO: i64 = 240;

/// Custo em Fôlego de `carga_piquete` (`[HIPÓTESE]`/GDD §10.6, ciclo 087).
pub const CUSTO_CARGA: i64 = 25;

/// Alcance de `carga_piquete` até o destino, em metros (`[HIPÓTESE]`/GDD §10.6, ciclo 087).
pub const ALCANCE_CARGA_M: f64 = 6.0;

/// Recarga de `carga_piquete` em ticks (12 s × 30 Hz; `[HIPÓTESE]`/GDD §10.6, ciclo 087).
pub const RECARGA_CARGA_TICKS: i64 = 360;

/// Duração da lentidão da Carga de Piquete em ticks (2 s × 30 Hz; `[HIPÓTESE]`/GDD §10.6, ciclo 087).
pub const TICKS_LENTIDAO: i64 = 60;

/// Empurrão da Carga de Piquete, em metros (`[HIPÓTESE]`/GDD §10.6, ciclo 087).
pub const EMPURRAO_CARGA_M: f64 = 2.0;

/// Largura do corredor da Carga de Piquete, em metros (`[HIPÓTESE]`/protótipo, ciclo 087).
pub const LARGURA_CORREDOR_CARGA_M: f64 = 1.5;

/// Fator do limite de `mover` sob lentidão (−15%; `[HIPÓTESE]`/GDD §10.6, ciclo 087).
pub const FATOR_LENTIDAO_MOVIMENTO: f64 = 0.85;

/// Custo de Fôlego do `escambo` (`[HIPÓTESE]`/GDD §10.7, ciclo 096).
pub const CUSTO_ESCAMBO_FOLEGO: i64 = 10;

/// Ouro do time debitado por `escambo` (canônico, GDD §10.7).
pub const CUSTO_ESCAMBO_OURO: i64 = 20;

/// Ouro do time debitado por `monopolio_local` (canônico, GDD §10.7).
pub const CUSTO_MONOPOLIO_OURO: i64 = 30;

/// Custo de Fôlego do `monopolio_local` (`[HIPÓTESE]`/GDD §10.7: 30).
pub const CUSTO_MONOPOLIO_FOLEGO: i64 = 30;

/// Alcance do `monopolio_local` até o ponto de coleta, em metros (GDD §10.7: 10 m).
pub const ALCANCE_MONOPOLIO_M: f64 = 10.0;

/// Duração do monopólio em ticks (8 s × 30 Hz; canônico, GDD §10.7).
pub const DURACAO_MONOPOLIO_TICKS: i64 = 240;

/// Recarga do `monopolio_local` em ticks (18 s × 30 Hz; canônico, GDD §10.7).
pub const RECARGA_MONOPOLIO_TICKS: i64 = 540;

/// Ouro creditado ao time por segundo de monopólio (canônico, GDD §10.7: 5/s).
pub const OURO_MONOPOLIO_POR_SEGUNDO: i64 = 5;

/// Ticks entre créditos de renda do monopólio (1 s a 30 Hz).
const TICKS_MONOPOLIO_CREDITO: i64 = 30;
/// Custo de Fôlego do `rotas_comerciais` (canônico, GDD §10.7: 35).
pub const CUSTO_ROTAS_FOLEGO: i64 = 35;
/// Ticks de canalização do `rotas_comerciais` (2 s × 30 Hz; canônico, GDD §10.7).
pub const TICKS_CANALIZACAO_ROTAS: i64 = 60;
/// Recarga do `rotas_comerciais` em ticks (25 s × 30 Hz; canônico, GDD §10.7).
pub const RECARGA_ROTAS_TICKS: i64 = 750;
/// Alcance da rota até o destino, em metros (canônico, GDD §10.7: 12 m).
pub const ALCANCE_ROTAS_M: f64 = 12.0;
/// Duração da passagem em ticks (20 s × 30 Hz; canônico, GDD §10.7).
pub const DURACAO_ROTAS_TICKS: i64 = 600;
/// Ouro creditado ao time por travessia aliada (canônico, GDD §10.7: 10).
pub const OURO_POR_TRAVESSIA_ROTA: i64 = 10;
/// Travessias aliadas que ainda creditam Ouro (canônico, GDD §10.7: 8).
pub const MAX_TRAVESSIAS_ROTA: u8 = 8;
/// Custo de Fôlego do `boicote_geral` (canônico, GDD §10.7: 45).
pub const CUSTO_BOICOTE_FOLEGO: i64 = 45;
/// Ticks de canalização do `boicote_geral` (1,5 s × 30 Hz; canônico, GDD §10.7).
pub const TICKS_CANALIZACAO_BOICOTE: i64 = 45;
/// Recarga do `boicote_geral` em ticks (120 s × 30 Hz; canônico, GDD §10.7).
pub const RECARGA_BOICOTE_TICKS: i64 = 3600;
/// Duração da janela de boicote em ticks (10 s × 30 Hz; canônico, GDD §10.7).
pub const DURACAO_BOICOTE_TICKS: i64 = 300;
/// Revelação do conjurador do boicote em ticks (5 s × 30 Hz; canônico, GDD §10.7).
pub const TICKS_REVELADO_BOICOTE: i64 = 150;
/// Custo de Fôlego da `oficina_de_campo` (canônico, GDD §10.3: 35).
pub const CUSTO_OFICINA_FOLEGO: i64 = 35;
/// Materiais da `oficina_de_campo` (canônico, GDD §10.3: 20).
pub const CUSTO_OFICINA_MATERIAIS: i64 = 20;
/// Ticks de canalização da `oficina_de_campo` (2 s × 30 Hz; canônico, GDD §10.3).
pub const TICKS_CANALIZACAO_OFICINA: i64 = 60;
/// Alcance da `oficina_de_campo` em metros (canônico, GDD §10.3: 3 m).
pub const ALCANCE_OFICINA_M: f64 = 3.0;
/// Recarga da `oficina_de_campo` em ticks (20 s × 30 Hz; canônico, GDD §10.3).
pub const RECARGA_OFICINA_TICKS: i64 = 600;
/// Duração da banca em ticks (45 s × 30 Hz; canônico, GDD §10.3).
pub const DURACAO_OFICINA_TICKS: i64 = 1350;
/// Raio de atendimento da banca em metros (canônico, GDD §10.3: 5 m).
pub const RAIO_OFICINA_M: f64 = 5.0;
/// Ouro da Bandagem de Lona (canônico, GDD §11.5).
pub const PRECO_BANDAGEM_OURO: i64 = 50;
/// Materiais da Bandagem de Lona (canônico, GDD §11.5).
pub const PRECO_BANDAGEM_MATERIAIS: i64 = 10;
/// Vida restaurada pela Bandagem de Lona (canônico, GDD §11.5).
pub const CURA_BANDAGEM: i64 = 150;
/// Ouro da Alavanca (canônico, GDD §11.5).
pub const PRECO_ALAVANCA_OURO: i64 = 60;
/// Materiais da Alavanca (canônico, GDD §11.5).
pub const PRECO_ALAVANCA_MATERIAIS: i64 = 15;
/// Duração do buff da Alavanca (60 s × 30 Hz; canônico, GDD §11.5).
pub const DURACAO_ALAVANCA_TICKS: i64 = 1800;
/// Bônus de dano a estruturas de desafio da Alavanca (canônico, GDD §11.5: 10%).
pub const BONUS_ALAVANCA_PERCENT: i64 = 10;
/// Ouro da Ração (canônico, GDD §11.5).
pub const PRECO_RACAO_OURO: i64 = 40;
/// Suprimentos da Ração (canônico, GDD §11.5).
pub const PRECO_RACAO_SUPRIMENTOS: i64 = 10;
/// Duração do buff da Ração (60 s × 30 Hz; canônico, GDD §11.5).
pub const DURACAO_RACAO_TICKS: i64 = 1800;

/// Materiais creditados por `escambo_materiais` (canônico, GDD §10.7).
pub const ESCAMBO_MATERIAIS: i64 = 15;

/// Suprimentos creditados por `escambo_suprimentos` (canônico, GDD §10.7).
pub const ESCAMBO_SUPRIMENTOS: i64 = 15;

/// Alcance do posto neutro para `escambo`, em metros (canônico, GDD §10.7).
pub const ALCANCE_ESCAMBO_M: f64 = 3.0;

/// Recarga do `escambo` em ticks (8 s × 30 Hz; `[HIPÓTESE]`/GDD §10.7, ciclo 096).
pub const RECARGA_ESCAMBO_TICKS: i64 = 240;

/// Ouro creditado ao time por abate de PNJ (`[HIPÓTESE]`/GDD §11, ciclo 096).
pub const OURO_POR_ABATE_PNJ: i64 = 12;

/// Custo de Fôlego de `ferramentas_agricolas` (`[HIPÓTESE]`/GDD §10.5, ciclo 088).
pub const CUSTO_FERRAMENTAS_FOLEGO: i64 = 10;

/// Recarga de `ferramentas_agricolas` em ticks (3 s × 30 Hz; `[HIPÓTESE]`/GDD §10.5, ciclo 088).
pub const RECARGA_FERRAMENTAS_TICKS: i64 = 90;

/// Duração da lentidão da Enxada em ticks (2 s × 30 Hz; `[HIPÓTESE]`/GDD §10.5, ciclo 088).
pub const TICKS_LENTIDAO_ENXADA: i64 = 60;

/// Alcance do Delta (Ilha Inferior) ao redor de um Ponto de Coleta, em metros
/// (`[HIPÓTESE]`/protótipo, ciclo 088; adaptação declarada — pontos de coleta
/// só existem na Ilha Inferior).
pub const ALCANCE_DELTA_M: f64 = 15.0;

/// Fator do limite de `mover` com Familiaridade no Delta (+25%; `[HIPÓTESE]`/GDD §10.5, ciclo 088).
pub const FATOR_MOVIMENTO_FAMILIARIDADE: f64 = 1.25;

/// Fator de `mover` sob lentidão com Familiaridade no Delta: o fator base mais
/// 10% da penalidade restante (+10% de resistência; `[HIPÓTESE]`/GDD §10.5,
/// ciclo 088). Derivado do fator base para não duplicar o literal.
pub const FATOR_LENTIDAO_FAMILIARIDADE: f64 =
    FATOR_LENTIDAO_MOVIMENTO + 0.10 * (1.0 - FATOR_LENTIDAO_MOVIMENTO);

/// Custo de Fôlego de `sabotagem_estrutural` (`[HIPÓTESE]`/GDD §10.3, ciclo 089).
pub const CUSTO_SABOTAGEM_FOLEGO: i64 = 45;

/// Custo de Materiais de `sabotagem_estrutural`, debitado só no completion
/// (`[HIPÓTESE]`/GDD §10.3, ciclo 089).
pub const CUSTO_SABOTAGEM_MATERIAIS: i64 = 30;

/// Alcance da `sabotagem_estrutural` até o Nó, em metros
/// (`[HIPÓTESE]`/GDD §10.3, ciclo 089).
pub const ALCANCE_SABOTAGEM_M: f64 = 5.0;

/// Ticks de canalização da `sabotagem_estrutural` (4 s × 30 Hz;
/// `[HIPÓTESE]`/GDD §10.3, ciclo 089).
pub const TICKS_SABOTAGEM: i64 = 120;

/// Recarga de `sabotagem_estrutural` em ticks (100 s × 30 Hz;
/// `[HIPÓTESE]`/GDD §10.3, ciclo 089).
pub const RECARGA_SABOTAGEM_TICKS: i64 = 3000;

/// Inoperância aplicada ao Nó pela `sabotagem_estrutural` (8 s × 30 Hz;
/// `[HIPÓTESE]`/GDD §10.3, ciclo 089).
pub const TICKS_INOPERANCIA_SABOTAGEM: i64 = 240;

/// Custo de Fôlego da `linha_defesa` (`[HIPÓTESE]`/GDD §10.6, ciclo 090).
pub const CUSTO_LINHA_DEFESA_FOLEGO: i64 = 45;

/// Custo de Materiais da `linha_defesa` (`[HIPÓTESE]`/GDD §10.6, ciclo 090).
pub const CUSTO_LINHA_DEFESA_MATERIAIS: i64 = 15;

/// Alcance da `linha_defesa` (comprimento máximo da linha), em metros
/// (`[HIPÓTESE]`/GDD §10.6, ciclo 090).
pub const ALCANCE_LINHA_DEFESA_M: f64 = 8.0;

/// Duração da `linha_defesa` em ticks (8 s × 30 Hz; `[HIPÓTESE]`/GDD §10.6, ciclo 090).
pub const TICKS_DURACAO_LINHA_DEFESA: i64 = 240;

/// Recarga de `linha_defesa` em ticks (105 s × 30 Hz; `[HIPÓTESE]`/GDD §10.6, ciclo 090).
pub const RECARGA_LINHA_DEFESA_TICKS: i64 = 3150;

/// Raio da resistência concedida pela `linha_defesa`, em metros
/// (`[HIPÓTESE]`/protótipo, ciclo 090: o GDD não fixa distância).
pub const RAIO_RESISTENCIA_LINHA_M: f64 = 8.0;

/// Redução percentual de dano a aliados atrás da `linha_defesa`
/// (`[HIPÓTESE]`/GDD §10.6, ciclo 090).
pub const REDUCAO_LINHA_DEFESA_PERCENT: i64 = 20;

/// Custo de Fôlego de `discurso_inspirador` (`[HIPÓTESE]`/GDD §10.2, ciclo 092).
pub const CUSTO_DISCURSO_FOLEGO: i64 = 25;

/// Alcance da aura de moral do `discurso_inspirador`, em metros
/// (`[HIPÓTESE]`/GDD §10.2, ciclo 092).
pub const ALCANCE_DISCURSO_M: f64 = 8.0;

/// Duração da moral em ticks (4 s × 30 Hz; `[HIPÓTESE]`/GDD §10.2, ciclo 092).
pub const TICKS_MORAL: i64 = 120;

/// Recarga de `discurso_inspirador` em ticks (8 s × 30 Hz; `[HIPÓTESE]`/GDD §10.2, ciclo 092).
pub const RECARGA_DISCURSO_TICKS: i64 = 240;

/// Fator do limite de `mover` sob moral (+20%; `[HIPÓTESE]`/GDD §10.2, ciclo 092).
pub const FATOR_MORAL_MOVIMENTO: f64 = 1.2;

/// Custo de Fôlego de `a_revolta` (`[HIPÓTESE]`/GDD §10.5, ciclo 093).
pub const CUSTO_REVOLTA_FOLEGO: i64 = 45;

/// Custo de Suprimentos de `a_revolta` (`[HIPÓTESE]`/GDD §10.5, ciclo 093).
pub const CUSTO_REVOLTA_SUPRIMENTOS: i64 = 20;

/// Recarga de `a_revolta` em ticks (110 s × 30 Hz; `[HIPÓTESE]`/GDD §10.5, ciclo 093).
pub const RECARGA_REVOLTA_TICKS: i64 = 3300;

/// Duração dos paramilitares invocados, em ticks (12 s × 30 Hz; `[HIPÓTESE]`/GDD §10.5, ciclo 093).
pub const TICKS_PARAMILITAR: i64 = 360;

/// Paramilitares invocados por `a_revolta` (`[HIPÓTESE]`/GDD §10.5, ciclo 093).
pub const PARAMILITARES_POR_REVOLTA: usize = 3;

/// Pontos de vida de cada paramilitar (`[HIPÓTESE]`/GDD §10.5, ciclo 093).
pub const PV_PARAMILITAR: i64 = 200;

/// Deslocamento fixo dos paramilitares ao redor do conjurador, em metros
/// (`[HIPÓTESE]`/GDD §10.5, ciclo 093).
pub const OFFSET_PARAMILITAR_M: f64 = 2.0;

/// Custo total de Fôlego do `plano_mestre` (`[HIPÓTESE]`/GDD §10.2, ciclo 094).
///
/// Debitado em duas metades: metade no início da canalização e metade no
/// completion; interromper consome só a primeira (critério do GDD §10.2).
pub const CUSTO_PLANO_FOLEGO: i64 = 40;

/// Alcance do `plano_mestre` até o Nó, em metros (`[HIPÓTESE]`/GDD §10.2, ciclo 094).
pub const ALCANCE_PLANO_M: f64 = 25.0;

/// Ticks de canalização do `plano_mestre` (3 s × 30 Hz; `[HIPÓTESE]`/GDD §10.2, ciclo 094).
pub const TICKS_PLANO: i64 = 90;

/// Recarga de `plano_mestre` em ticks (90 s × 30 Hz; `[HIPÓTESE]`/GDD §10.2, ciclo 094).
pub const RECARGA_PLANO_TICKS: i64 = 2700;

/// Acúmulos máximos de enfraquecimento por Nó (`[HIPÓTESE]`/GDD §10.2, ciclo 094).
pub const MAX_ENFRAQUECIMENTO_NO: u8 = 3;

/// Redução percentual de dano de PNJ por acúmulo de enfraquecimento
/// (`[HIPÓTESE]`/GDD §10.2, ciclo 094: o GDD escopa aos NPCs da ilha; o
/// protótipo não associa PNJ↔ilha, então a redução é global pelo maior
/// acúmulo entre os Nós — adaptação declarada).
pub const REDUCAO_PNJ_POR_ENFRAQUECIMENTO: i64 = 10;

/// Indica se os segmentos `a1→a2` e `b1→b2` se cruzam com interseção
/// **própria** (um ponto de cada lado do outro segmento), por orientação com
/// produto vetorial. Tocar extremos, terminar sobre o outro ou partir dele
/// não conta: o conjurador da `linha_defesa` parte exatamente sobre ela.
///
/// Helper puro da validação de `mover` contra `linha_defesa` (ciclo 090):
/// sem epsilon variável, apenas comparações exatas de sinais.
#[must_use]
pub fn segmentos_se_cruzam(a1: (f64, f64), a2: (f64, f64), b1: (f64, f64), b2: (f64, f64)) -> bool {
    let orientacao = |p: (f64, f64), q: (f64, f64), r: (f64, f64)| {
        (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)
    };
    let d1 = orientacao(b1, b2, a1);
    let d2 = orientacao(b1, b2, a2);
    let d3 = orientacao(a1, a2, b1);
    let d4 = orientacao(a1, a2, b2);
    ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0))
        && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0))
}

/// Nome alternativo da regeneração fora de combate na spec 047 (`[HIPÓTESE]`, não cânone).
pub const FOLEGO_REGENERACAO_FORA: i64 = 10;

/// Nome alternativo da regeneração em combate na spec 047 (`[HIPÓTESE]`, não cânone).
pub const FOLEGO_REGENERACAO_COMBATE: i64 = 5;

/// Custo de Fôlego de `escudo` (`[HIPÓTESE]`/GDD §10.6:687-692, não cânone).
pub const CUSTO_ESCUDO_FOLEGO: i64 = 25;

/// Absorção máxima de `escudo` (`[HIPÓTESE]`/GDD §10.6:690, não cânone).
pub const ABSORCAO_ESCUDO: i64 = 250;

/// Duração da absorção em ticks (5 s × 30 Hz; `[HIPÓTESE]`, não cânone).
pub const TICKS_DURACAO_ESCUDO: i64 = 150;

/// Recarga em ticks (14 s × 30 Hz; `[HIPÓTESE]`/GDD §10.6:687, não cânone).
pub const RECARGA_ESCUDO_TICKS: i64 = 420;

/// Alcance de `escudo`, em metros: si mesmo ou um aliado (`[HIPÓTESE]`).
pub const ALCANCE_ESCUDO_M: f64 = 3.0;

/// Resistência a dano contínuo de gás lacrimogêneo (`[HIPÓTESE]`/GDD §10.6:691).
///
/// Reservada e documentada: o Núcleo não possui dano contínuo, portanto este
/// percentual não é aplicado neste corte (fora da `DoD`).
pub const RESISTENCIA_CONTINUA_ESCUDO_PERCENT: i64 = 15;

/// Custo de Fôlego de `armadilha` (`[HIPÓTESE]`/GDD §10.3:588, não cânone).
pub const CUSTO_ARMADILHA_FOLEGO: i64 = 25;

/// Custo de Materiais de `armadilha` (`[HIPÓTESE]`/GDD §10.3:588, não cânone).
pub const CUSTO_ARMADILHA_MATERIAIS: i64 = 5;

/// Alcance de `armadilha`, em metros (`[HIPÓTESE]`/GDD §10.3:588).
pub const ALCANCE_ARMADILHA_M: f64 = 3.0;

/// Ticks de arme da armadilha (1 s × 30 Hz; `[HIPÓTESE]`/protótipo).
pub const TICKS_ARMAR_ARMADILHA: i64 = 30;

/// Raio de ativação da armadilha, em metros (`[HIPÓTESE]`/GDD §10.3:588).
pub const RAIO_ARMADILHA_M: f64 = 1.0;

/// Ticks de imobilização causada pela armadilha (2 s × 30 Hz; `[HIPÓTESE]`).
pub const TICKS_IMOBILIZACAO_ARMADILHA: i64 = 60;

/// Duração da armadilha em ticks (60 s × 30 Hz; `[HIPÓTESE]`/protótipo).
pub const TICKS_DURACAO_ARMADILHA: i64 = 1800;

/// Número máximo de armadilhas ativas por jogador (`[HIPÓTESE]`/GDD §10.3).
pub const MAX_ARMADILHAS_POR_JOGADOR: usize = 3;

/// Recarga de `armadilha` em ticks (14 s × 30 Hz; `[HIPÓTESE]`/GDD §10.3).
pub const RECARGA_ARMADILHA_TICKS: i64 = 420;

/// Distância máxima de um comando `mover`, em metros.
const LIMITE_MOVIMENTO_M: f64 = 1.0;

/// Lista canônica local ao sim das ações aceitas pelo contrato.
///
/// Referência estável para validação e para consumidores headless.
pub const ACOES_PERMITIDAS: &[&str] = &[
    "mover",
    "sinalizar_sincronia",
    "sinalizar_alavanca",
    "coletar_materiais",
    "coletar_ponto",
    "coleta_eficiente",
    "construir_barreira",
    "atacar_forte",
    "construir_ponte",
    "propaganda",
    "propaganda_no",
    "atacar_no",
    "atacar_pnj",
    "analise_materialista",
    "escudo",
    "armadilha",
    "vandalismo",
    "intentar_critico_ilha_meio",
    "fuga_pelas_sombras",
    "espalhar_rumores",
    "greve_geral",
    "carga_piquete",
    "ferramentas_agricolas",
    "sabotagem_estrutural",
    "linha_defesa",
    "discurso_inspirador",
    "a_revolta",
    "plano_mestre",
    "escambo_materiais",
    "escambo_suprimentos",
    "monopolio_local",
    "rotas_comerciais",
    "boicote_geral",
    "oficina_de_campo",
    "comprar_bandagem",
    "comprar_alavanca",
    "comprar_racao",
];

/// Recusa ao carregar um Módulo externo.
#[derive(Debug, Error)]
pub enum ErroModulo {
    /// Falha de leitura informada pelo chamador (o `sim` não faz I/O).
    #[error("falha ao ler {arquivo}: {fonte}")]
    Leitura {
        /// Arquivo que falhou.
        arquivo: String,
        /// Erro de entrada/saída original.
        fonte: std::io::Error,
    },
    /// Recusa do contrato de compatibilidade.
    #[error("{0}")]
    Compatibilidade(#[from] ErroCompatibilidade),
}

/// Carrega e confere um Módulo externo em memória (`[HIPÓTESE]`, ciclo 095).
///
/// Valida o formato de `module.json`, confere a versão de protocolo e o
/// formato do hash contra o contrato local e só então lê o arquivo de regras
/// pela closure `ler_regras` (o chamador faz o I/O; o `sim` permanece puro),
/// comparando o `content_hash` com o `SHA-256` obtido. Ordem de recusa da spec
/// 011: formato, versão, hash bem formado, regras presentes, igualdade do hash.
///
/// # Errors
///
/// Devolve [`ErroModulo::Leitura`] quando a closure falha e
/// [`ErroModulo::Compatibilidade`] quando o contrato recusa o Módulo.
pub fn carregar_modulo(
    module_json: &str,
    ler_regras: impl FnOnce(&str) -> std::io::Result<Vec<u8>>,
) -> Result<ModuloExterno, ErroModulo> {
    let modulo = insurgencia_contratos::manifesto::validar_modulo(module_json)?;
    // Pré-checagem sem I/O, na ordem da spec 011: versão e formato do hash
    // antes de tocar no arquivo (com o hash declarado, a igualdade é trivial).
    insurgencia_contratos::manifesto::conferir_modulo(
        module_json,
        insurgencia_contratos::PROTOCOL_VERSION,
        Some(&modulo.content_hash),
    )?;
    let regras = ler_regras(&modulo.rules).map_err(|fonte| ErroModulo::Leitura {
        arquivo: modulo.rules.clone(),
        fonte,
    })?;
    let hash = Sha256::digest(&regras);
    let hash_hex = format!("{hash:x}");
    let modulo = insurgencia_contratos::manifesto::conferir_modulo(
        module_json,
        insurgencia_contratos::PROTOCOL_VERSION,
        Some(&hash_hex),
    )?;
    Ok(modulo)
}

/// Código literal estável de um [`ErroModulo`] para a fronteira CLI.
///
/// A mensagem humana (com o erro de SO, quando houver) fica no `Display` de
/// [`ErroModulo`]; aqui só saem tokens estáveis.
#[must_use]
pub fn codigo_erro_modulo(erro: &ErroModulo) -> String {
    match erro {
        ErroModulo::Leitura { .. } => "MODULO_LEITURA".to_owned(),
        ErroModulo::Compatibilidade(erro) => erro.codigo().to_owned(),
    }
}

/// Compara dois pontos sem depender de tolerância de arredondamento.
fn ponto_igual(a: (f64, f64), b: (f64, f64)) -> bool {
    a.0.total_cmp(&b.0).is_eq() && a.1.total_cmp(&b.1).is_eq()
}

/// Indica se `origem` está a até `alcance` metros de `alvo`.
///
/// A comparação usa apenas `hypot` e um limite fixo, sem epsilon variável, para
/// manter o resultado determinístico entre execuções.
fn dentro_do_alcance(origem: (f64, f64), alvo: (f64, f64), alcance: f64) -> bool {
    (origem.0 - alvo.0).hypot(origem.1 - alvo.1) <= alcance
}

/// Distância de um ponto ao segmento origem→destino, com projeção limitada a [0, 1].
fn distancia_ponto_segmento(ponto: (f64, f64), origem: (f64, f64), destino: (f64, f64)) -> f64 {
    let vetor = (destino.0 - origem.0, destino.1 - origem.1);
    let comprimento2 = vetor.0 * vetor.0 + vetor.1 * vetor.1;
    if comprimento2 == 0.0 {
        return (ponto.0 - origem.0).hypot(ponto.1 - origem.1);
    }
    let projecao = (((ponto.0 - origem.0) * vetor.0 + (ponto.1 - origem.1) * vetor.1)
        / comprimento2)
        .clamp(0.0, 1.0);
    (ponto.0 - (origem.0 + projecao * vetor.0)).hypot(ponto.1 - (origem.1 + projecao * vetor.1))
}

/// Nível mínimo exigido por cada ação (`[HIPÓTESE]`/protótipo, não cânone).
///
/// Mapa Q1/W2/E3/R6: ações sem slot permanecem livres (nível 1).
fn nivel_minimo_para_acao(acao: &str) -> u8 {
    match acao {
        "construir_barreira"
        | "construir_ponte"
        | "escudo"
        | "fuga_pelas_sombras"
        | "ferramentas_agricolas"
        | "rotas_comerciais"
        | "oficina_de_campo" => 2,
        "propaganda"
        | "propaganda_no"
        | "analise_materialista"
        | "armadilha"
        | "espalhar_rumores"
        | "carga_piquete"
        | "monopolio_local" => 3,
        "atacar_no"
        | "greve_geral"
        | "sabotagem_estrutural"
        | "linha_defesa"
        | "a_revolta"
        | "plano_mestre"
        | "boicote_geral" => 6,
        _ => 1,
    }
}

/// Indica se a ação exige coordenadas de destino no comando.
///
/// Somente `sinalizar_sincronia`, `sinalizar_alavanca`,
/// `intentar_critico_ilha_meio`, `fuga_pelas_sombras`,
/// `ferramentas_agricolas`, `discurso_inspirador` e `a_revolta` dispensam
/// destino; as outras 24 ações do contrato exigem coordenadas.
#[must_use]
pub fn acao_exige_destino(acao: &str) -> bool {
    !matches!(
        acao,
        "sinalizar_sincronia"
            | "sinalizar_alavanca"
            | "intentar_critico_ilha_meio"
            | "fuga_pelas_sombras"
            | "ferramentas_agricolas"
            | "discurso_inspirador"
            | "a_revolta"
    )
}

/// Ações bloqueadas enquanto o jogador está silenciado (`[HIPÓTESE]`/protótipo).
fn acao_bloqueada_por_silencio(acao: &str) -> bool {
    matches!(
        acao,
        "sinalizar_sincronia"
            | "propaganda"
            | "propaganda_no"
            | "vandalismo"
            | "intentar_critico_ilha_meio"
            | "fuga_pelas_sombras"
            | "greve_geral"
            | "carga_piquete"
            | "sabotagem_estrutural"
            | "linha_defesa"
            | "discurso_inspirador"
            | "a_revolta"
            | "plano_mestre"
            | "escambo_materiais"
            | "escambo_suprimentos"
            | "monopolio_local"
            | "rotas_comerciais"
            | "boicote_geral"
            | "oficina_de_campo"
    )
}

/// Recurso creditado pelo `escambo` (GDD §10.7).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RecursoEscambo {
    /// 15 Materiais por 20 Ouro.
    Materiais,
    /// 15 Suprimentos por 20 Ouro.
    Suprimentos,
}

/// Item tier 1 vendido pela Oficina de Campo (GDD §11.5).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ItemOficina {
    /// Bandagem de Lona: cura imediata.
    Bandagem,
    /// Alavanca: bônus de dano a estruturas de desafio.
    Alavanca,
    /// Ração: acelera a regeneração de vida.
    Racao,
}

impl ItemOficina {
    /// Item correspondente ao token de compra.
    fn do_token(acao: &str) -> Option<Self> {
        match acao {
            "comprar_bandagem" => Some(Self::Bandagem),
            "comprar_alavanca" => Some(Self::Alavanca),
            "comprar_racao" => Some(Self::Racao),
            _ => None,
        }
    }

    /// `(Ouro, Materiais, Suprimentos)` do item (GDD §11.5).
    fn precos(self) -> (i64, i64, i64) {
        match self {
            Self::Bandagem => (PRECO_BANDAGEM_OURO, PRECO_BANDAGEM_MATERIAIS, 0),
            Self::Alavanca => (PRECO_ALAVANCA_OURO, PRECO_ALAVANCA_MATERIAIS, 0),
            Self::Racao => (PRECO_RACAO_OURO, 0, PRECO_RACAO_SUPRIMENTOS),
        }
    }
}

/// Origem do alvo de Nó fixado no jogador.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AcaoNo {
    /// Propaganda em curso; também o padrão quando o alvo é injetado diretamente.
    Propaganda,
    /// Dano aplicado; sozinho, não inicia Propaganda em um Nó intacto.
    Ataque,
}

/// Postura das Ferramentas Agrícolas (`ferramentas_agricolas`; `[HIPÓTESE]`/GDD
/// §10.5, ciclo 088). As duas posturas são mutuamente exclusivas: trocar
/// substitui a anterior de imediato.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PosturaAgricola {
    /// Enxada: ataques básicos aplicados infligem lentidão ao alvo.
    Enxada,
    /// Familiaridade com o Terreno: bônus de movimento no Delta.
    Familiaridade,
}

/// Papel material do jogador (`[HIPÓTESE]`/GDD §10.1 e §10.8:744-759, protótipo).
///
/// São rótulos de papéis materiais, não classes mágicas; nenhuma variante altera
/// dano, custo, alcance, recarga, Fôlego ou desbloqueio neste ciclo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Funcao {
    /// Artesão: papel fixo atribuído na criação do jogador.
    Artesao,
    /// Guerreiro: rótulo material de combate.
    Guerreiro,
    /// Intelectual: rótulo material de Propaganda.
    Intelectual,
    /// Camponês: rótulo material de coleta e construção.
    Campones,
    /// Agitador: rótulo material de mobilização.
    Agitador,
}

impl Funcao {
    /// Nome acentuado do papel para exibição (`[HIPÓTESE]`/protótipo, não cânone).
    #[must_use]
    pub fn nome(self) -> &'static str {
        match self {
            Self::Artesao => "Artesão",
            Self::Guerreiro => "Guerreiro",
            Self::Intelectual => "Intelectual",
            Self::Campones => "Camponês",
            Self::Agitador => "Agitador",
        }
    }
}

impl std::fmt::Display for Funcao {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.nome())
    }
}

/// Estado de um jogador na simulação.
#[derive(Clone, Copy, Debug)]
pub struct Jogador {
    /// Posição no plano `(x, y)`.
    pub posicao: (f64, f64),
    /// Pontos de vida.
    pub vida: i64,
    /// Último sequencial aceito.
    pub seq: i64,
    /// Papel material fixo na criação (`[HIPÓTESE]`/protótipo, não cânone).
    pub funcao: Funcao,
    /// Nível corrente, de 1 a `NIVEL_MAXIMO` (`[HIPÓTESE]`/protótipo, não cânone).
    pub nivel: u8,
    /// Ticks acumulados para o próximo nível (`[HIPÓTESE]`/protótipo, não cânone).
    pub nivel_ticks: i64,
    /// Último identificador de requisição aceito.
    pub request_id: i64,
    /// Materiais acumulados.
    pub materiais: i64,
    /// Suprimentos acumulados.
    pub suprimentos: i64,
    /// Ticks de coleta acumulados no ponto corrente.
    pub coleta_ticks: i64,
    /// Ponto fixado pela coleta corrente.
    pub coleta_ponto: Option<(f64, f64)>,
    /// Ticks de construção acumulados no ponto corrente.
    pub construcao_ticks: i64,
    /// Ponto fixado pela construção corrente.
    pub construcao_ponto: Option<(f64, f64)>,
    /// Pontos de autogestão acumulados por defesas de barricada.
    pub pontos_autogestao: i64,
    /// Ticks de construção de ponte acumulados no ponto corrente.
    pub ponte_ticks: i64,
    /// Ponto fixado pela construção de ponte corrente.
    pub ponte_ponto: Option<(f64, f64)>,
    /// Súdito alvejado pela Propaganda em curso.
    pub propaganda_alvo: Option<u64>,
    /// Nó de Controle alvejado por `propaganda_no` ou `atacar_no`.
    pub no_alvo: Option<u64>,
    no_acao_no: AcaoNo,
    /// Fôlego corrente, limitado a `FOLEGO_MAXIMO` (`[HIPÓTESE]`/protótipo).
    pub folego: i64,
    /// Ticks acumulados para a próxima regeneração de Fôlego (`[HIPÓTESE]`/protótipo).
    pub folego_ticks: i64,
    /// Ticks restantes de combate; a taxa de regeneração muda enquanto for positivo.
    pub combate_ticks: i64,
    /// Ticks restantes de recarga de `analise_materialista` (`[HIPÓTESE]`/protótipo).
    pub analise_recarga_ticks: i64,
    /// Ticks restantes de recarga de `espalhar_rumores` (`[HIPÓTESE]`/protótipo).
    pub rumores_recarga_ticks: i64,
    /// Absorção de dano restante do escudo ativo; zero quando não há escudo.
    pub escudo_pv: i64,
    /// Ticks restantes do escudo ativo; zero quando não há escudo.
    pub escudo_ticks: i64,
    /// Ticks restantes de recarga de `escudo`; zero quando disponível.
    pub escudo_recarga_ticks: i64,
    /// `peer_id` do jogador protegido pelo escudo ativo; `None` quando expirado.
    pub escudo_alvo: Option<u64>,
    /// Equipe do jogador; armadilhas não ativam aliados da mesma equipe.
    pub equipe: u8,
    /// Ticks restantes de recarga de `armadilha`; zero quando disponível.
    pub armadilha_recarga_ticks: i64,
    /// Ticks restantes de imobilização; enquanto positivo, `mover` é ignorado.
    pub imobilizado_ticks: i64,
    /// Ticks restantes de silêncio; bloqueia sinalização, propaganda e vandalismo.
    pub silenciado_ticks: i64,
    /// Ticks restantes de recarga de `vandalismo`; zero quando disponível.
    pub vandalismo_recarga_ticks: i64,
    /// Ticks de canalização acumulados de `atacar_forte`; zero quando parado.
    pub ataque_forte_ticks: i64,
    /// Alvo da canalização de `atacar_forte`; `None` quando parado.
    pub ataque_forte_alvo: Option<u64>,
    /// Ticks restantes de recarga de `atacar_forte`; zero quando disponível.
    pub ataque_forte_recarga_ticks: i64,
    /// Ticks restantes do buff de `coleta_eficiente`; zero quando inativo.
    pub coleta_eficiente_ticks: i64,
    /// Ticks restantes de recarga de `coleta_eficiente`; zero quando disponível.
    pub coleta_eficiente_recarga_ticks: i64,
    /// Ticks restantes de exposição ao gás lacrimogêneo; zero quando limpo
    /// (`[HIPÓTESE]`/GDD §16.4, critério da Ilha Meio).
    pub gas_lacrimogeneo_ticks: i64,
    /// Décimos de dano de gás ainda não convertidos em pontos de vida.
    ///
    /// O acumulador existe para que a redução de 15% do escudo sobre dano
    /// contínuo seja exata sem ponto flutuante (`[HIPÓTESE]`/GDD §10.6:691).
    pub gas_lacrimogeneo_decimos: i64,
    /// Tick em que o jogador registrou o crítico da Ilha Meio; `None` quando
    /// ainda não criticou (`[HIPÓTESE]`, protótipo — ciclo 067, BF-009a).
    pub critico_ilha_meio: Option<i64>,
    /// Ticks restantes de invisibilidade da Fuga pelas Sombras; zero quando visível
    /// (`[HIPÓTESE]`/GDD §10.4, protótipo — ciclo 068, BF-002).
    pub invisivel_ticks: i64,
    /// Ticks restantes de recarga da Fuga pelas Sombras; zero quando disponível.
    pub fuga_recarga_ticks: i64,
    /// Ticks restantes de recarga de `greve_geral` (`[HIPÓTESE]`/protótipo).
    pub greve_recarga_ticks: i64,
    /// Ticks restantes do revelado da Greve Geral no mapa; zero quando não revelado.
    pub revelado_ticks: i64,
    /// Ticks restantes de recarga de `carga_piquete` (`[HIPÓTESE]`/GDD §10.6, ciclo 087).
    pub carga_recarga_ticks: i64,
    /// Ticks restantes de lentidão da Carga de Piquete; zero quando sem lentidão.
    pub lentidao_ticks: i64,
    /// Ticks acumulados de resiliência para a próxima recuperação de vida;
    /// zerado em vida cheia (`[HIPÓTESE]`/GDD §10.5, ciclo 069, BF-002).
    pub resiliencia_ticks: i64,
    /// Postura agrícola corrente; `None` até a primeira troca válida
    /// (`ferramentas_agricolas`; `[HIPÓTESE]`/GDD §10.5, ciclo 088).
    pub postura: Option<PosturaAgricola>,
    /// Ticks restantes de recarga de `ferramentas_agricolas`; zero quando disponível.
    pub ferramentas_recarga_ticks: i64,
    /// Recarga do `escambo` em ticks (`[HIPÓTESE]`/GDD §10.7, ciclo 096).
    pub escambo_recarga_ticks: i64,
    /// Ticks restantes de recarga do `monopolio_local`; zero quando disponível.
    pub monopolio_recarga_ticks: i64,
    /// Ticks de canalização acumulados de `rotas_comerciais` em curso.
    pub rota_ticks: i64,
    /// Destino da rota em canalização; `None` quando inativa.
    pub rota_destino: Option<(f64, f64)>,
    /// Ticks restantes de recarga de `rotas_comerciais`; zero quando disponível.
    pub rota_recarga_ticks: i64,
    /// Ticks de canalização acumulados do `boicote_geral` em curso.
    pub boicote_ticks: i64,
    /// Destino do boicote em canalização; `None` quando inativo.
    pub boicote_destino: Option<(f64, f64)>,
    /// Ticks restantes de recarga do `boicote_geral`; zero quando disponível.
    pub boicote_recarga_ticks: i64,
    /// Ticks de canalização acumulados da `oficina_de_campo` em curso.
    pub oficina_ticks: i64,
    /// Destino da Oficina em canalização; `None` quando inativa.
    pub oficina_destino: Option<(f64, f64)>,
    /// Ticks restantes de recarga da `oficina_de_campo`; zero quando disponível.
    pub oficina_recarga_ticks: i64,
    /// Ticks restantes do buff da Alavanca; zero quando inativo.
    pub alavanca_ticks: i64,
    /// Ticks restantes do buff da Ração; zero quando inativo.
    pub racao_ticks: i64,
    /// Ticks restantes de recarga de `sabotagem_estrutural` (`[HIPÓTESE]`/GDD §10.3, ciclo 089).
    pub sabotagem_recarga_ticks: i64,
    /// Ticks restantes de recarga de `linha_defesa` (`[HIPÓTESE]`/GDD §10.6, ciclo 090).
    pub linha_defesa_recarga_ticks: i64,
    /// Ticks restantes de recarga de `discurso_inspirador` (`[HIPÓTESE]`/GDD §10.2, ciclo 092).
    pub discurso_recarga_ticks: i64,
    /// Ticks restantes de moral do `discurso_inspirador`; zero quando inativa.
    pub moral_ticks: i64,
    /// Ticks restantes de recarga de `a_revolta` (`[HIPÓTESE]`/GDD §10.5, ciclo 093).
    pub revolta_recarga_ticks: i64,
    /// Ticks restantes de recarga de `plano_mestre` (`[HIPÓTESE]`/GDD §10.2, ciclo 094).
    pub plano_recarga_ticks: i64,
    /// Ticks de canalização acumulados do `plano_mestre` em curso.
    pub plano_ticks: i64,
    /// Nó alvo da canalização do `plano_mestre`; `None` quando inativa.
    pub plano_no_alvo: Option<u64>,
    /// Ticks de canalização acumulados da `sabotagem_estrutural` em curso.
    pub sabotagem_ticks: i64,
    /// Nó alvo da canalização de `sabotagem_estrutural`; `None` quando inativa.
    pub sabotagem_no_alvo: Option<u64>,
}

/// Barricada ativa no mundo, identificada por `id`.
#[derive(Clone, Debug)]
pub struct Barreira {
    /// Identificador monotônico da barricada.
    pub id: u64,
    /// `peer_id` do jogador que construiu a barricada.
    pub dono: u64,
    /// Posição no plano `(x, y)`.
    pub posicao: (f64, f64),
    /// Pontos de vida restantes; zero ou menos destrói a barricada.
    pub pv: i64,
    /// Ticks restantes de duração; zero expira a barricada.
    pub ticks_restantes: i64,
    /// Ticks de defesa contínua acumulados no ponto da barricada.
    pub defesa_ticks: i64,
}

/// Ponte provisória ativa no mundo, identificada por `id`.
#[derive(Clone, Debug)]
pub struct Ponte {
    /// Identificador monotônico da ponte.
    pub id: u64,
    /// `peer_id` do jogador que construiu a ponte.
    pub dono: u64,
    /// Posição no plano `(x, y)`.
    pub posicao: (f64, f64),
    /// Pontos de vida restantes; zero ou menos destrói a ponte.
    pub pv: i64,
    /// Ticks restantes de duração; zero expira a ponte.
    pub ticks_restantes: i64,
}

/// Rota Comercial ativa da Aliança Mercantil, identificada por `id`
/// (`[HIPÓTESE]`/GDD §10.7, ciclo 099).
#[derive(Clone, Debug)]
pub struct Rota {
    /// Identificador monotônico da rota.
    pub id: u64,
    /// `peer_id` do jogador que abriu a rota.
    pub dono: u64,
    /// Equipe do dono; só aliados dela creditam travessias.
    pub equipe: u8,
    /// Extremo inicial (posição do conjurador na conclusão).
    pub inicio: (f64, f64),
    /// Extremo final (destino do comando).
    pub fim: (f64, f64),
    /// Ticks restantes de duração; zero remove a rota.
    pub ticks_restantes: i64,
    /// Travessias aliadas já creditadas, saturando em [`MAX_TRAVESSIAS_ROTA`].
    pub travessias: u8,
}

/// Banca de campo do Artesão, identificada por `id`
/// (`[HIPÓTESE]`/GDD §10.3 e §11.5, ciclo 102).
#[derive(Clone, Debug)]
pub struct Oficina {
    /// Identificador monotônico da banca.
    pub id: u64,
    /// `peer_id` de quem ergueu a banca.
    pub dono: u64,
    /// Equipe do dono; só aliados compram.
    pub equipe: u8,
    /// Posição no plano `(x, y)`.
    pub posicao: (f64, f64),
    /// Ticks restantes de duração; zero remove a banca.
    pub ticks_restantes: i64,
}

/// Linha de Defesa ativa do Guerreiro, identificada por `id`
/// (`[HIPÓTESE]`/GDD §10.6, ciclo 090).
#[derive(Clone, Debug)]
pub struct LinhaDefesa {
    /// Identificador monotônico da linha.
    pub id: u64,
    /// `peer_id` do jogador que ergueu a linha.
    pub dono: u64,
    /// Equipe do dono; só aliados dela ganham resistência.
    pub equipe: u8,
    /// Extremo inicial (posição do conjurador na criação).
    pub inicio: (f64, f64),
    /// Extremo final (destino do comando).
    pub fim: (f64, f64),
    /// Sinal do semiplano protegido (produto vetorial, ver `lado_do_segmento`):
    /// −1 = direita do vetor origem→destino (`[HIPÓTESE]`, convenção do protótipo).
    pub lado_protegido: f64,
    /// Ticks restantes de duração; zero remove a linha.
    pub ticks_restantes: i64,
}

/// Paramilitar invocado por `a_revolta`, identificado por `id`
/// (`[HIPÓTESE]`/GDD §10.5, ciclo 093).
#[derive(Clone, Debug)]
pub struct Paramilitar {
    /// Identificador monotônico do paramilitar.
    pub id: u64,
    /// `peer_id` do Camponês que convocou a revolta.
    pub dono: u64,
    /// Equipe do dono; só ataca jogadores de equipe diferente.
    pub equipe: u8,
    /// Posição fixa no plano `(x, y)` (sem deslocamento no protótipo).
    pub posicao: (f64, f64),
    /// Pontos de vida restantes.
    pub pv: i64,
    /// Ticks acumulados até o próximo ataque.
    pub ataque_ticks: i64,
    /// Ticks restantes de existência; zero remove o paramilitar.
    pub ticks_restantes: i64,
}

/// Sinal do semiplano de `ponto` em relação a `inicio→fim` (produto vetorial).
///
/// Positivo à esquerda do vetor, negativo à direita; zero sobre a linha.
#[must_use]
pub fn lado_do_segmento(inicio: (f64, f64), fim: (f64, f64), ponto: (f64, f64)) -> f64 {
    (fim.0 - inicio.0) * (ponto.1 - inicio.1) - (fim.1 - inicio.1) * (ponto.0 - inicio.0)
}

/// Armadilha improvisada ativa no mundo, identificada por `id`.
#[derive(Clone, Debug)]
pub struct Armadilha {
    /// Identificador monotônico da armadilha.
    pub id: u64,
    /// `peer_id` do jogador que armou a armadilha.
    pub dono: u64,
    /// Posição no plano `(x, y)` onde a armadilha foi armada.
    pub posicao: (f64, f64),
    /// Ticks restantes de arme; zero permite a ativação por inimigo.
    pub ticks_armar: i64,
    /// Ticks restantes de duração; zero expira a armadilha.
    pub ticks_restantes: i64,
    /// Ticks restantes de inoperância da Greve Geral; congela arme/duração/gatilho.
    pub inoperante_ticks: i64,
}

/// Súdito inimigo cuja conversão é exercitada pela Propaganda.
#[derive(Clone, Copy, Debug)]
pub struct Sudito {
    /// Identificador determinístico fornecido na injeção.
    pub id: u64,
    /// Posição no plano `(x, y)`.
    pub posicao: (f64, f64),
    /// `true` ao completar a exposição canônica: deixa de atacar e panfleteia.
    pub convertido: bool,
    /// Ticks de exposição acumulados no Súdito.
    pub propaganda_ticks: i64,
    /// Ticks restantes de reversão após dano de jogador.
    pub reversao_ticks: i64,
    /// Ticks restantes de moral do `discurso_inspirador`; enquanto positivo,
    /// a propaganda avança um tick extra por tick (`[HIPÓTESE]`/GDD §10.2, ciclo 092).
    pub moral_ticks: i64,
}

/// Ponto de coleta de recurso da Ilha Inferior.
///
/// Um ciclo exige presença contínua do mesmo coletor a até
/// [`ALCANCE_PONTO_COLETA_M`] do ponto e credita
/// [`MATERIAIS_POR_CICLO_PONTO`] ao fim de [`TICKS_CICLO_PONTO_COLETA`] ticks.
/// O estoque cobre [`CICLOS_ESTOQUE_PONTO`] ciclos; ao esgotar, o ponto fica
/// [`TICKS_RECARGA_PONTO_COLETA`] ticks em recarga. Todos os números são
/// `[HIPÓTESE]`/GDD §7.4, não cânone.
#[derive(Clone, Copy, Debug)]
pub struct PontoDeColeta {
    /// Identificador determinístico do ponto.
    pub id: u64,
    /// Posição fixa no plano `(x, y)`.
    pub posicao: (f64, f64),
    /// Ciclos restantes no estoque, de zero a [`CICLOS_ESTOQUE_PONTO`].
    pub ciclos_restantes: u8,
    /// Ticks restantes da recarga; positivo esgota o ponto.
    pub recarga_ticks: i64,
    /// Ticks de canalização acumulados no ciclo corrente.
    pub ciclo_ticks: i64,
    /// Coletor do ciclo corrente; `None` quando ninguém canaliza.
    pub coletor: Option<u64>,
    /// Ticks restantes do monopólio ativo; zero quando o ponto está livre.
    pub monopolio_ticks: i64,
    /// Jogador que comprou o monopólio; `None` quando o ponto está livre.
    pub monopolio_dono: Option<u64>,
}

/// Ilha cujo controle depende da presença contínua de Súdito da Comuna.
///
/// Sem mapa no protótipo, a presença de qualquer Súdito convertido é global.
#[derive(Clone, Copy, Debug)]
pub struct Ilha {
    /// Identificador determinístico da ilha.
    pub id: u64,
    /// `true` após `TICKS_CONTROLE_ILHA` ticks contínuos de presença.
    pub controlada: bool,
    /// Ticks contínuos de presença acumulados, saturando em `TICKS_CONTROLE_ILHA`.
    pub controle_ticks: i64,
}

/// Alavanca física de um Desafio de Ilha Topo.
///
/// A posição fixa é uma derivação de protótipo (`[HIPÓTESE]`), não um mapa
/// canônico. O jogador precisa estar a até [`ALCANCE_ALAVANCA_M`] da alavanca
/// para acioná-la; a proximidade é a permissão (GDD:917).
#[derive(Clone, Copy, Debug)]
pub struct Alavanca {
    /// Identificador determinístico.
    pub id: u64,
    /// Ilha a que a alavanca pertence.
    pub ilha_id: u64,
    /// Posição fixa no plano `(x, y)`.
    pub posicao: (f64, f64),
}

/// Progresso do Desafio das Três Alavancas de uma ilha.
///
/// Todos os números são `[HIPÓTESE]`/derivação de protótipo (GDD §16:1502).
#[derive(Clone, Debug)]
pub struct DesafioAlavanca {
    /// Ilha dona do desafio.
    pub ilha_id: u64,
    /// Ids das alavancas na ordem correta (crescente por `id`, ordem fixa por
    /// partida no protótipo).
    pub ordem: Vec<u64>,
    /// Quantas alavancas já foram acionadas na ordem, de zero a `ordem.len()`.
    pub progresso: usize,
    /// Ticks desde a última ativação válida; vencer a janela reinicia a sequência.
    pub ticks_janela: u64,
    /// Ticks restantes de bloqueio após um erro.
    pub bloqueado_ticks: u64,
    /// Orçamento total restante; ao zerar, o desafio recomeça do início.
    pub ticks_restantes: u64,
    /// `true` quando a sequência completa foi acionada e a ilha foi capturada.
    pub capturada: bool,
    /// Latch da penalidade de grupo ×2 (GDD §380): guardas extras ativos.
    pub penalidade_ativa: bool,
}

/// Nó de Controle cuja conversão depende de Propaganda canalizada.
///
/// Todos os números e a posição fixa são derivações de protótipo (`[HIPÓTESE]`), não cânone.
#[derive(Clone, Copy, Debug)]
pub struct NoControle {
    /// Identificador determinístico do Nó.
    pub id: u64,
    /// Posição fixa no plano `(x, y)`; simplificação de mapa do protótipo.
    pub posicao: (f64, f64),
    /// `true` ao completar `TICKS_PROPAGANDA_NO` ticks de Propaganda.
    pub convertido: bool,
    /// Ticks de Propaganda acumulados, saturando em `TICKS_PROPAGANDA_NO`.
    pub propaganda_ticks: i64,
    /// Ticks restantes de inatividade após dano (`[HIPÓTESE]`/protótipo).
    pub inativo_ticks: i64,
    /// Acúmulos de enfraquecimento do `plano_mestre` (0..=3; `[HIPÓTESE]`/GDD §10.2, ciclo 094).
    pub enfraquecimento: u8,
}

/// Defensor PNJ na simulação, com cadência de ataque própria.
///
/// Todos os números associados são `[HIPÓTESE]`/derivação de protótipo, não cânone.
#[derive(Clone, Copy, Debug)]
pub struct Pnj {
    /// Identificador determinístico fornecido na injeção.
    pub id: u64,
    /// Posição no plano `(x, y)`.
    pub posicao: (f64, f64),
    /// Pontos de vida restantes; zero inativa o PNJ sem remover a entrada.
    pub pv: i64,
    /// `false` quando os PV chegam a zero; PNJ inativo não ataca nem é alvo.
    pub ativo: bool,
    /// Ticks acumulados até o próximo ataque, em `TICKS_ATAQUE_PNJ`.
    pub ataque_ticks: i64,
    /// Ticks restantes da marca de `analise_materialista`; zero significa sem marca.
    pub marca_ticks: i64,
    /// Ticks restantes de confusão de `espalhar_rumores`; zero significa lúcido.
    pub confuso_ticks: i64,
    /// Defensor de elite: confusão dura metade (GDD §10.4); seeds atuais são comuns.
    pub elite: bool,
    /// Ticks restantes de inoperância da Greve Geral; congela a cadência de ataque.
    pub inoperante_ticks: i64,
    /// Ticks restantes de lentidão da Enxada; enquanto positivo, a cadência
    /// avança em 4 de cada 5 ticks (`[HIPÓTESE]`/GDD §10.5, ciclo 088).
    pub lentidao_ticks: i64,
}

/// Desfecho observável da partida (`[HIPÓTESE]`/protótipo, não cânone).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResultadoPartida {
    /// Autogestão estabelecida pela conversão dos Nós e pelo pulso final.
    Vitoria,
    /// Comuna dissolvida ao atingir o limite de ticks da partida.
    DerrotaPorTempo,
    /// Comuna dissolvida após o limite de ilhas distintas perdidas.
    DerrotaPorReconquista,
}

/// Comando enfileirado por um par para o próximo tick.
#[derive(Clone, Debug)]
pub struct Comando {
    /// Identificador do par que enviou o comando.
    pub peer_id: u64,
    /// Ação solicitada.
    pub acao: String,
    /// Sequencial monotônico do comando.
    pub seq: i64,
    /// Identificador de requisição monotônico do comando.
    pub request_id: i64,
    /// Destino opcional, usado por `mover`, `coletar_materiais`, `coletar_ponto`,
    /// `construir_barreira`, `construir_ponte`, `propaganda`, `escudo` e `armadilha`.
    pub destino: Option<(f64, f64)>,
}

/// Mundo autoritativo com passo fixo de 30 Hz.
#[derive(Debug, Clone)]
pub struct Mundo {
    /// Tick corrente.
    pub tick: i64,
    /// Epoch monotônico gerado pelo servidor.
    pub epoch: i64,
    /// Identificador da partida.
    pub match_id: i64,
    /// Jogadores indexados por `peer_id`.
    pub jogadores: BTreeMap<u64, Jogador>,
    /// Comandos aguardando o próximo tick.
    pub comandos_pendentes: VecDeque<Comando>,
    /// Comandos selecionados para o tick corrente.
    pub comandos_do_tick: Vec<Comando>,
    /// Barricadas ativas indexadas por `id`.
    pub barreiras: BTreeMap<u64, Barreira>,
    /// Próximo identificador de barricada, começando em um.
    pub proxima_barreira_id: u64,
    /// Pontes provisórias ativas indexadas por `id`.
    pub pontes: BTreeMap<u64, Ponte>,
    /// Próximo identificador de ponte, começando em um.
    pub proxima_ponte_id: u64,
    /// Rotas Comerciais ativas indexadas por `id`.
    pub rotas: BTreeMap<u64, Rota>,
    /// Próximo identificador de rota, começando em um.
    pub proxima_rota_id: u64,
    /// Ticks restantes da janela de Boicote Geral; zero quando inativa.
    pub boicote_ticks: i64,
    /// Equipe que abriu o boicote ativo.
    pub boicote_equipe: u8,
    /// Bancas de campo ativas indexadas por `id`.
    pub oficinas: BTreeMap<u64, Oficina>,
    /// Próximo identificador de banca, começando em um.
    pub proxima_oficina_id: u64,
    /// Armadilhas ativas indexadas por `id`, em ordem determinística.
    pub armadilhas: BTreeMap<u64, Armadilha>,
    /// Próximo identificador de armadilha, começando em um.
    pub proxima_armadilha_id: u64,
    /// Linhas de Defesa ativas indexadas por `id`, em ordem determinística.
    pub linhas_defesa: BTreeMap<u64, LinhaDefesa>,
    /// Próximo identificador de linha de defesa, começando em um.
    pub proxima_linha_defesa_id: u64,
    /// Paramilitares invocados por `a_revolta`, indexados por `id`.
    pub paramilitares: BTreeMap<u64, Paramilitar>,
    /// Próximo identificador de paramilitar, começando em um.
    pub proximo_paramilitar_id: u64,
    /// Pontos de coleta da Ilha Inferior indexados por `id`, em ordem determinística.
    pub pontos_coleta: BTreeMap<u64, PontoDeColeta>,
    /// Próximo identificador de ponto de coleta, começando em um.
    pub proximo_ponto_coleta_id: u64,
    /// Súditos indexados por `id`.
    pub suditos: BTreeMap<u64, Sudito>,
    /// PNJs defensores indexados por `id`, em ordem determinística.
    pub pnjs: BTreeMap<u64, Pnj>,
    /// Ilhas indexadas por `id`, em ordem determinística.
    pub ilhas: BTreeMap<u64, Ilha>,
    /// Ids das ilhas distintas que emitiram `ilha_perdida`, em ordem crescente.
    pub ilhas_reconquistadas: BTreeSet<u64>,
    /// Desafios de sincronia cooperativa iniciados no mundo (`[HIPÓTESE]`).
    pub sincronias_iniciadas: u64,
    /// Peers distintos que sinalizaram na janela corrente, em ordem crescente.
    pub sinalizadores_sincronia: BTreeSet<u64>,
    /// Ticks restantes da janela de sincronia; zero quando nenhuma está aberta.
    pub sincronia_ticks_restantes: u64,
    /// Peers da última tentativa de sincronia que expirou incompleta, em ordem
    /// crescente. Alimenta a punição de entrada escalonada (`[HIPÓTESE]`).
    pub sinalizadores_escalonados: BTreeSet<u64>,
    /// Ticks restantes em que uma sinalização ainda conta como entrada
    /// escalonada; zero quando a tentativa incompleta foi esquecida.
    pub escalonada_ticks_restantes: u64,
    /// Nós de Controle indexados por `id`, em ordem determinística.
    pub nos: BTreeMap<u64, NoControle>,
    /// Alavancas do Desafio da Ilha Topo indexadas por `id`, em ordem determinística.
    pub alavancas: BTreeMap<u64, Alavanca>,
    /// Desafios de alavanca indexados por `ilha_id`, em ordem determinística.
    pub desafios_alavanca: BTreeMap<u64, DesafioAlavanca>,
    /// Resistência Ideológica corrente (`[HIPÓTESE]`/protótipo, não cânone).
    pub resistencia_ideologica: i64,
    /// Desfecho da partida; `None` até o pulso final de vitória.
    pub resultado: Option<ResultadoPartida>,
    /// Fila de sinais pendentes em ordem FIFO; não é um histórico completo
    /// dos sinais emitidos.
    pub sinais: VecDeque<String>,
    /// Última recusa aplicada pelo gate de nível no núcleo; não é limpa por
    /// comandos aceitos (`[HIPÓTESE]`/protótipo, não cânone).
    pub ultima_recusa: Option<CodigoRecusa>,
    /// Reserva de Ouro do time (GDD §11; `[HIPÓTESE]`/protótipo, ciclo 096).
    pub ouro: i64,
}

impl Default for Mundo {
    fn default() -> Self {
        Self::new()
    }
}

/// Posições dos três Nós de Controle do espelho local (`[HIPÓTESE]`/protótipo,
/// não cânone). Coincidem com as posições usadas pelos testes de simulação para
/// que a vitória seja alcançável sem depender da engine.
pub const POSICOES_NOS_LOCAIS: [(u64, (f64, f64)); 3] =
    [(1, (0.5, 0.0)), (2, (1.5, 0.0)), (3, (2.5, 0.0))];

/// Posições das três alavancas do espelho local, na vizinhança do ponto de
/// partida do cliente (`[HIPÓTESE]`/protótipo, não cânone). Ficam a mais de
/// [`ALCANCE_ALAVANCA_M`] entre si, para que a alavanca mais próxima seja sempre
/// inequívoca.
pub const POSICOES_ALAVANCAS_LOCAIS: [(u64, (f64, f64)); TOTAL_ALAVANCAS] =
    [(1, (-1.5, -2.36)), (2, (0.0, -1.5)), (3, (1.5, -2.36))];

/// Semeia um espelho local mínimo no `Mundo` (`[HIPÓTESE]`/protótipo, não cânone):
/// quatro ilhas, um Súdito na posição derivada `(0.0, 2.36)`, os três Nós de
/// Controle em `POSICOES_NOS_LOCAIS` e as três alavancas da Ilha Topo em
/// `POSICOES_ALAVANCAS_LOCAIS`.
///
/// Complementa `Mundo::adicionar_ilha`, `Mundo::adicionar_sudito` e
/// `Mundo::adicionar_no` para que o cliente Bevy possa alcançar a vitória sem o
/// mapa completo de 12 ilhas. O estado semeado é refletido por `hash_estado`.
pub fn semear_espelho_local(mundo: &mut Mundo) {
    for id in 1..=4 {
        mundo.adicionar_ilha(id);
    }
    mundo.adicionar_sudito(1, (0.0, 2.36));
    for (id, posicao) in POSICOES_NOS_LOCAIS {
        mundo.adicionar_no(id, posicao);
    }
    for (id, posicao) in POSICOES_ALAVANCAS_LOCAIS {
        mundo.adicionar_alavanca(id, 1, posicao);
    }
    mundo.adicionar_ponto_coleta(1, POSICAO_PONTO_COLETA);
}

impl Mundo {
    /// Cria um mundo zerado, com `epoch` e `match_id` iguais a um.
    #[must_use]
    pub fn new() -> Self {
        Self {
            tick: 0,
            epoch: 1,
            match_id: 1,
            jogadores: BTreeMap::new(),
            comandos_pendentes: VecDeque::new(),
            comandos_do_tick: Vec::new(),
            barreiras: BTreeMap::new(),
            proxima_barreira_id: 1,
            pontes: BTreeMap::new(),
            proxima_ponte_id: 1,
            rotas: BTreeMap::new(),
            proxima_rota_id: 1,
            boicote_ticks: 0,
            boicote_equipe: 0,
            oficinas: BTreeMap::new(),
            proxima_oficina_id: 1,
            armadilhas: BTreeMap::new(),
            proxima_armadilha_id: 1,
            linhas_defesa: BTreeMap::new(),
            proxima_linha_defesa_id: 1,
            paramilitares: BTreeMap::new(),
            proximo_paramilitar_id: 1,
            pontos_coleta: BTreeMap::new(),
            proximo_ponto_coleta_id: 1,
            suditos: BTreeMap::new(),
            pnjs: BTreeMap::new(),
            ilhas: BTreeMap::new(),
            alavancas: BTreeMap::new(),
            desafios_alavanca: BTreeMap::new(),
            ilhas_reconquistadas: BTreeSet::new(),
            sincronias_iniciadas: 0,
            sinalizadores_sincronia: BTreeSet::new(),
            sincronia_ticks_restantes: 0,
            sinalizadores_escalonados: BTreeSet::new(),
            escalonada_ticks_restantes: 0,
            sinais: VecDeque::new(),
            ultima_recusa: None,
            nos: BTreeMap::new(),
            resistencia_ideologica: RESISTENCIA_INICIAL,
            resultado: None,
            ouro: 0,
        }
    }

    /// Adiciona (ou reinicia) um jogador na origem.
    pub fn adicionar_jogador(&mut self, peer_id: u64) {
        self.jogadores.insert(
            peer_id,
            Jogador {
                posicao: (0.0, 0.0),
                vida: VIDA_MAXIMA,
                folego: FOLEGO_MAXIMO,
                folego_ticks: 0,
                combate_ticks: 0,
                analise_recarga_ticks: 0,
                rumores_recarga_ticks: 0,
                escudo_pv: 0,
                escudo_ticks: 0,
                escudo_recarga_ticks: 0,
                escudo_alvo: None,
                equipe: 0,
                armadilha_recarga_ticks: 0,
                imobilizado_ticks: 0,
                silenciado_ticks: 0,
                vandalismo_recarga_ticks: 0,
                ataque_forte_ticks: 0,
                ataque_forte_alvo: None,
                ataque_forte_recarga_ticks: 0,
                coleta_eficiente_ticks: 0,
                coleta_eficiente_recarga_ticks: 0,
                gas_lacrimogeneo_ticks: 0,
                gas_lacrimogeneo_decimos: 0,
                critico_ilha_meio: None,
                invisivel_ticks: 0,
                fuga_recarga_ticks: 0,
                greve_recarga_ticks: 0,
                revelado_ticks: 0,
                carga_recarga_ticks: 0,
                lentidao_ticks: 0,
                resiliencia_ticks: 0,
                postura: None,
                ferramentas_recarga_ticks: 0,
                escambo_recarga_ticks: 0,
                monopolio_recarga_ticks: 0,
                rota_ticks: 0,
                rota_destino: None,
                rota_recarga_ticks: 0,
                boicote_ticks: 0,
                boicote_destino: None,
                boicote_recarga_ticks: 0,
                oficina_ticks: 0,
                oficina_destino: None,
                oficina_recarga_ticks: 0,
                alavanca_ticks: 0,
                racao_ticks: 0,
                sabotagem_recarga_ticks: 0,
                sabotagem_ticks: 0,
                sabotagem_no_alvo: None,
                linha_defesa_recarga_ticks: 0,
                discurso_recarga_ticks: 0,
                moral_ticks: 0,
                revolta_recarga_ticks: 0,
                plano_recarga_ticks: 0,
                plano_ticks: 0,
                plano_no_alvo: None,
                seq: 0,
                request_id: 0,
                funcao: Funcao::Artesao,
                nivel: 1,
                nivel_ticks: 0,
                materiais: 0,
                suprimentos: 0,
                coleta_ticks: 0,
                coleta_ponto: None,
                construcao_ticks: 0,
                construcao_ponto: None,
                pontos_autogestao: 0,
                ponte_ticks: 0,
                ponte_ponto: None,
                propaganda_alvo: None,
                no_alvo: None,
                no_acao_no: AcaoNo::Propaganda,
            },
        );
    }

    /// Remove um jogador pelo `peer_id`.
    pub fn remover_jogador(&mut self, peer_id: u64) {
        self.jogadores.remove(&peer_id);
        // Um `peer_id` fora do mundo não pode continuar contando para a janela
        // nem ser gasado caso o mesmo id se reconecte dentro da memória.
        self.sinalizadores_sincronia.remove(&peer_id);
        self.sinalizadores_escalonados.remove(&peer_id);
    }

    /// Injeta (ou reinicia) um Súdito com `id` e `posicao` determinísticos.
    pub fn adicionar_sudito(&mut self, id: u64, posicao: (f64, f64)) {
        self.suditos.insert(
            id,
            Sudito {
                id,
                posicao,
                convertido: false,
                propaganda_ticks: 0,
                reversao_ticks: 0,
                moral_ticks: 0,
            },
        );
    }

    /// Injeta (ou reinicia) um PNJ com `id` e `posicao` determinísticos.
    pub fn adicionar_pnj(&mut self, id: u64, posicao: (f64, f64)) {
        self.inserir_pnj(id, posicao, false);
    }

    /// Injeta (ou reinicia) um PNJ de elite com `id` e `posicao` determinísticos.
    ///
    /// Defensor de elite resiste à metade da confusão de `espalhar_rumores`
    /// (GDD §10.4; `TICKS_RUMORES_ELITE`). A composição de quem é elite é do
    /// chamador (autorizada pelo SWE em 2026-12-22).
    pub fn adicionar_pnj_elite(&mut self, id: u64, posicao: (f64, f64)) {
        self.inserir_pnj(id, posicao, true);
    }

    /// Insere um PNJ reiniciando o estado, com a marca de elite opcional.
    fn inserir_pnj(&mut self, id: u64, posicao: (f64, f64), elite: bool) {
        self.pnjs.insert(
            id,
            Pnj {
                id,
                posicao,
                pv: if elite { PV_PNJ_ELITE } else { PV_PNJ },
                ativo: true,
                ataque_ticks: 0,
                marca_ticks: 0,
                confuso_ticks: 0,
                elite,
                inoperante_ticks: 0,
                lentidao_ticks: 0,
            },
        );
    }

    /// Aplica dano a um jogador, debitando primeiro a absorção do escudo ativo.
    ///
    /// `dano` não positivo ou `peer_id` inexistente não altera o estado. O dano
    /// excedente reduz a vida com piso zero; o escudo só absorve enquanto
    /// `escudo_ticks > 0` e ainda resta `escudo_pv`.
    ///
    /// Retorna o total absorvido pelo escudo nesta chamada. O retorno é zero quando
    /// o dano não é positivo, o jogador não existe ou não há escudo ativo; o dano
    /// restante já foi debitado da vida antes do retorno.
    pub fn aplicar_dano_a_jogador(&mut self, peer_id: u64, dano: i64) -> i64 {
        if dano <= 0 {
            return 0;
        }
        // Linha de Defesa aliada: 20% de resistência antes da absorção do escudo
        // (calculada antes do empréstimo mutável do jogador).
        let reducao = self.reducao_linha_defesa(peer_id);
        let Some(jogador) = self.jogadores.get_mut(&peer_id) else {
            return 0;
        };
        let dano = if reducao > 0 {
            dano - dano.saturating_mul(reducao) / 100
        } else {
            dano
        };
        let absorvido = if jogador.escudo_ticks > 0 {
            jogador.escudo_pv.min(dano).max(0)
        } else {
            0
        };
        jogador.escudo_pv = jogador.escudo_pv.saturating_sub(absorvido).max(0);
        jogador.vida = jogador.vida.saturating_sub(dano - absorvido).max(0);
        // Dano cancela a canalização da Sabotagem sem consumir Materiais (GDD §10.3)
        // e do Plano Mestre (a metade já consumida permanece, GDD §10.2).
        jogador.sabotagem_ticks = 0;
        jogador.sabotagem_no_alvo = None;
        jogador.plano_ticks = 0;
        jogador.plano_no_alvo = None;
        jogador.rota_ticks = 0;
        jogador.rota_destino = None;
        jogador.boicote_ticks = 0;
        jogador.boicote_destino = None;
        jogador.oficina_ticks = 0;
        jogador.oficina_destino = None;
        // Dano também cancela a canalização do Ataque Forte (GDD §16.4).
        jogador.ataque_forte_ticks = 0;
        jogador.ataque_forte_alvo = None;
        absorvido
    }

    /// Aplica dano de jogador a um PNJ, inativando-o ao zerar os PV.
    ///
    /// Dano não positivo ou `id` inexistente não altera o estado. A entrada
    /// permanece no mapa após a morte; o retorno é `true` somente na transição
    /// para inativo nesta chamada.
    pub fn aplicar_dano_a_pnj(&mut self, id: u64, dano: i64) -> bool {
        if dano <= 0 {
            return false;
        }
        let Some(pnj) = self.pnjs.get_mut(&id) else {
            return false;
        };
        // `[HIPÓTESE]`/GDD §10.2:554-559: +25% inteiro somente com marca ativa.
        let dano_com_bonus = if pnj.marca_ticks > 0 {
            dano.saturating_add(dano.saturating_mul(BONUS_DANO_ANALISE_PERCENT) / 100)
        } else {
            dano
        };
        pnj.pv = pnj.pv.saturating_sub(dano_com_bonus).max(0);
        if pnj.pv == 0 && pnj.ativo {
            pnj.ativo = false;
            return true;
        }
        false
    }

    /// Insere (ou reinicia) uma ilha com progresso de controle zerado.
    pub fn adicionar_ilha(&mut self, id: u64) {
        self.ilhas.insert(
            id,
            Ilha {
                id,
                controlada: false,
                controle_ticks: 0,
            },
        );
    }

    /// Insere (ou reinicia) um Nó com progresso zerado na posição fixa informada.
    /// Insere um ponto de coleta da Ilha Inferior com estoque cheio.
    pub fn adicionar_ponto_coleta(&mut self, id: u64, posicao: (f64, f64)) {
        self.pontos_coleta.insert(
            id,
            PontoDeColeta {
                id,
                posicao,
                ciclos_restantes: CICLOS_ESTOQUE_PONTO,
                recarga_ticks: 0,
                ciclo_ticks: 0,
                coletor: None,
                monopolio_ticks: 0,
                monopolio_dono: None,
            },
        );
        self.proximo_ponto_coleta_id = self.proximo_ponto_coleta_id.max(id.saturating_add(1));
    }

    pub fn adicionar_no(&mut self, id: u64, posicao: (f64, f64)) {
        self.nos.insert(
            id,
            NoControle {
                id,
                posicao,
                convertido: false,
                propaganda_ticks: 0,
                inativo_ticks: 0,
                enfraquecimento: 0,
            },
        );
    }

    /// Insere uma alavanca e, ao completar [`TOTAL_ALAVANCAS`] na mesma ilha,
    /// cria o desafio correspondente com a ordem crescente de `id`.
    ///
    /// Chamadas repetidas para uma ilha que já tem desafio não reiniciam o
    /// progresso; a alavanca extra apenas entra no mapa `alavancas`.
    pub fn adicionar_alavanca(&mut self, id: u64, ilha_id: u64, posicao: (f64, f64)) {
        self.alavancas.insert(
            id,
            Alavanca {
                id,
                ilha_id,
                posicao,
            },
        );
        if self.desafios_alavanca.contains_key(&ilha_id) {
            return;
        }
        let mut ordem: Vec<u64> = self
            .alavancas
            .values()
            .filter(|alavanca| alavanca.ilha_id == ilha_id)
            .map(|alavanca| alavanca.id)
            .collect();
        ordem.sort_unstable();
        if ordem.len() < TOTAL_ALAVANCAS {
            return;
        }
        ordem.truncate(TOTAL_ALAVANCAS);
        self.desafios_alavanca.insert(
            ilha_id,
            DesafioAlavanca {
                ilha_id,
                ordem,
                progresso: 0,
                ticks_janela: 0,
                bloqueado_ticks: 0,
                ticks_restantes: TICKS_LIMITE_ALAVANCA,
                capturada: false,
                penalidade_ativa: false,
            },
        );
    }

    /// Retorna a alavanca mais próxima de `posicao` dentro de [`ALCANCE_ALAVANCA_M`].
    ///
    /// Desempata pelo menor `id` para permanecer determinístico. Retorna
    /// `(id da alavanca, id da ilha)`.
    #[must_use]
    pub fn alavanca_mais_proxima(&self, posicao: (f64, f64)) -> Option<(u64, u64)> {
        self.alavancas
            .values()
            .filter_map(|alavanca| {
                let distancia =
                    (alavanca.posicao.0 - posicao.0).hypot(alavanca.posicao.1 - posicao.1);
                (distancia <= ALCANCE_ALAVANCA_M).then_some((
                    distancia,
                    alavanca.id,
                    alavanca.ilha_id,
                ))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(_, id, ilha_id)| (id, ilha_id))
    }

    /// Aplica dano de jogador a um Súdito, iniciando ou reiniciando a reversão.
    ///
    /// Dano não positivo ou `id` inexistente não altera o estado. Cada dano
    /// reinicia a contagem de `TICKS_REVERSAO_SUDITO`.
    pub fn aplicar_dano_a_sudito(&mut self, id: u64, dano: i64) {
        if dano <= 0 {
            return;
        }
        let Some(sudito) = self.suditos.get_mut(&id) else {
            return;
        };
        sudito.reversao_ticks = TICKS_REVERSAO_SUDITO;
    }

    /// Decrementa em um tick a janela de sincronia, quando aberta.
    ///
    /// Uma janela que expira com menos de `SINALIZADORES_SINCRONIA`
    /// sinalizadores distintos guarda a tentativa incompleta em
    /// `sinalizadores_escalonados`: a próxima sinalização dentro de
    /// `TICKS_MEMORIA_ESCALONADA` é tratada como entrada escalonada e recebe
    /// gás lacrimogêneo (`[HIPÓTESE]`/GDD §7:311).
    fn avancar_sincronias(&mut self) {
        // A memória decresce antes de a janela expirar para que a tentativa
        // gravada neste mesmo tick não perca um tick de validade.
        if self.escalonada_ticks_restantes > 0 {
            self.escalonada_ticks_restantes -= 1;
            if self.escalonada_ticks_restantes == 0 {
                self.sinalizadores_escalonados.clear();
            }
        }
        if self.sincronia_ticks_restantes > 0 {
            self.sincronia_ticks_restantes -= 1;
            if self.sincronia_ticks_restantes == 0 {
                if self.sinalizadores_sincronia.is_empty() {
                    self.sinalizadores_escalonados.clear();
                    self.escalonada_ticks_restantes = 0;
                } else {
                    self.sinalizadores_escalonados
                        .clone_from(&self.sinalizadores_sincronia);
                    self.escalonada_ticks_restantes = TICKS_MEMORIA_ESCALONADA;
                }
                self.sinalizadores_sincronia.clear();
            }
        }
    }

    /// Aplica gás lacrimogêneo a cada peer da tentativa escalonada.
    ///
    /// O dano é debitado uma vez por segundo por `avancar_gas`; a expulsão
    /// ocorre ao fim dos `TICKS_GAS_LACRIMOGENEO` de exposição contínua.
    fn aplicar_gas_lacrimogeneo(&mut self) {
        for peer_id in &self.sinalizadores_escalonados {
            if let Some(jogador) = self.jogadores.get_mut(peer_id) {
                jogador.gas_lacrimogeneo_ticks = TICKS_GAS_LACRIMOGENEO;
                jogador.gas_lacrimogeneo_decimos = 0;
            }
        }
        self.sinalizadores_escalonados.clear();
        self.escalonada_ticks_restantes = 0;
        self.sinais
            .push_back(format!("gas_lacrimogeneo:{}", self.tick));
    }

    /// Debita um segundo de gás e expulsa quem completou a exposição.
    ///
    /// O dano passa pela rota única `aplicar_dano_a_jogador`, portanto o escudo
    /// absorve normalmente; a resistência contínua de 15% é aplicada antes, em
    /// décimos, para não introduzir ponto flutuante (`[HIPÓTESE]`). A
    /// resistência depende de o escudo estar erguido (`escudo_ticks > 0`), não
    /// de ainda restar `escudo_pv`: o gás é amortecido pela barreira, e a
    /// absorção do dano restante continua limitada ao PV do escudo.
    fn avancar_gas(&mut self) {
        let expostos: Vec<u64> = self
            .jogadores
            .iter()
            .filter(|(_, jogador)| jogador.gas_lacrimogeneo_ticks > 0)
            .map(|(&peer_id, _)| peer_id)
            .collect();
        for peer_id in expostos {
            let (aplicar_dano, expulsar) = {
                let Some(jogador) = self.jogadores.get_mut(&peer_id) else {
                    continue;
                };
                let segundo = jogador.gas_lacrimogeneo_ticks % 30 == 0;
                if segundo {
                    let decimos = if jogador.escudo_ticks > 0 {
                        GAS_DECIMOS_COM_ESCUDO
                    } else {
                        DANO_GAS_LACRIMOGENEO * 10
                    };
                    jogador.gas_lacrimogeneo_decimos += decimos;
                }
                let dano = jogador.gas_lacrimogeneo_decimos / 10;
                jogador.gas_lacrimogeneo_decimos %= 10;
                jogador.gas_lacrimogeneo_ticks -= 1;
                (dano, jogador.gas_lacrimogeneo_ticks == 0)
            };
            if aplicar_dano > 0 {
                self.aplicar_dano_a_jogador(peer_id, aplicar_dano);
            }
            if expulsar {
                if let Some(jogador) = self.jogadores.get_mut(&peer_id) {
                    jogador.posicao = POSICAO_EXPULSAO_SINCRONIA;
                    jogador.gas_lacrimogeneo_decimos = 0;
                }
                self.sinais
                    .push_back(format!("expulsao:{peer_id}:{}", self.tick));
            }
        }
    }

    /// Decrementa em um tick o silêncio e a recarga de vandalismo de cada jogador.
    fn avancar_vandalismos(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.silenciado_ticks = jogador.silenciado_ticks.saturating_sub(1).max(0);
            jogador.vandalismo_recarga_ticks =
                jogador.vandalismo_recarga_ticks.saturating_sub(1).max(0);
        }
    }

    /// Decrementa em um tick o buff e a recarga de `coleta_eficiente`.
    fn avancar_coleta_eficiente(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.coleta_eficiente_ticks =
                jogador.coleta_eficiente_ticks.saturating_sub(1).max(0);
            jogador.coleta_eficiente_recarga_ticks = jogador
                .coleta_eficiente_recarga_ticks
                .saturating_sub(1)
                .max(0);
        }
    }

    /// Registra o sinal de um par na janela corrente de sincronia.
    ///
    /// A primeira sinalização com a janela zerada abre uma nova janela e
    /// descarta os sinais anteriores. `SINALIZADORES_SINCRONIA` peers distintos
    /// na mesma janela iniciam o desafio, emitem o sinal e reiniciam a janela.
    /// Se houver uma tentativa incompleta recente, a sinalização é uma entrada
    /// escalonada: todos os participantes e o retardatário recebem gás e nada é
    /// contado (`[HIPÓTESE]`/GDD §7:311 e §16.4, critério da Ilha Meio).
    fn registrar_sinalizacao_sincronia(&mut self, peer_id: u64) {
        // Peer inexistente ou sem vida não sinaliza, como em
        // `aplicar_sinalizar_alavanca`; sem esta guarda um peer já derrotado
        // poderia disparar o gás da entrada escalonada.
        if self
            .jogadores
            .get(&peer_id)
            .is_none_or(|jogador| jogador.vida <= 0)
        {
            return;
        }
        // Sinalizar quebra a Fuga pelas Sombras (GDD §10.4) — só depois do
        // guarda de peer vivo, para sinalização recusada não quebrar.
        if let Some(jogador) = self.jogadores.get_mut(&peer_id) {
            jogador.invisivel_ticks = 0;
        }
        if self.escalonada_ticks_restantes > 0 {
            self.sinalizadores_escalonados.insert(peer_id);
            self.aplicar_gas_lacrimogeneo();
            self.sinalizadores_sincronia.clear();
            self.sincronia_ticks_restantes = 0;
            return;
        }
        if self.sincronia_ticks_restantes == 0 {
            self.sincronia_ticks_restantes = TICKS_JANELA_SINCRONIA;
            self.sinalizadores_sincronia.clear();
        }
        self.sinalizadores_sincronia.insert(peer_id);
        if self.sinalizadores_sincronia.len() >= SINALIZADORES_SINCRONIA {
            self.sincronias_iniciadas += 1;
            self.sinais
                .push_back(format!("sincronia_iniciada:{}", self.tick));
            self.sincronia_ticks_restantes = 0;
            self.sinalizadores_sincronia.clear();
        }
    }

    /// Decrementa em um tick as reversões em curso, em ordem estável de `id`.
    fn avancar_reversoes(&mut self) {
        let em_reversao: Vec<u64> = self
            .suditos
            .iter()
            .filter(|(_, sudito)| sudito.reversao_ticks > 0)
            .map(|(&id, _)| id)
            .collect();
        for id in em_reversao {
            self.avancar_reversao(id);
        }
    }

    /// Avança a reversão de um Súdito, concluindo-a quando a contagem zera.
    fn avancar_reversao(&mut self, id: u64) {
        let Some(sudito) = self.suditos.get_mut(&id) else {
            return;
        };
        sudito.reversao_ticks -= 1;
        if sudito.reversao_ticks == 0 && sudito.convertido {
            sudito.convertido = false;
            sudito.propaganda_ticks = 0;
        }
    }

    /// Aplica dano a uma barricada, removendo-a se os PV chegam a zero ou menos.
    ///
    /// Retorna `true` quando a barricada foi removida e `false` quando o `id`
    /// não existe ou a barricada permanece viva.
    pub fn aplicar_dano_a_barreira(&mut self, id: u64, dano: i64) -> bool {
        if dano <= 0 {
            return false;
        }
        let mut destruida = false;
        if let Some(barreira) = self.barreiras.get_mut(&id) {
            barreira.pv = barreira.pv.saturating_sub(dano);
            destruida = barreira.pv <= 0;
        }
        if destruida {
            self.barreiras.remove(&id);
        }
        destruida
    }

    /// Aplica dano a uma ponte, removendo-a se os PV chegam a zero ou menos.
    ///
    /// Retorna `true` quando a ponte foi removida e `false` quando o `id`
    /// não existe ou a ponte permanece viva.
    pub fn aplicar_dano_a_ponte(&mut self, id: u64, dano: i64) -> bool {
        if dano <= 0 {
            return false;
        }
        let mut destruida = false;
        if let Some(ponte) = self.pontes.get_mut(&id) {
            ponte.pv = ponte.pv.saturating_sub(dano);
            destruida = ponte.pv <= 0;
        }
        if destruida {
            self.pontes.remove(&id);
        }
        destruida
    }

    /// Enfileira um comando para o próximo tick.
    pub fn agendar_comando(&mut self, comando: Comando) {
        self.comandos_pendentes.push_back(comando);
    }

    /// Avança um tick nas fases `prepare`, `skills`, `defesa`, `ataque_pnjs`,
    /// `controle_ilhas`, `vitoria` e `finish`; a derrota é avaliada após o incremento.
    /// `avancar_armadilhas`, `avancar_sincronias`, `avancar_coleta_eficiente` e
    /// `avancar_vandalismos` rodam antes de `fase_skills`.
    pub fn avancar_tick(&mut self) {
        let convertidos_no_inicio = self.nos.values().filter(|no| no.convertido).count();
        self.fase_prepare();
        self.avancar_analises_materialistas();
        self.avancar_escudos();
        self.avancar_armadilhas();
        self.avancar_fuga_sombras();
        self.avancar_carga_piquete();
        self.avancar_ferramentas_agricolas();
        self.avancar_sabotagens();
        self.avancar_linhas_defesa();
        self.avancar_discurso();
        self.avancar_paramilitares();
        self.avancar_planos();
        self.avancar_sincronias();
        self.avancar_gas();
        self.avancar_vandalismos();
        self.avancar_coleta_eficiente();
        self.avancar_desafios_alavanca();
        self.avancar_ataques_fortes();
        self.fase_skills();
        self.fase_defesa();
        self.fase_ataque_pnjs();
        self.fase_controle_ilhas();
        self.fase_vitoria(convertidos_no_inicio);
        self.fase_finish();
        self.avancar_reversoes();
        self.tick += 1;
        self.fase_derrota();
    }

    /// Seleciona os comandos pendentes e esvazia a fila de entrada.
    fn fase_prepare(&mut self) {
        self.comandos_do_tick = self.comandos_pendentes.drain(..).collect();
    }

    /// Aplica os comandos selecionados ao estado dos jogadores.
    #[expect(clippy::too_many_lines, reason = "28 ações em ordem fixa no tick")]
    fn fase_skills(&mut self) {
        let mut coleta_avancada: BTreeSet<u64> = BTreeSet::new();
        let mut ativacoes_coleta: BTreeSet<u64> = BTreeSet::new();
        let mut construcao_avancada: BTreeSet<u64> = BTreeSet::new();
        self.avancar_construcoes_automaticas(&mut construcao_avancada);
        let mut construcao_ponte_avancada: BTreeSet<u64> = BTreeSet::new();
        self.avancar_construcoes_ponte_automaticas(&mut construcao_ponte_avancada);
        let mut propaganda_avancada: BTreeSet<u64> = BTreeSet::new();
        self.avancar_propagandas_automaticas(&mut propaganda_avancada);
        let mut propaganda_no_avancada: BTreeSet<u64> = BTreeSet::new();
        self.avancar_propagandas_no_automaticas(&mut propaganda_no_avancada);
        let mut ataque_no_avancado: BTreeSet<u64> = BTreeSet::new();
        let mut atacantes_pnj_avancado: BTreeSet<u64> = BTreeSet::new();
        let comandos = std::mem::take(&mut self.comandos_do_tick);
        let mut ataques_realizados: BTreeSet<u64> = BTreeSet::new();
        let mut analises_realizadas: BTreeSet<u64> = BTreeSet::new();
        let mut rumores_realizados: BTreeSet<u64> = BTreeSet::new();
        let mut greves_realizadas: BTreeSet<u64> = BTreeSet::new();
        let mut cargas_realizadas: BTreeSet<u64> = BTreeSet::new();
        let mut ferramentas_realizadas: BTreeSet<u64> = BTreeSet::new();
        let mut sabotagens_realizadas: BTreeSet<u64> = BTreeSet::new();
        let mut linhas_defesa_realizadas: BTreeSet<u64> = BTreeSet::new();
        let mut discursos_realizados: BTreeSet<u64> = BTreeSet::new();
        let mut revoltas_realizadas: BTreeSet<u64> = BTreeSet::new();
        let mut planos_realizados: BTreeSet<u64> = BTreeSet::new();
        let mut escambos_realizados: BTreeSet<u64> = BTreeSet::new();
        let mut monopolios_realizados: BTreeSet<u64> = BTreeSet::new();
        let mut rotas_realizadas: BTreeSet<u64> = BTreeSet::new();
        let mut boicotes_realizados: BTreeSet<u64> = BTreeSet::new();
        let mut oficinas_realizadas: BTreeSet<u64> = BTreeSet::new();
        let mut compras_realizadas: BTreeSet<u64> = BTreeSet::new();
        let mut escudos_realizados: BTreeSet<u64> = BTreeSet::new();
        let mut armadilhas_realizadas: BTreeSet<u64> = BTreeSet::new();
        let mut vandalismos_realizados: BTreeSet<u64> = BTreeSet::new();
        let mut criticos_realizados: BTreeSet<u64> = BTreeSet::new();
        let mut fugas_realizadas: BTreeSet<u64> = BTreeSet::new();

        for comando in &comandos {
            let mut atualizar_monotonicos = true;
            // O gate de nível também vale no núcleo: a validação isolada não
            // impede um chamador de enfileirar diretamente um comando acima do
            // nível do jogador. O comando recusado não executa e não atualiza
            // `seq`/`request_id`, portanto não é considerado aceito.
            let Some(jogador) = self.jogadores.get(&comando.peer_id) else {
                continue;
            };
            if jogador.nivel < nivel_minimo_para_acao(&comando.acao) {
                self.ultima_recusa = Some(CodigoRecusa::AcaoBloqueada);
                continue;
            }
            if jogador.silenciado_ticks > 0 && acao_bloqueada_por_silencio(&comando.acao) {
                self.ultima_recusa = Some(CodigoRecusa::AcaoBloqueada);
                continue;
            }
            // Imobilizado não se move: nem a posição nem os monotônicos avançam.
            if comando.acao == "mover"
                && self
                    .jogadores
                    .get(&comando.peer_id)
                    .is_some_and(|jogador| jogador.imobilizado_ticks > 0)
            {
                continue;
            }
            if comando.acao == "mover" {
                let travessia = self
                    .jogadores
                    .get(&comando.peer_id)
                    .map(|jogador| (jogador.posicao, jogador.equipe))
                    .zip(comando.destino);
                if let Some(((origem, equipe), destino)) = travessia {
                    if !ponto_igual(destino, origem) {
                        self.creditar_travessias(equipe, origem, destino);
                    }
                }
                if let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) {
                    if let Some(destino) = comando.destino {
                        if !ponto_igual(destino, jogador.posicao) {
                            jogador.coleta_ticks = 0;
                            jogador.coleta_ponto = None;
                            jogador.construcao_ticks = 0;
                            jogador.construcao_ponto = None;
                            jogador.ponte_ticks = 0;
                            jogador.ponte_ponto = None;
                            if let Some(id) = jogador.propaganda_alvo.take() {
                                if let Some(sudito) = self.suditos.get_mut(&id) {
                                    sudito.propaganda_ticks = 0;
                                }
                            }
                            jogador.no_alvo = None;
                            // Mover cancela a canalização da Sabotagem (GDD §10.3)
                            // e do Plano Mestre (GDD §10.2).
                            jogador.sabotagem_ticks = 0;
                            jogador.sabotagem_no_alvo = None;
                            jogador.plano_ticks = 0;
                            jogador.plano_no_alvo = None;
                            jogador.rota_ticks = 0;
                            jogador.rota_destino = None;
                            jogador.boicote_ticks = 0;
                            jogador.boicote_destino = None;
                            jogador.oficina_ticks = 0;
                            jogador.oficina_destino = None;
                            // Mover cancela a canalização do Ataque Forte (GDD §16.4).
                            jogador.ataque_forte_ticks = 0;
                            jogador.ataque_forte_alvo = None;
                            jogador.posicao = destino;
                        }
                    }
                }
            } else if comando.acao == "atacar_forte" {
                self.aplicar_ataque(comando, &mut ataques_realizados);
            } else if comando.acao == "coletar_materiais" {
                self.aplicar_coleta(comando, &mut coleta_avancada);
            } else if comando.acao == "coletar_ponto" {
                self.aplicar_coleta_ponto(comando);
            } else if comando.acao == "coleta_eficiente" {
                atualizar_monotonicos =
                    self.aplicar_coleta_eficiente(comando, &mut ativacoes_coleta);
            } else if comando.acao == "construir_barreira" {
                self.aplicar_construcao(comando, &mut construcao_avancada);
            } else if comando.acao == "construir_ponte" {
                self.aplicar_construcao_ponte(comando, &mut construcao_ponte_avancada);
            } else if comando.acao == "propaganda" {
                self.aplicar_propaganda(comando, &mut propaganda_avancada);
            } else if comando.acao == "propaganda_no" {
                self.aplicar_propaganda_no(comando, &mut propaganda_no_avancada);
            } else if comando.acao == "atacar_no" {
                self.aplicar_atacar_no(comando, &mut ataque_no_avancado);
            } else if comando.acao == "atacar_pnj" {
                atualizar_monotonicos =
                    self.aplicar_ataque_pnj(comando, &mut atacantes_pnj_avancado);
            } else if comando.acao == "analise_materialista" {
                atualizar_monotonicos =
                    self.aplicar_analise_materialista(comando, &mut analises_realizadas);
            } else if comando.acao == "espalhar_rumores" {
                atualizar_monotonicos =
                    self.aplicar_espalhar_rumores(comando, &mut rumores_realizados);
            } else if comando.acao == "greve_geral" {
                atualizar_monotonicos = self.aplicar_greve_geral(comando, &mut greves_realizadas);
            } else if comando.acao == "carga_piquete" {
                atualizar_monotonicos = self.aplicar_carga_piquete(comando, &mut cargas_realizadas);
            } else if comando.acao == "ferramentas_agricolas" {
                atualizar_monotonicos =
                    self.aplicar_ferramentas_agricolas(comando, &mut ferramentas_realizadas);
            } else if comando.acao == "sabotagem_estrutural" {
                atualizar_monotonicos = self.iniciar_sabotagem(comando, &mut sabotagens_realizadas);
            } else if comando.acao == "linha_defesa" {
                atualizar_monotonicos =
                    self.aplicar_linha_defesa(comando, &mut linhas_defesa_realizadas);
            } else if comando.acao == "discurso_inspirador" {
                atualizar_monotonicos =
                    self.aplicar_discurso_inspirador(comando, &mut discursos_realizados);
            } else if comando.acao == "a_revolta" {
                atualizar_monotonicos = self.aplicar_a_revolta(comando, &mut revoltas_realizadas);
            } else if comando.acao == "plano_mestre" {
                atualizar_monotonicos = self.iniciar_plano(comando, &mut planos_realizados);
            } else if comando.acao == "escambo_materiais" {
                atualizar_monotonicos = self.aplicar_escambo(
                    comando,
                    &mut escambos_realizados,
                    RecursoEscambo::Materiais,
                );
            } else if comando.acao == "escambo_suprimentos" {
                atualizar_monotonicos = self.aplicar_escambo(
                    comando,
                    &mut escambos_realizados,
                    RecursoEscambo::Suprimentos,
                );
            } else if comando.acao == "monopolio_local" {
                atualizar_monotonicos = self.aplicar_monopolio(comando, &mut monopolios_realizados);
            } else if comando.acao == "rotas_comerciais" {
                atualizar_monotonicos = self.iniciar_rota(comando, &mut rotas_realizadas);
            } else if comando.acao == "boicote_geral" {
                atualizar_monotonicos = self.iniciar_boicote(comando, &mut boicotes_realizados);
            } else if comando.acao == "oficina_de_campo" {
                atualizar_monotonicos = self.iniciar_oficina(comando, &mut oficinas_realizadas);
            } else if let Some(item) = ItemOficina::do_token(&comando.acao) {
                atualizar_monotonicos = self.comprar_item(comando, item, &mut compras_realizadas);
            } else if comando.acao == "escudo" {
                atualizar_monotonicos = self.aplicar_escudo(comando, &mut escudos_realizados);
            } else if comando.acao == "armadilha" {
                atualizar_monotonicos = self.aplicar_armadilha(comando, &mut armadilhas_realizadas);
            } else if comando.acao == "vandalismo" {
                atualizar_monotonicos =
                    self.aplicar_vandalismo(comando, &mut vandalismos_realizados);
            } else if comando.acao == "intentar_critico_ilha_meio" {
                atualizar_monotonicos =
                    self.aplicar_critico_ilha_meio(comando, &mut criticos_realizados);
            } else if comando.acao == "fuga_pelas_sombras" {
                atualizar_monotonicos =
                    self.aplicar_fuga_pelas_sombras(comando, &mut fugas_realizadas);
            } else if comando.acao == "sinalizar_alavanca" {
                atualizar_monotonicos = self.aplicar_sinalizar_alavanca(comando);
            } else if comando.acao == "sinalizar_sincronia" {
                self.registrar_sinalizacao_sincronia(comando.peer_id);
            }
            if atualizar_monotonicos {
                if let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) {
                    jogador.seq = comando.seq;
                    jogador.request_id = comando.request_id;
                    // Atacar ou lançar outra habilidade instantânea quebra a
                    // Fuga pelas Sombras (GDD §10.4); `mover` e a própria fuga não.
                    if matches!(
                        comando.acao.as_str(),
                        "atacar_pnj"
                            | "analise_materialista"
                            | "espalhar_rumores"
                            | "greve_geral"
                            | "escudo"
                            | "armadilha"
                            | "vandalismo"
                            | "coleta_eficiente"
                            | "intentar_critico_ilha_meio"
                            | "sinalizar_alavanca"
                    ) {
                        jogador.invisivel_ticks = 0;
                    }
                }
            }
        }
        self.avancar_coletas_automaticas(&mut coleta_avancada);
        self.avancar_pontos_coleta();
        self.avancar_monopolios();
        self.avancar_rotas();
        self.avancar_boicotes();
        self.avancar_oficinas();
        self.comandos_do_tick = comandos;
    }

    /// Avança os desafios de alavanca: janela entre passos, bloqueio por erro e
    /// orçamento total. Um desafio já capturado não é tocado.
    fn avancar_desafios_alavanca(&mut self) {
        let ilhas: Vec<u64> = self.desafios_alavanca.keys().copied().collect();
        for ilha_id in ilhas {
            let (capturada, penalidade_ativa) = self
                .desafios_alavanca
                .get(&ilha_id)
                .map_or((true, false), |desafio| {
                    (desafio.capturada, desafio.penalidade_ativa)
                });
            if capturada {
                if penalidade_ativa {
                    // Ids são globais: outra ilha com latch ativo mantém os
                    // extras ligados (a captura desta ilha não os desliga).
                    let outra_ativa = self.desafios_alavanca.iter().any(|(&outra_id, desafio)| {
                        outra_id != ilha_id && desafio.penalidade_ativa
                    });
                    if !outra_ativa {
                        for id in IDS_PENALIDADE_GRUPO {
                            if let Some(pnj) = self.pnjs.get_mut(&id) {
                                pnj.ativo = false;
                            }
                        }
                    }
                    if let Some(desafio) = self.desafios_alavanca.get_mut(&ilha_id) {
                        desafio.penalidade_ativa = false;
                    }
                }
                continue;
            }
            if let Some(desafio) = self.desafios_alavanca.get_mut(&ilha_id) {
                desafio.bloqueado_ticks = desafio.bloqueado_ticks.saturating_sub(1);
                desafio.ticks_restantes = desafio.ticks_restantes.saturating_sub(1);
                if desafio.progresso > 0 {
                    desafio.ticks_janela = desafio.ticks_janela.saturating_add(1);
                    if desafio.ticks_janela > TICKS_JANELA_ALAVANCA {
                        desafio.progresso = 0;
                        desafio.ticks_janela = 0;
                    }
                }
                if desafio.ticks_restantes == 0 {
                    desafio.progresso = 0;
                    desafio.ticks_janela = 0;
                    desafio.ticks_restantes = TICKS_LIMITE_ALAVANCA;
                }
            }
            if penalidade_ativa {
                continue;
            }
            self.ativar_penalidade_se_grupo(ilha_id);
        }
    }

    /// Ativa a penalidade ×2 da ilha se ≥2 vivos da mesma equipe estão a
    /// ≤`RAIO_PRESENCA_PENALIDADE_M` de uma alavanca (latch único + sinal).
    fn ativar_penalidade_se_grupo(&mut self, ilha_id: u64) {
        let posicoes_alavancas: Vec<(f64, f64)> = self
            .alavancas
            .values()
            .filter(|alavanca| alavanca.ilha_id == ilha_id)
            .map(|alavanca| alavanca.posicao)
            .collect();
        let mut por_equipe: BTreeMap<u8, usize> = BTreeMap::new();
        for jogador in self.jogadores.values() {
            if jogador.vida > 0
                && posicoes_alavancas.iter().any(|&posicao| {
                    (jogador.posicao.0 - posicao.0).hypot(jogador.posicao.1 - posicao.1)
                        <= RAIO_PRESENCA_PENALIDADE_M
                })
            {
                *por_equipe.entry(jogador.equipe).or_insert(0) += 1;
            }
        }
        if !por_equipe.values().any(|&presentes| presentes >= 2) {
            return;
        }
        let ordem: Vec<u64> = self
            .desafios_alavanca
            .get(&ilha_id)
            .map(|desafio| desafio.ordem.clone())
            .unwrap_or_default();
        let mut extras: Vec<(f64, f64)> = ordem
            .iter()
            .filter_map(|id| self.alavancas.get(id))
            .map(|alavanca| (alavanca.posicao.0, alavanca.posicao.1 - 1.2))
            .collect();
        if extras.len() >= 2 {
            let primeira = extras[0];
            let ultima = extras[extras.len() - 1];
            extras.push((
                f64::midpoint(primeira.0, ultima.0),
                f64::midpoint(primeira.1, ultima.1) - 0.3,
            ));
        }
        extras.truncate(IDS_PENALIDADE_GRUPO.len());
        for (&id, &posicao) in IDS_PENALIDADE_GRUPO.iter().zip(extras.iter()) {
            self.pnjs.entry(id).or_insert(Pnj {
                id,
                posicao,
                pv: PV_PNJ,
                ativo: true,
                ataque_ticks: 0,
                marca_ticks: 0,
                confuso_ticks: 0,
                elite: false,
                inoperante_ticks: 0,
                lentidao_ticks: 0,
            });
            if let Some(pnj) = self.pnjs.get_mut(&id) {
                // Seed pré-existente morto (pv=0) renasce cheio na ativação;
                // seed vivo preserva pv/posição.
                if pnj.pv <= 0 {
                    pnj.pv = PV_PNJ;
                    pnj.posicao = posicao;
                }
                pnj.ativo = true;
            }
        }
        if let Some(desafio) = self.desafios_alavanca.get_mut(&ilha_id) {
            desafio.penalidade_ativa = true;
        }
        self.sinais.push_back(format!("penalidade_topo:{ilha_id}"));
    }

    /// Aciona a alavanca mais próxima do jogador, quando estiver ao alcance.
    ///
    /// Na ordem correta, avança o progresso e captura a ilha ao completar as
    /// três alavancas. Fora de ordem, reinicia a sequência e bloqueia novas
    /// tentativas por [`TICKS_REINICIO_ALAVANCA`]. Retorna `true` somente quando
    /// o sinal alterou o estado, para que os monotônicos avancem só com
    /// comandos aceitos.
    fn aplicar_sinalizar_alavanca(&mut self, comando: &Comando) -> bool {
        let Some(jogador) = self.jogadores.get(&comando.peer_id) else {
            return false;
        };
        if jogador.vida <= 0 {
            return false;
        }
        let Some((alavanca_id, ilha_id)) = self.alavanca_mais_proxima(jogador.posicao) else {
            return false;
        };
        let (capturou, reiniciou) = {
            let Some(desafio) = self.desafios_alavanca.get_mut(&ilha_id) else {
                return false;
            };
            if desafio.capturada || desafio.bloqueado_ticks > 0 {
                return false;
            }
            let Some(esperado) = desafio.ordem.get(desafio.progresso).copied() else {
                return false;
            };
            if alavanca_id == esperado {
                desafio.progresso += 1;
                desafio.ticks_janela = 0;
                if desafio.progresso >= desafio.ordem.len() {
                    desafio.capturada = true;
                    (true, false)
                } else {
                    (false, false)
                }
            } else {
                desafio.progresso = 0;
                desafio.ticks_janela = 0;
                desafio.bloqueado_ticks = TICKS_REINICIO_ALAVANCA;
                (false, true)
            }
        };
        if capturou {
            if let Some(ilha) = self.ilhas.get_mut(&ilha_id) {
                ilha.controlada = true;
                ilha.controle_ticks = TICKS_CONTROLE_ILHA;
            }
            self.sinais.push_back(format!("ilha_convertida:{ilha_id}"));
        } else if reiniciou {
            self.sinais
                .push_back(format!("alavanca_reiniciada:{ilha_id}"));
        }
        true
    }

    /// Decrementa a recarga de `atacar_forte` e avança as canalizações em curso.
    ///
    /// Ao completar `TICKS_CANALIZACAO_ATAQUE_FORTE`, aplica `DANO_ATAQUE` ao
    /// alvo, marca combate, liga a recarga de `RECARGA_ATAQUE_FORTE_TICKS` e
    /// limpa a canalização. Alvo morto, fora de alcance ou movimento cancelam a
    /// canalização (`[HIPÓTESE]`/GDD §16.3/§16.4).
    fn avancar_ataques_fortes(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.ataque_forte_recarga_ticks =
                jogador.ataque_forte_recarga_ticks.saturating_sub(1).max(0);
        }
        let canalizadores: Vec<u64> = self
            .jogadores
            .iter()
            .filter(|(_, jogador)| jogador.ataque_forte_alvo.is_some())
            .map(|(&peer_id, _)| peer_id)
            .collect();
        for peer_id in canalizadores {
            let Some((alvo, posicao, enxada, vida)) = self.jogadores.get(&peer_id).map(|jogador| {
                (
                    jogador.ataque_forte_alvo,
                    jogador.posicao,
                    jogador.postura == Some(PosturaAgricola::Enxada),
                    jogador.vida,
                )
            }) else {
                continue;
            };
            let Some(alvo) = alvo else {
                continue;
            };
            let valido = self.jogadores.get(&alvo).is_some_and(|vitima| {
                vitima.vida > 0
                    && (vitima.posicao.0 - posicao.0).hypot(vitima.posicao.1 - posicao.1)
                        <= ALCANCE_CONTATO_M
            });
            if self.resultado.is_some() || vida <= 0 || !valido {
                if let Some(jogador) = self.jogadores.get_mut(&peer_id) {
                    jogador.ataque_forte_ticks = 0;
                    jogador.ataque_forte_alvo = None;
                }
                continue;
            }
            let completou = if let Some(jogador) = self.jogadores.get_mut(&peer_id) {
                jogador.ataque_forte_ticks += 1;
                jogador.ataque_forte_ticks >= TICKS_CANALIZACAO_ATAQUE_FORTE
            } else {
                false
            };
            if !completou {
                continue;
            }
            if let Some(jogador) = self.jogadores.get_mut(&peer_id) {
                jogador.ataque_forte_ticks = 0;
                jogador.ataque_forte_alvo = None;
                jogador.ataque_forte_recarga_ticks = RECARGA_ATAQUE_FORTE_TICKS;
                // Atacar quebra a Fuga pelas Sombras (GDD §10.4).
                jogador.invisivel_ticks = 0;
                // A unidade extra é consumida por `fase_finish` no próprio tick.
                jogador.combate_ticks = TICKS_COMBATE + 1;
            }
            // Toda incidência de dano ao jogador passa pela rota única, que aplica
            // a absorção do escudo e mantém o piso zero da spec 047.
            let _ = self.aplicar_dano_a_jogador(alvo, DANO_ATAQUE);
            if let Some(vitima) = self.jogadores.get_mut(&alvo) {
                vitima.combate_ticks = TICKS_COMBATE + 1;
                // Enxada (GDD §10.5): o ataque básico aplicado inflige lentidão.
                if enxada {
                    vitima.lentidao_ticks = TICKS_LENTIDAO_ENXADA;
                }
            }
        }
    }

    /// Inicia a canalização de `atacar_forte` (1,2 s) no alvo do destino.
    ///
    /// A cota de um ataque por atacante por tick só é consumida por um comando
    /// válido: um comando recusado não suprime um válido do mesmo atacante no
    /// mesmo tick. O Fôlego é debitado no início da canalização; a recarga só
    /// liga ao completar `TICKS_CANALIZACAO_ATAQUE_FORTE`
    /// (`[HIPÓTESE]`/GDD §16.3/§16.4).
    fn aplicar_ataque(&mut self, comando: &Comando, ataques: &mut BTreeSet<u64>) {
        let Some(destino) = comando.destino else {
            return;
        };
        let Some((origem, folego, recarga, ocupado, vida)) =
            self.jogadores.get(&comando.peer_id).map(|jogador| {
                (
                    jogador.posicao,
                    jogador.folego,
                    jogador.ataque_forte_recarga_ticks,
                    jogador.ataque_forte_alvo.is_some(),
                    jogador.vida,
                )
            })
        else {
            return;
        };
        if self.resultado.is_some() || vida <= 0 || recarga > 0 || ocupado {
            return;
        }
        let alvo = self
            .jogadores
            .iter()
            .find(|(&peer_id, jogador)| {
                peer_id != comando.peer_id && ponto_igual(jogador.posicao, destino)
            })
            .map(|(&peer_id, _)| peer_id);
        let Some(alvo) = alvo else {
            return;
        };
        if (destino.0 - origem.0).hypot(destino.1 - origem.1) > ALCANCE_CONTATO_M {
            return;
        }
        if folego < CUSTO_ATAQUE_FOLEGO {
            return;
        }
        // A cota só é consumida por um ataque válido: um comando recusado não pode
        // suprimir um ataque válido do mesmo atacante neste tick.
        if !ataques.insert(comando.peer_id) {
            return;
        }
        if let Some(atacante) = self.jogadores.get_mut(&comando.peer_id) {
            atacante.folego = atacante.folego.saturating_sub(CUSTO_ATAQUE_FOLEGO);
            // Atacar quebra a Fuga pelas Sombras (GDD §10.4).
            atacante.invisivel_ticks = 0;
            // Iniciar a canalização já entra em combate (regeneração reduzida).
            atacante.combate_ticks = TICKS_COMBATE + 1;
            atacante.ataque_forte_ticks = 1;
            atacante.ataque_forte_alvo = Some(alvo);
        }
    }

    /// Aplica no máximo um `vandalismo` por atacante a cada tick.
    ///
    /// Exige outro jogador exatamente em `destino`, a até `ALCANCE_CONTATO_M`,
    /// Fôlego suficiente e recarga zerada. A vítima sofre `DANO_VANDALISMO`,
    /// fica silenciada e perde qualquer canalização em curso. Retorna `true`
    /// somente quando o dano foi aplicado, para que os monotônicos avancem só
    /// com comandos aceitos.
    fn aplicar_vandalismo(&mut self, comando: &Comando, vandalismos: &mut BTreeSet<u64>) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        let Some((origem, folego, recarga, silenciado)) =
            self.jogadores.get(&comando.peer_id).map(|jogador| {
                (
                    jogador.posicao,
                    jogador.folego,
                    jogador.vandalismo_recarga_ticks,
                    jogador.silenciado_ticks,
                )
            })
        else {
            return false;
        };
        if silenciado > 0 || recarga > 0 {
            return false;
        }
        let alvo = self
            .jogadores
            .iter()
            .find(|(&peer_id, jogador)| {
                peer_id != comando.peer_id && ponto_igual(jogador.posicao, destino)
            })
            .map(|(&peer_id, _)| peer_id);
        let Some(alvo) = alvo else {
            return false;
        };
        if (destino.0 - origem.0).hypot(destino.1 - origem.1) > ALCANCE_CONTATO_M
            || folego < CUSTO_VANDALISMO_FOLEGO
        {
            return false;
        }
        // A cota só é consumida por um vandalismo válido: um comando recusado não
        // pode suprimir um vandalismo válido do mesmo atacante neste tick.
        if !vandalismos.insert(comando.peer_id) {
            return false;
        }
        if let Some(atacante) = self.jogadores.get_mut(&comando.peer_id) {
            atacante.folego = atacante.folego.saturating_sub(CUSTO_VANDALISMO_FOLEGO);
            atacante.vandalismo_recarga_ticks = RECARGA_VANDALISMO_TICKS;
            // A unidade extra é consumida por `fase_finish` no próprio tick da ação.
            atacante.combate_ticks = TICKS_COMBATE + 1;
        }
        let _ = self.aplicar_dano_a_jogador(alvo, DANO_VANDALISMO);
        if let Some(vitima) = self.jogadores.get_mut(&alvo) {
            vitima.silenciado_ticks = TICKS_SILENCIO_VANDALISMO;
            vitima.combate_ticks = TICKS_COMBATE + 1;
            vitima.coleta_ticks = 0;
            vitima.coleta_ponto = None;
            vitima.construcao_ticks = 0;
            vitima.construcao_ponto = None;
            vitima.ponte_ticks = 0;
            vitima.ponte_ponto = None;
            if let Some(id) = vitima.propaganda_alvo.take() {
                if let Some(sudito) = self.suditos.get_mut(&id) {
                    sudito.propaganda_ticks = 0;
                }
            }
            vitima.no_alvo = None;
        }
        true
    }

    /// Aplica no máximo um `atacar_pnj` por atacante a cada tick.
    ///
    /// O `destino` identifica o PNJ ativo; o atacante precisa estar a até
    /// `ALCANCE_CONTATO_M` (2 m) desse ponto. Retorna `true` somente quando o
    /// dano foi aplicado, para que os monotônicos avancem só com comandos aceitos.
    fn aplicar_ataque_pnj(&mut self, comando: &Comando, atacantes: &mut BTreeSet<u64>) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        let Some(jogador) = self.jogadores.get(&comando.peer_id) else {
            return false;
        };
        let enxada = jogador.postura == Some(PosturaAgricola::Enxada);
        if (destino.0 - jogador.posicao.0).hypot(destino.1 - jogador.posicao.1) > ALCANCE_CONTATO_M
        {
            return false;
        }
        let Some(id) = self.pnj_id_ativo_em_ponto(destino) else {
            return false;
        };
        if !atacantes.insert(comando.peer_id) {
            return false;
        }
        if self.aplicar_dano_a_pnj(id, DANO_ATAQUE) {
            self.ouro += OURO_POR_ABATE_PNJ;
        }
        // Enxada (GDD §10.5): o ataque básico aplicado inflige lentidão ao PNJ.
        if enxada {
            if let Some(pnj) = self.pnjs.get_mut(&id) {
                pnj.lentidao_ticks = TICKS_LENTIDAO_ENXADA;
            }
        }
        true
    }

    /// Aplica `analise_materialista` em um PNJ ativo, no máximo uma vez por atacante por tick.
    ///
    /// Exige `destino` na posição do PNJ, distância de até 12 m, Fôlego suficiente e
    /// recarga zerada. A marca é atribuída, nunca acumulada, e a recarga reinicia.
    /// Retorna `true` somente quando a marca foi aplicada, para que os monotônicos
    /// avancem apenas em comando aceito.
    fn aplicar_analise_materialista(
        &mut self,
        comando: &Comando,
        analises: &mut BTreeSet<u64>,
    ) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        let Some(jogador) = self.jogadores.get(&comando.peer_id) else {
            return false;
        };
        let distancia = (destino.0 - jogador.posicao.0).hypot(destino.1 - jogador.posicao.1);
        if distancia > ALCANCE_ANALISE_MATERIALISTA_M
            || jogador.folego < CUSTO_ANALISE_MATERIALISTA
            || jogador.analise_recarga_ticks > 0
        {
            return false;
        }
        let Some(id) = self.pnj_id_ativo_em_ponto(destino) else {
            return false;
        };
        // A cota só é consumida depois de todas as guardas, como em `atacar_pnj`.
        if !analises.insert(comando.peer_id) {
            return false;
        }
        if let Some(atacante) = self.jogadores.get_mut(&comando.peer_id) {
            atacante.folego -= CUSTO_ANALISE_MATERIALISTA;
            atacante.analise_recarga_ticks = RECARGA_ANALISE_MATERIALISTA_TICKS;
        }
        if let Some(pnj) = self.pnjs.get_mut(&id) {
            pnj.marca_ticks = TICKS_ANALISE_MATERIALISTA;
        }
        true
    }

    /// Aplica `espalhar_rumores` aos PNJs ativos de uma área, uma vez por conjurador por tick.
    ///
    /// Exige `destino` a até 10 m, Fôlego suficiente, recarga zerada e ao
    /// menos um PNJ ativo a até 5 m do destino. A confusão é atribuída
    /// (120 ticks; 60 em elite), nunca acumulada. Retorna `true` somente
    /// quando aplicada, para avançar os monotônicos apenas em comando aceito.
    fn aplicar_espalhar_rumores(&mut self, comando: &Comando, rumores: &mut BTreeSet<u64>) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        let Some(jogador) = self.jogadores.get(&comando.peer_id) else {
            return false;
        };
        let distancia = (destino.0 - jogador.posicao.0).hypot(destino.1 - jogador.posicao.1);
        if distancia > ALCANCE_RUMORES_M
            || jogador.folego < CUSTO_RUMORES
            || jogador.rumores_recarga_ticks > 0
        {
            return false;
        }
        let afetados: Vec<u64> = self
            .pnjs
            .values()
            .filter(|pnj| {
                pnj.ativo
                    && (pnj.posicao.0 - destino.0).hypot(pnj.posicao.1 - destino.1)
                        <= RAIO_RUMORES_M
            })
            .map(|pnj| pnj.id)
            .collect();
        if afetados.is_empty() {
            return false;
        }
        // A cota só é consumida depois de todas as guardas, como na análise.
        if !rumores.insert(comando.peer_id) {
            return false;
        }
        if let Some(conjurador) = self.jogadores.get_mut(&comando.peer_id) {
            conjurador.folego -= CUSTO_RUMORES;
            conjurador.rumores_recarga_ticks = RECARGA_RUMORES_TICKS;
        }
        for id in afetados {
            if let Some(pnj) = self.pnjs.get_mut(&id) {
                pnj.confuso_ticks = if pnj.elite {
                    TICKS_RUMORES_ELITE
                } else {
                    TICKS_RUMORES
                };
            }
        }
        true
    }

    /// Aplica `greve_geral`: defesas inoperantes por 6 s e conjurador revelado por 8 s.
    ///
    /// Exige `destino` a até 25 m, Fôlego suficiente, recarga zerada e não
    /// silenciado. Sem `ilha_id` no protótipo, o efeito é global sobre
    /// PNJs ativos e armadilhas (adaptação declarada na spec 086); nós e
    /// desafios nunca são tocados, logo a Ilha Central está fora por
    /// construção. Retorna `true` somente quando aplicada.
    fn aplicar_greve_geral(&mut self, comando: &Comando, greves: &mut BTreeSet<u64>) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        let Some((origem, folego, recarga, silenciado)) =
            self.jogadores.get(&comando.peer_id).map(|jogador| {
                (
                    jogador.posicao,
                    jogador.folego,
                    jogador.greve_recarga_ticks,
                    jogador.silenciado_ticks,
                )
            })
        else {
            return false;
        };
        let distancia = (destino.0 - origem.0).hypot(destino.1 - origem.1);
        // `total_cmp`: destino NaN (só alcançável fora do servidor) recusa.
        if distancia.total_cmp(&ALCANCE_GREVE_M) == std::cmp::Ordering::Greater
            || folego < CUSTO_GREVE
            || recarga > 0
            || silenciado > 0
        {
            return false;
        }
        if !greves.insert(comando.peer_id) {
            return false;
        }
        if let Some(conjurador) = self.jogadores.get_mut(&comando.peer_id) {
            conjurador.folego -= CUSTO_GREVE;
            conjurador.greve_recarga_ticks = RECARGA_GREVE_TICKS;
            conjurador.revelado_ticks = TICKS_REVELADO;
        }
        for pnj in self.pnjs.values_mut() {
            if pnj.ativo {
                pnj.inoperante_ticks = TICKS_INOPERANTE;
            }
        }
        for armadilha in self.armadilhas.values_mut() {
            armadilha.inoperante_ticks = TICKS_INOPERANTE;
        }
        self.sinais
            .push_back(format!("greve_geral:{}", comando.peer_id));
        true
    }

    /// Aplica `carga_piquete`: desloca o conjurador ao destino e empurra
    /// jogadores no corredor com lentidão (molde Greve: cota 1/tick).
    ///
    /// Exige destino válido a até `ALCANCE_CARGA_M` (6 m) e distinto da
    /// origem, Fôlego suficiente, recarga zerada e conjurador não
    /// silenciado. O empurrão é de 2 m na direção do vetor e não dá dano.
    fn aplicar_carga_piquete(&mut self, comando: &Comando, cargas: &mut BTreeSet<u64>) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        let Some((origem, folego, recarga, silenciado)) =
            self.jogadores.get(&comando.peer_id).map(|jogador| {
                (
                    jogador.posicao,
                    jogador.folego,
                    jogador.carga_recarga_ticks,
                    jogador.silenciado_ticks,
                )
            })
        else {
            return false;
        };
        let vetor = (destino.0 - origem.0, destino.1 - origem.1);
        let distancia = vetor.0.hypot(vetor.1);
        // `total_cmp` + finito: destino NaN/infinito (só fora do servidor) recusa.
        if !distancia.is_finite()
            || distancia.total_cmp(&ALCANCE_CARGA_M) == std::cmp::Ordering::Greater
            || ponto_igual(destino, origem)
            || folego < CUSTO_CARGA
            || recarga > 0
            || silenciado > 0
        {
            return false;
        }
        if !cargas.insert(comando.peer_id) {
            return false;
        }
        let direcao = (vetor.0 / distancia, vetor.1 / distancia);
        let vitimas: Vec<u64> = self
            .jogadores
            .iter()
            .filter(|(&id, jogador)| {
                id != comando.peer_id
                    && distancia_ponto_segmento(jogador.posicao, origem, destino)
                        <= LARGURA_CORREDOR_CARGA_M
            })
            .map(|(&id, _)| id)
            .collect();
        if let Some(conjurador) = self.jogadores.get_mut(&comando.peer_id) {
            conjurador.folego -= CUSTO_CARGA;
            conjurador.carga_recarga_ticks = RECARGA_CARGA_TICKS;
            conjurador.posicao = destino;
        }
        for id in vitimas {
            if let Some(vitima) = self.jogadores.get_mut(&id) {
                vitima.posicao = (
                    vitima.posicao.0 + direcao.0 * EMPURRAO_CARGA_M,
                    vitima.posicao.1 + direcao.1 * EMPURRAO_CARGA_M,
                );
                vitima.lentidao_ticks = TICKS_LENTIDAO;
            }
        }
        self.sinais
            .push_back(format!("carga_piquete:{}", comando.peer_id));
        true
    }

    /// Aplica `ferramentas_agricolas`: alterna a postura agrícola do
    /// conjurador, no máximo uma vez por tick (`[HIPÓTESE]`/GDD §10.5,
    /// ciclo 088).
    ///
    /// Ação pessoal sem destino: exige Fôlego suficiente e recarga zerada.
    /// A troca **não** é bloqueada por silêncio (adaptação declarada: troca
    /// física de ferramenta). A primeira ativação entra em `Enxada`; as
    /// seguintes alternam. Retorna `true` somente quando a postura
    /// trocou, para que os monotônicos avancem apenas em comando aceito.
    /// Aplica `escambo` (Aliança Mercantil Q): troca 20 Ouro do time por 15
    /// Materiais ou 15 Suprimentos junto a um posto neutro (GDD §10.7).
    ///
    /// Exige destino num ponto de coleta a até 3 m, Fôlego, 20 Ouro e recarga
    /// zerada; é bloqueada por silêncio e limitada a um escambo por jogador por
    /// tick. Retorna `true` só quando a troca ocorre, para que os monotônicos
    /// avancem apenas em comando aceito (`[HIPÓTESE]`/protótipo, ciclo 096).
    fn aplicar_escambo(
        &mut self,
        comando: &Comando,
        escambos: &mut BTreeSet<u64>,
        recurso: RecursoEscambo,
    ) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        let Some(jogador) = self.jogadores.get(&comando.peer_id) else {
            return false;
        };
        if validar_escambo(self, jogador, Some(destino)).is_err()
            || !escambos.insert(comando.peer_id)
        {
            return false;
        }
        let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) else {
            return false;
        };
        jogador.folego -= CUSTO_ESCAMBO_FOLEGO;
        jogador.escambo_recarga_ticks = RECARGA_ESCAMBO_TICKS;
        match recurso {
            RecursoEscambo::Materiais => jogador.materiais += ESCAMBO_MATERIAIS,
            RecursoEscambo::Suprimentos => jogador.suprimentos += ESCAMBO_SUPRIMENTOS,
        }
        self.ouro -= CUSTO_ESCAMBO_OURO;
        true
    }

    /// Aplica `monopolio_local` (Aliança Mercantil E): compra um ponto de
    /// coleta por 8 s, restringindo a coleta ao conjurador e rendendo 5 de
    /// Ouro por segundo ao time (GDD §10.7).
    ///
    /// Exige destino num ponto a até 10 m, Fôlego, 30 Ouro e recarga zerada;
    /// é bloqueada por silêncio e limitada a uma ativação por jogador por
    /// tick. Retorna `true` só quando a compra ocorre (`[HIPÓTESE]`/protótipo,
    /// ciclo 097).
    fn aplicar_monopolio(&mut self, comando: &Comando, ativacoes: &mut BTreeSet<u64>) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        let Some(jogador) = self.jogadores.get(&comando.peer_id) else {
            return false;
        };
        if validar_monopolio(self, jogador, Some(destino)).is_err()
            || !ativacoes.insert(comando.peer_id)
        {
            return false;
        }
        let Some(id) = self.ponto_coleta_id_em_ponto(destino) else {
            return false;
        };
        let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) else {
            return false;
        };
        jogador.folego -= CUSTO_MONOPOLIO_FOLEGO;
        jogador.monopolio_recarga_ticks = RECARGA_MONOPOLIO_TICKS;
        self.ouro -= CUSTO_MONOPOLIO_OURO;
        if let Some(ponto) = self.pontos_coleta.get_mut(&id) {
            ponto.monopolio_ticks = DURACAO_MONOPOLIO_TICKS;
            ponto.monopolio_dono = Some(comando.peer_id);
        }
        true
    }

    /// Inicia a canalização de `rotas_comerciais` (Aliança Mercantil W).
    ///
    /// Exige destino a até 12 m, Fôlego, recarga zerada e não silenciado.
    /// Debita o Fôlego e fixa a recarga; a rota só nasce no completion
    /// (`avancar_rotas`). Retorna `true` só quando a canalização começou
    /// (`[HIPÓTESE]`/GDD §10.7, ciclo 099).
    fn iniciar_rota(&mut self, comando: &Comando, rotas: &mut BTreeSet<u64>) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        let Some((origem, folego, recarga, silenciado)) =
            self.jogadores.get(&comando.peer_id).map(|jogador| {
                (
                    jogador.posicao,
                    jogador.folego,
                    jogador.rota_recarga_ticks,
                    jogador.silenciado_ticks,
                )
            })
        else {
            return false;
        };
        if self.resultado.is_some()
            || (destino.0 - origem.0).hypot(destino.1 - origem.1) > ALCANCE_ROTAS_M
            || ponto_igual(destino, origem)
            || folego < CUSTO_ROTAS_FOLEGO
            || recarga > 0
            || silenciado > 0
        {
            return false;
        }
        if !rotas.insert(comando.peer_id) {
            return false;
        }
        if let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) {
            jogador.folego -= CUSTO_ROTAS_FOLEGO;
            jogador.rota_recarga_ticks = RECARGA_ROTAS_TICKS;
            jogador.rota_destino = Some(destino);
            jogador.rota_ticks = 0;
        }
        true
    }
    /// Avança a recarga, as canalizações e a duração das `rotas_comerciais`.
    ///
    /// Cancela a canalização (sem devolver Fôlego) quando o jogador morre,
    /// fica silenciado, se afasta além de 12 m do destino ou a partida acaba.
    /// No completion (60 ticks) cria a rota com 600 ticks; cada rota ativa
    /// perde um tick por tick do mundo (`[HIPÓTESE]`/GDD §10.7, ciclo 099).
    fn avancar_rotas(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.rota_recarga_ticks = jogador.rota_recarga_ticks.saturating_sub(1).max(0);
        }
        if self.resultado.is_some() {
            for jogador in self.jogadores.values_mut() {
                jogador.rota_ticks = 0;
                jogador.rota_destino = None;
            }
        } else {
            let mut concluidas: Vec<(u64, (f64, f64))> = Vec::new();
            for (&peer_id, jogador) in &mut self.jogadores {
                let Some(destino) = jogador.rota_destino else {
                    continue;
                };
                let distancia =
                    (destino.0 - jogador.posicao.0).hypot(destino.1 - jogador.posicao.1);
                if jogador.vida <= 0 || jogador.silenciado_ticks > 0 || distancia > ALCANCE_ROTAS_M
                {
                    jogador.rota_ticks = 0;
                    jogador.rota_destino = None;
                    continue;
                }
                jogador.rota_ticks += 1;
                if jogador.rota_ticks >= TICKS_CANALIZACAO_ROTAS {
                    jogador.rota_ticks = 0;
                    jogador.rota_destino = None;
                    concluidas.push((peer_id, destino));
                }
            }
            for (peer_id, destino) in concluidas {
                let Some(jogador) = self.jogadores.get(&peer_id) else {
                    continue;
                };
                let (inicio, equipe) = (jogador.posicao, jogador.equipe);
                self.criar_rota(peer_id, equipe, inicio, destino);
            }
        }
        let ids: Vec<u64> = self.rotas.keys().copied().collect();
        for id in ids {
            let expirar = self.rotas.get_mut(&id).is_some_and(|rota| {
                rota.ticks_restantes -= 1;
                rota.ticks_restantes <= 0
            });
            if expirar {
                self.rotas.remove(&id);
            }
        }
    }
    /// Cria a rota com duração cheia no tick da conclusão.
    fn criar_rota(&mut self, dono: u64, equipe: u8, inicio: (f64, f64), fim: (f64, f64)) {
        let id = self.proxima_rota_id;
        self.proxima_rota_id += 1;
        self.rotas.insert(
            id,
            Rota {
                id,
                dono,
                equipe,
                inicio,
                fim,
                // O tick de criação consome a unidade extra: o valor
                // serializado ao fim dele é `DURACAO_ROTAS_TICKS`.
                ticks_restantes: DURACAO_ROTAS_TICKS + 1,
                travessias: 0,
            },
        );
    }
    /// Credita Ouro ao time pelas rotas aliadas cruzadas por um `mover`.
    ///
    /// Uma travessia por rota por movimento, até [`MAX_TRAVESSIAS_ROTA`]; só
    /// aliados da equipe do dono creditam (`[HIPÓTESE]`/GDD §10.7, ciclo 099).
    fn creditar_travessias(&mut self, equipe: u8, origem: (f64, f64), destino: (f64, f64)) {
        let mut creditos = 0;
        let boicote_ticks = self.boicote_ticks;
        let boicote_equipe = self.boicote_equipe;
        for rota in self.rotas.values_mut() {
            if rota.equipe != equipe || rota.travessias >= MAX_TRAVESSIAS_ROTA {
                continue;
            }
            // Rota inimiga fica fechada durante a janela (GDD §10.7).
            if boicote_ticks > 0 && rota.equipe != boicote_equipe {
                continue;
            }
            if segmentos_se_cruzam(origem, destino, rota.inicio, rota.fim) {
                rota.travessias += 1;
                creditos += 1;
            }
        }
        if creditos > 0 {
            self.ouro = self.ouro.saturating_add(OURO_POR_TRAVESSIA_ROTA * creditos);
        }
    }
    /// Inicia a canalização de `boicote_geral` (Aliança Mercantil R).
    ///
    /// Exige destino dentro do Delta, Fôlego, recarga zerada e não
    /// silenciado. Debita o Fôlego e fixa a recarga; a janela só abre no
    /// completion (`avancar_boicotes`). Retorna `true` só quando a
    /// canalização começou (`[HIPÓTESE]`/GDD §10.7, ciclo 101).
    fn iniciar_boicote(&mut self, comando: &Comando, boicotes: &mut BTreeSet<u64>) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        let Some((folego, recarga, silenciado, vida)) =
            self.jogadores.get(&comando.peer_id).map(|jogador| {
                (
                    jogador.folego,
                    jogador.boicote_recarga_ticks,
                    jogador.silenciado_ticks,
                    jogador.vida,
                )
            })
        else {
            return false;
        };
        if self.resultado.is_some()
            || !self.dentro_do_delta(destino)
            || folego < CUSTO_BOICOTE_FOLEGO
            || recarga > 0
            || silenciado > 0
            || vida <= 0
        {
            return false;
        }
        if !boicotes.insert(comando.peer_id) {
            return false;
        }
        if let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) {
            jogador.folego -= CUSTO_BOICOTE_FOLEGO;
            jogador.boicote_recarga_ticks = RECARGA_BOICOTE_TICKS;
            jogador.boicote_destino = Some(destino);
            jogador.boicote_ticks = 0;
        }
        true
    }
    /// Avança a recarga, a canalização e a janela do `boicote_geral`.
    ///
    /// Cancela a canalização (sem devolver Fôlego) quando o jogador morre,
    /// fica silenciado ou a partida acaba. No completion (45 ticks) abre a
    /// janela de 300 ticks para a equipe do conjurador e revela o conjurador
    /// por `TICKS_REVELADO_BOICOTE` (`[HIPÓTESE]`/GDD §10.7, ciclo 101).
    fn avancar_boicotes(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.boicote_recarga_ticks = jogador.boicote_recarga_ticks.saturating_sub(1).max(0);
        }
        if self.boicote_ticks > 0 {
            self.boicote_ticks -= 1;
            if self.boicote_ticks == 0 {
                self.boicote_equipe = 0;
            }
        }
        if self.resultado.is_some() {
            for jogador in self.jogadores.values_mut() {
                jogador.boicote_ticks = 0;
                jogador.boicote_destino = None;
            }
            return;
        }
        let alvos: Vec<(u64, (f64, f64))> = self
            .jogadores
            .iter()
            .filter_map(|(&peer_id, jogador)| {
                jogador.boicote_destino.map(|destino| (peer_id, destino))
            })
            .collect();
        let mut concluidos: Vec<u64> = Vec::new();
        for (peer_id, destino) in alvos {
            let valido = self.dentro_do_delta(destino);
            let Some(jogador) = self.jogadores.get_mut(&peer_id) else {
                continue;
            };
            if jogador.vida <= 0 || jogador.silenciado_ticks > 0 || !valido {
                jogador.boicote_ticks = 0;
                jogador.boicote_destino = None;
                continue;
            }
            jogador.boicote_ticks += 1;
            if jogador.boicote_ticks >= TICKS_CANALIZACAO_BOICOTE {
                jogador.boicote_ticks = 0;
                jogador.boicote_destino = None;
                concluidos.push(peer_id);
            }
        }
        for peer_id in concluidos {
            let equipe = self
                .jogadores
                .get(&peer_id)
                .map_or(0, |jogador| jogador.equipe);
            self.boicote_ticks = DURACAO_BOICOTE_TICKS;
            self.boicote_equipe = equipe;
            if let Some(jogador) = self.jogadores.get_mut(&peer_id) {
                jogador.revelado_ticks = TICKS_REVELADO_BOICOTE;
            }
        }
    }
    /// Inicia a canalização da `oficina_de_campo` (Artesão W).
    ///
    /// Exige destino a até 3 m, Fôlego, Materiais, recarga zerada e não
    /// silenciado. Debita Fôlego e Materiais e fixa a recarga; a banca só
    /// nasce no completion (`avancar_oficinas`) (`[HIPÓTESE]`/GDD §10.3,
    /// ciclo 102).
    fn iniciar_oficina(&mut self, comando: &Comando, oficinas: &mut BTreeSet<u64>) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        let Some((origem, folego, materiais, recarga, silenciado, vida)) =
            self.jogadores.get(&comando.peer_id).map(|jogador| {
                (
                    jogador.posicao,
                    jogador.folego,
                    jogador.materiais,
                    jogador.oficina_recarga_ticks,
                    jogador.silenciado_ticks,
                    jogador.vida,
                )
            })
        else {
            return false;
        };
        if self.resultado.is_some()
            || (destino.0 - origem.0).hypot(destino.1 - origem.1) > ALCANCE_OFICINA_M
            || folego < CUSTO_OFICINA_FOLEGO
            || materiais < CUSTO_OFICINA_MATERIAIS
            || recarga > 0
            || silenciado > 0
            || vida <= 0
        {
            return false;
        }
        if !oficinas.insert(comando.peer_id) {
            return false;
        }
        if let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) {
            jogador.folego -= CUSTO_OFICINA_FOLEGO;
            jogador.materiais -= CUSTO_OFICINA_MATERIAIS;
            jogador.oficina_recarga_ticks = RECARGA_OFICINA_TICKS;
            jogador.oficina_destino = Some(destino);
            jogador.oficina_ticks = 0;
        }
        true
    }
    /// Avança a recarga, os buffs, a canalização e a duração das bancas.
    ///
    /// No completion (60 ticks) cria a `Oficina` no destino com 1350 ticks.
    /// Cancela a canalização sem devolver custo quando o jogador morre, fica
    /// silenciado, se afasta além de 3 m ou a partida acaba
    /// (`[HIPÓTESE]`/GDD §10.3, ciclo 102).
    fn avancar_oficinas(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.oficina_recarga_ticks = jogador.oficina_recarga_ticks.saturating_sub(1).max(0);
            jogador.alavanca_ticks = jogador.alavanca_ticks.saturating_sub(1).max(0);
            jogador.racao_ticks = jogador.racao_ticks.saturating_sub(1).max(0);
        }
        if self.resultado.is_some() {
            for jogador in self.jogadores.values_mut() {
                jogador.oficina_ticks = 0;
                jogador.oficina_destino = None;
            }
        } else {
            let alvos: Vec<(u64, (f64, f64))> = self
                .jogadores
                .iter()
                .filter_map(|(&peer_id, jogador)| {
                    jogador.oficina_destino.map(|destino| (peer_id, destino))
                })
                .collect();
            let mut concluidas: Vec<(u64, (f64, f64))> = Vec::new();
            for (peer_id, destino) in alvos {
                let valido = self.jogadores.get(&peer_id).is_some_and(|jogador| {
                    (destino.0 - jogador.posicao.0).hypot(destino.1 - jogador.posicao.1)
                        <= ALCANCE_OFICINA_M
                });
                let Some(jogador) = self.jogadores.get_mut(&peer_id) else {
                    continue;
                };
                if jogador.vida <= 0 || jogador.silenciado_ticks > 0 || !valido {
                    jogador.oficina_ticks = 0;
                    jogador.oficina_destino = None;
                    continue;
                }
                jogador.oficina_ticks += 1;
                if jogador.oficina_ticks >= TICKS_CANALIZACAO_OFICINA {
                    jogador.oficina_ticks = 0;
                    jogador.oficina_destino = None;
                    concluidas.push((peer_id, destino));
                }
            }
            for (peer_id, posicao) in concluidas {
                let equipe = self
                    .jogadores
                    .get(&peer_id)
                    .map_or(0, |jogador| jogador.equipe);
                let id = self.proxima_oficina_id;
                self.proxima_oficina_id = self.proxima_oficina_id.saturating_add(1);
                self.oficinas.insert(
                    id,
                    Oficina {
                        id,
                        dono: peer_id,
                        equipe,
                        posicao,
                        // O tick de criação consome a unidade extra.
                        ticks_restantes: DURACAO_OFICINA_TICKS + 1,
                    },
                );
            }
        }
        let ids: Vec<u64> = self.oficinas.keys().copied().collect();
        for id in ids {
            let expirar = self.oficinas.get_mut(&id).is_some_and(|oficina| {
                oficina.ticks_restantes -= 1;
                oficina.ticks_restantes <= 0
            });
            if expirar {
                self.oficinas.remove(&id);
            }
        }
    }
    /// Compra um item tier 1 numa banca aliada.
    ///
    /// O destino identifica a banca (a até 5 m dela) e o jogador precisa
    /// estar no mesmo raio. Debita a reserva do time e os saldos do jogador,
    /// aplicando o efeito do item (`[HIPÓTESE]`/GDD §11.5, ciclo 102).
    fn comprar_item(
        &mut self,
        comando: &Comando,
        item: ItemOficina,
        compras: &mut BTreeSet<u64>,
    ) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        if self.oficina_em_alcance(destino, comando.peer_id).is_none() {
            return false;
        }
        let (preco_ouro, preco_materiais, preco_suprimentos) = item.precos();
        let Some(jogador) = self.jogadores.get(&comando.peer_id) else {
            return false;
        };
        if jogador.vida <= 0
            || self.ouro < preco_ouro
            || jogador.materiais < preco_materiais
            || jogador.suprimentos < preco_suprimentos
        {
            return false;
        }
        // A cota só é consumida por uma compra válida.
        if !compras.insert(comando.peer_id) {
            return false;
        }
        self.ouro -= preco_ouro;
        if let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) {
            jogador.materiais -= preco_materiais;
            jogador.suprimentos -= preco_suprimentos;
            match item {
                ItemOficina::Bandagem => {
                    jogador.vida = (jogador.vida + CURA_BANDAGEM).min(VIDA_MAXIMA);
                }
                ItemOficina::Alavanca => jogador.alavanca_ticks = DURACAO_ALAVANCA_TICKS,
                ItemOficina::Racao => jogador.racao_ticks = DURACAO_RACAO_TICKS,
            }
        }
        true
    }
    /// Primeira banca ativa da equipe de `peer_id` a até 5 m de `ponto` e do
    /// próprio jogador (GDD §10.3: aliados a até 5 m da banca compram).
    fn oficina_em_alcance(&self, ponto: (f64, f64), peer_id: u64) -> Option<u64> {
        let jogador = self.jogadores.get(&peer_id)?;
        self.oficinas
            .values()
            .find(|oficina| {
                oficina.equipe == jogador.equipe
                    && dentro_do_alcance(oficina.posicao, ponto, RAIO_OFICINA_M)
                    && dentro_do_alcance(jogador.posicao, oficina.posicao, RAIO_OFICINA_M)
            })
            .map(|oficina| oficina.id)
    }
    fn aplicar_ferramentas_agricolas(
        &mut self,
        comando: &Comando,
        ferramentas: &mut BTreeSet<u64>,
    ) -> bool {
        let Some((folego, recarga)) = self
            .jogadores
            .get(&comando.peer_id)
            .map(|jogador| (jogador.folego, jogador.ferramentas_recarga_ticks))
        else {
            return false;
        };
        if folego < CUSTO_FERRAMENTAS_FOLEGO || recarga > 0 {
            return false;
        }
        if !ferramentas.insert(comando.peer_id) {
            return false;
        }
        let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) else {
            return false;
        };
        jogador.folego -= CUSTO_FERRAMENTAS_FOLEGO;
        jogador.ferramentas_recarga_ticks = RECARGA_FERRAMENTAS_TICKS;
        jogador.postura = Some(match jogador.postura {
            None | Some(PosturaAgricola::Familiaridade) => PosturaAgricola::Enxada,
            Some(PosturaAgricola::Enxada) => PosturaAgricola::Familiaridade,
        });
        let rotulo = match jogador.postura {
            Some(PosturaAgricola::Enxada) => "enxada",
            _ => "familiaridade",
        };
        self.sinais.push_back(format!(
            "ferramentas_agricolas:{}:{rotulo}",
            comando.peer_id
        ));
        true
    }

    /// Aplica `escudo` a si mesmo ou a um aliado, no máximo uma vez por tick.
    ///
    /// Exige `destino` na posição de um jogador a até `ALCANCE_ESCUDO_M` (3 m),
    /// Fôlego suficiente e recarga zerada. Absorção e duração são atribuídas,
    /// nunca acumuladas, e a recarga é própria de cada conjurador. Retorna
    /// `true` somente quando o efeito foi aplicado, para que os monotônicos
    /// avancem apenas em comando aceito.
    fn aplicar_escudo(&mut self, comando: &Comando, escudos: &mut BTreeSet<u64>) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        let Some((origem, folego, recarga)) = self.jogadores.get(&comando.peer_id).map(|jogador| {
            (
                jogador.posicao,
                jogador.folego,
                jogador.escudo_recarga_ticks,
            )
        }) else {
            return false;
        };
        if folego < CUSTO_ESCUDO_FOLEGO || recarga > 0 {
            return false;
        }
        let alvo = if ponto_igual(destino, origem) {
            comando.peer_id
        } else {
            let Some(alvo) = self
                .jogadores
                .iter()
                .find(|(_, jogador)| ponto_igual(jogador.posicao, destino))
                .map(|(&peer_id, _)| peer_id)
            else {
                return false;
            };
            alvo
        };
        if (destino.0 - origem.0).hypot(destino.1 - origem.1) > ALCANCE_ESCUDO_M {
            return false;
        }
        // A cota só é consumida depois de todas as guardas.
        if !escudos.insert(comando.peer_id) {
            return false;
        }
        if let Some(conjurador) = self.jogadores.get_mut(&comando.peer_id) {
            conjurador.folego = conjurador.folego.saturating_sub(CUSTO_ESCUDO_FOLEGO);
            conjurador.escudo_recarga_ticks = RECARGA_ESCUDO_TICKS;
            conjurador.escudo_alvo = Some(alvo);
        }
        if let Some(protegido) = self.jogadores.get_mut(&alvo) {
            protegido.escudo_pv = ABSORCAO_ESCUDO;
            protegido.escudo_ticks = TICKS_DURACAO_ESCUDO;
            protegido.escudo_alvo = Some(alvo);
        }
        true
    }

    /// Arma uma armadilha no destino, no máximo uma vez por conjurador por tick.
    ///
    /// Exige `destino` a até `ALCANCE_ARMADILHA_M` (3 m), Fôlego e Materiais
    /// suficientes, recarga zerada e menos de `MAX_ARMADILHAS_POR_JOGADOR`
    /// armadilhas ativas do conjurador. Retorna `true` somente quando a
    /// armadilha foi criada, para que os monotônicos avancem só em comando aceito.
    fn aplicar_armadilha(&mut self, comando: &Comando, armadilhas: &mut BTreeSet<u64>) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        let Some(jogador) = self.jogadores.get(&comando.peer_id) else {
            return false;
        };
        let distancia = (destino.0 - jogador.posicao.0).hypot(destino.1 - jogador.posicao.1);
        if distancia > ALCANCE_ARMADILHA_M
            || jogador.folego < CUSTO_ARMADILHA_FOLEGO
            || jogador.materiais < CUSTO_ARMADILHA_MATERIAIS
            || jogador.armadilha_recarga_ticks > 0
            || self
                .armadilhas
                .values()
                .filter(|armadilha| armadilha.dono == comando.peer_id)
                .count()
                >= MAX_ARMADILHAS_POR_JOGADOR
        {
            return false;
        }
        // A cota só é consumida depois de todas as guardas, como em `aplicar_escudo`.
        if !armadilhas.insert(comando.peer_id) {
            return false;
        }
        let id = self.proxima_armadilha_id;
        self.proxima_armadilha_id = self.proxima_armadilha_id.saturating_add(1);
        self.armadilhas.insert(
            id,
            Armadilha {
                id,
                dono: comando.peer_id,
                posicao: destino,
                ticks_armar: TICKS_ARMAR_ARMADILHA,
                ticks_restantes: TICKS_DURACAO_ARMADILHA,
                inoperante_ticks: 0,
            },
        );
        if let Some(conjurador) = self.jogadores.get_mut(&comando.peer_id) {
            conjurador.folego = conjurador.folego.saturating_sub(CUSTO_ARMADILHA_FOLEGO);
            conjurador.materiais = conjurador
                .materiais
                .saturating_sub(CUSTO_ARMADILHA_MATERIAIS);
            conjurador.armadilha_recarga_ticks = RECARGA_ARMADILHA_TICKS;
        }
        true
    }

    /// Decrementa uma vez por tick marcas e recargas, em ordem estável de
    /// `id` dos PNJs e `peer_id` dos jogadores (`[HIPÓTESE]`/protótipo).
    fn avancar_analises_materialistas(&mut self) {
        for pnj in self.pnjs.values_mut() {
            pnj.marca_ticks = pnj.marca_ticks.saturating_sub(1).max(0);
            pnj.confuso_ticks = pnj.confuso_ticks.saturating_sub(1).max(0);
            pnj.lentidao_ticks = pnj.lentidao_ticks.saturating_sub(1).max(0);
            pnj.inoperante_ticks = pnj.inoperante_ticks.saturating_sub(1).max(0);
        }
        for jogador in self.jogadores.values_mut() {
            let recarga = jogador.analise_recarga_ticks.saturating_sub(1).max(0);
            jogador.analise_recarga_ticks = recarga;
            let recarga_rumores = jogador.rumores_recarga_ticks.saturating_sub(1).max(0);
            jogador.rumores_recarga_ticks = recarga_rumores;
        }
    }

    /// Decrementa uma vez por tick a duração e a recarga de `escudo`.
    ///
    /// A ordem é a de `peer_id` no `BTreeMap`. Ao expirar, absorção e alvo são
    /// limpos; a recarga chega a zero no tick `T + RECARGA_ESCUDO_TICKS`, quando
    /// o alvo registrado pelo conjurador também é limpo. Essa limpeza ocorre só
    /// na transição para zero: um protegido que não conjurou não tem recarga
    /// própria e preserva o alvo enquanto o escudo estiver ativo.
    fn avancar_escudos(&mut self) {
        for jogador in self.jogadores.values_mut() {
            if jogador.escudo_ticks > 0 {
                jogador.escudo_ticks -= 1;
                if jogador.escudo_ticks == 0 {
                    jogador.escudo_pv = 0;
                    jogador.escudo_alvo = None;
                }
            }
            let recarga_anterior = jogador.escudo_recarga_ticks;
            jogador.escudo_recarga_ticks = recarga_anterior.saturating_sub(1).max(0);
            if recarga_anterior > 0 && jogador.escudo_recarga_ticks == 0 {
                jogador.escudo_alvo = None;
            }
        }
    }

    /// Decrementa a lentidão e a recarga da Carga de Piquete em um tick.
    fn avancar_carga_piquete(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.lentidao_ticks = jogador.lentidao_ticks.saturating_sub(1).max(0);
            jogador.carga_recarga_ticks = jogador.carga_recarga_ticks.saturating_sub(1).max(0);
        }
    }

    /// Decrementa a recarga das Ferramentas Agrícolas em um tick.
    fn avancar_ferramentas_agricolas(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.ferramentas_recarga_ticks =
                jogador.ferramentas_recarga_ticks.saturating_sub(1).max(0);
            jogador.escambo_recarga_ticks = jogador.escambo_recarga_ticks.saturating_sub(1).max(0);
            jogador.monopolio_recarga_ticks =
                jogador.monopolio_recarga_ticks.saturating_sub(1).max(0);
        }
    }

    /// Decrementa a invisibilidade e a recarga da Fuga pelas Sombras em um tick.
    fn avancar_fuga_sombras(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.invisivel_ticks = jogador.invisivel_ticks.saturating_sub(1).max(0);
            jogador.fuga_recarga_ticks = jogador.fuga_recarga_ticks.saturating_sub(1).max(0);
            jogador.greve_recarga_ticks = jogador.greve_recarga_ticks.saturating_sub(1).max(0);
            jogador.revelado_ticks = jogador.revelado_ticks.saturating_sub(1).max(0);
        }
    }

    /// Decrementa a recarga e a duração das Linhas de Defesa em um tick.
    ///
    /// A linha expira quando `ticks_restantes` chega a zero
    /// (`[HIPÓTESE]`/GDD §10.6, ciclo 090).
    fn avancar_linhas_defesa(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.linha_defesa_recarga_ticks =
                jogador.linha_defesa_recarga_ticks.saturating_sub(1).max(0);
        }
        for linha in self.linhas_defesa.values_mut() {
            linha.ticks_restantes = linha.ticks_restantes.saturating_sub(1).max(0);
        }
        self.linhas_defesa
            .retain(|_, linha| linha.ticks_restantes > 0);
    }

    /// Decrementa a recarga e a moral do Discurso Inspirador e avança a
    /// propaganda dos Súditos sob moral em um tick (`[HIPÓTESE]`/GDD §10.2,
    /// ciclo 092).
    fn avancar_discurso(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.discurso_recarga_ticks =
                jogador.discurso_recarga_ticks.saturating_sub(1).max(0);
            jogador.moral_ticks = jogador.moral_ticks.saturating_sub(1).max(0);
        }
        // Súditos sob moral panfletam: a propaganda avança um tick extra por
        // tick (adaptação declarada — o `sim` não tem ataque de Súdito a
        // estruturas). A conversão segue a regra existente do limiar.
        for sudito in self.suditos.values_mut() {
            if sudito.moral_ticks > 0 {
                sudito.moral_ticks -= 1;
                if !sudito.convertido {
                    sudito.propaganda_ticks += 1;
                    if sudito.propaganda_ticks == TICKS_PROPAGANDA {
                        sudito.convertido = true;
                    }
                }
            }
        }
    }

    /// Decrementa arme, duração, recarga e imobilização em um tick e dispara
    /// armadilhas prontas contra inimigos a até `RAIO_ARMADILHA_M`.
    ///
    /// A ordem é a de `id` das armadilhas e de `peer_id` dos jogadores. Aliados
    /// (mesma `equipe` do dono) atravessam a armadilha sem ativá-la; ao disparar,
    /// a armadilha é removida e o inimigo fica imobilizado por 60 ticks.
    fn avancar_armadilhas(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.armadilha_recarga_ticks =
                jogador.armadilha_recarga_ticks.saturating_sub(1).max(0);
            jogador.imobilizado_ticks = jogador.imobilizado_ticks.saturating_sub(1).max(0);
        }
        let ids: Vec<u64> = self.armadilhas.keys().copied().collect();
        let mut disparos: Vec<(u64, Option<u64>)> = Vec::new();
        for id in ids {
            let Some(armadilha) = self.armadilhas.get_mut(&id) else {
                continue;
            };
            if armadilha.inoperante_ticks > 0 {
                armadilha.inoperante_ticks = armadilha.inoperante_ticks.saturating_sub(1).max(0);
                continue;
            }
            if armadilha.ticks_restantes > 0 {
                armadilha.ticks_restantes -= 1;
            }
            if armadilha.ticks_restantes == 0 {
                disparos.push((id, None));
                continue;
            }
            if armadilha.ticks_armar > 0 {
                armadilha.ticks_armar -= 1;
                if armadilha.ticks_armar > 0 {
                    continue;
                }
            }
            let Some(equipe_dono) = self.jogadores.get(&armadilha.dono).map(|j| j.equipe) else {
                continue;
            };
            let posicao = armadilha.posicao;
            let vitima = self
                .jogadores
                .iter()
                .find(|(&peer_id, jogador)| {
                    peer_id != armadilha.dono
                        && jogador.equipe != equipe_dono
                        && (jogador.posicao.0 - posicao.0).hypot(jogador.posicao.1 - posicao.1)
                            <= RAIO_ARMADILHA_M
                })
                .map(|(&peer_id, _)| peer_id);
            if let Some(peer_id) = vitima {
                disparos.push((id, Some(peer_id)));
            }
        }
        for (id, vitima) in disparos {
            self.armadilhas.remove(&id);
            if let Some(peer_id) = vitima {
                if let Some(jogador) = self.jogadores.get_mut(&peer_id) {
                    jogador.imobilizado_ticks = TICKS_IMOBILIZACAO_ARMADILHA;
                }
            }
        }
    }

    /// Avança a defesa das barricadas intactas, creditando autogestão a cada 300 ticks.
    fn fase_defesa(&mut self) {
        for barreira in self.barreiras.values_mut() {
            if barreira.pv <= 0 || barreira.ticks_restantes <= 0 {
                barreira.defesa_ticks = 0;
                continue;
            }
            // `fase_finish` remove a barricada quando `ticks_restantes` chega a
            // 1 neste tick: não acumular nem creditar defesa que não sobrevive.
            if barreira.ticks_restantes <= 1 {
                barreira.defesa_ticks = 0;
                continue;
            }
            let Some(jogador) = self.jogadores.get_mut(&barreira.dono) else {
                barreira.defesa_ticks = 0;
                continue;
            };
            if !ponto_igual(jogador.posicao, barreira.posicao) {
                barreira.defesa_ticks = 0;
                continue;
            }
            barreira.defesa_ticks += 1;
            if barreira.defesa_ticks >= TICKS_AUTOGESTAO_POR_PONTO {
                jogador.pontos_autogestao = jogador
                    .pontos_autogestao
                    .saturating_add(PONTOS_AUTOGESTAO_POR_DEFESA);
                barreira.defesa_ticks = 0;
            }
        }
    }

    /// Avança a cadência dos PNJs ativos e resolve seus ataques em ordem de `id`.
    ///
    /// Ao atingir `TICKS_ATAQUE_PNJ`, o PNJ atinge o primeiro jogador em ordem de
    /// `peer_id` dentro de `ALCANCE_ATAQUE_PNJ_M` (2 m) e zera o contador. Sem
    /// alvo em alcance, o contador também zera, sem dano. PNJ confuso por
    /// `espalhar_rumores` nunca ataca jogador: atinge o outro PNJ ativo mais
    /// próximo em alcance (desempate por distância e depois `id`); sem alvo
    /// assim, não causa dano.
    fn fase_ataque_pnjs(&mut self) {
        // Enfraquecimento do Plano Mestre: dano de PNJ reduzido (10% por acúmulo).
        let dano_pnj = self.dano_ataque_pnj_efetivo();
        let tick_corrente = u64::try_from(self.tick).unwrap_or(0);
        let ids: Vec<u64> = self
            .pnjs
            .values()
            .filter(|pnj| pnj.ativo)
            .map(|pnj| pnj.id)
            .collect();
        for id in ids {
            let Some(pnj) = self.pnjs.get_mut(&id) else {
                continue;
            };
            if !pnj.ativo {
                continue;
            }
            if pnj.inoperante_ticks > 0 {
                continue;
            }
            // Enxada (GDD §10.5): PNJ lento avança a cadência em 4 de cada
            // 5 ticks — salto determinístico por tick+id, sem estado novo.
            if pnj.lentidao_ticks == 0 || (tick_corrente + id) % 5 != 4 {
                pnj.ataque_ticks += 1;
            }
            if pnj.ataque_ticks < TICKS_ATAQUE_PNJ {
                continue;
            }
            pnj.ataque_ticks = 0;
            let origem = pnj.posicao;
            // Defensor de elite bate mais forte (`[HIPÓTESE]`/protótipo, spec 133).
            let dano = if pnj.elite {
                dano_pnj.saturating_mul(MULTIPLICADOR_DANO_ELITE)
            } else {
                dano_pnj
            };
            if pnj.confuso_ticks > 0 {
                let mut melhor: Option<(f64, u64)> = None;
                for outro in self.pnjs.values() {
                    if !outro.ativo || outro.id == id {
                        continue;
                    }
                    let distancia = (outro.posicao.0 - origem.0).hypot(outro.posicao.1 - origem.1);
                    if distancia > ALCANCE_ATAQUE_PNJ_M {
                        continue;
                    }
                    let candidata = (distancia, outro.id);
                    let substituir = match melhor {
                        None => true,
                        Some((melhor_distancia, melhor_id)) => {
                            candidata.0.total_cmp(&melhor_distancia) == std::cmp::Ordering::Less
                                || (candidata.0.total_cmp(&melhor_distancia)
                                    == std::cmp::Ordering::Equal
                                    && candidata.1 < melhor_id)
                        }
                    };
                    if substituir {
                        melhor = Some(candidata);
                    }
                }
                if let Some((_, alvo_pnj)) = melhor {
                    // Via `aplicar_dano_a_pnj`: vítima marcada pela Análise
                    // sofre o bônus de 25% como em qualquer dano ([HIPÓTESE]).
                    let _ = self.aplicar_dano_a_pnj(alvo_pnj, dano);
                }
                continue;
            }
            let alvo = self
                .jogadores
                .iter()
                .filter(|(_, jogador)| {
                    (jogador.posicao.0 - origem.0).hypot(jogador.posicao.1 - origem.1)
                        <= ALCANCE_ATAQUE_PNJ_M
                })
                .map(|(&peer_id, _)| peer_id)
                .min();
            if let Some(peer_id) = alvo {
                // O absorvido pelo escudo é descartado: a vida já foi debitada.
                let _ = self.aplicar_dano_a_jogador(peer_id, dano);
            }
        }
    }

    /// Avança o controle das ilhas pela presença de Súdito convertido.
    ///
    /// Protótipo sem mapa: qualquer Súdito com `convertido == true` conta como
    /// presença global em todas as ilhas. A contagem é contínua: um tick sem
    /// presença zera o progresso e sinaliza a perda das ilhas afetadas.
    fn fase_controle_ilhas(&mut self) {
        let presenca = self.suditos.values().any(|sudito| sudito.convertido);
        // Ilha capturada pelo Desafio das Alavancas permanece controlada mesmo
        // sem presença contínua de Súdito convertido.
        let capturadas: BTreeSet<u64> = self
            .desafios_alavanca
            .values()
            .filter(|desafio| desafio.capturada)
            .map(|desafio| desafio.ilha_id)
            .collect();
        let Self {
            ilhas,
            ilhas_reconquistadas,
            sinais,
            ..
        } = &mut *self;
        for (id, ilha) in ilhas.iter_mut() {
            if capturadas.contains(id) {
                continue;
            }
            if presenca {
                if ilha.controle_ticks < TICKS_CONTROLE_ILHA {
                    ilha.controle_ticks += 1;
                }
                if ilha.controle_ticks == TICKS_CONTROLE_ILHA && !ilha.controlada {
                    ilha.controlada = true;
                    sinais.push_back(format!("ilha_convertida:{id}"));
                }
            } else {
                if ilha.controlada || ilha.controle_ticks > 0 {
                    sinais.push_back(format!("ilha_perdida:{id}"));
                    ilhas_reconquistadas.insert(*id);
                }
                ilha.controlada = false;
                ilha.controle_ticks = 0;
            }
        }
    }

    /// Aplica um comando de coleta, no máximo uma vez por jogador a cada tick.
    fn aplicar_coleta(&mut self, comando: &Comando, avancada: &mut BTreeSet<u64>) {
        if avancada.contains(&comando.peer_id) {
            return;
        }
        let Some(ponto) = comando.destino else {
            return;
        };
        let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) else {
            return;
        };
        if !ponto_igual(ponto, jogador.posicao) {
            return;
        }
        jogador.coleta_ticks = match jogador.coleta_ponto {
            Some(anterior) if ponto_igual(anterior, ponto) => jogador.coleta_ticks,
            _ => 0,
        };
        jogador.coleta_ponto = Some(ponto);
        jogador.coleta_ticks += if jogador.coleta_eficiente_ticks > 0 {
            2
        } else {
            1
        };
        avancada.insert(comando.peer_id);
        if jogador.coleta_ticks >= TICKS_COLETA {
            self.concluir_coleta(comando.peer_id);
        }
    }

    /// Aplica `coleta_eficiente`, no máximo uma vez por jogador a cada tick.
    fn aplicar_coleta_eficiente(
        &mut self,
        comando: &Comando,
        ativacoes: &mut BTreeSet<u64>,
    ) -> bool {
        if ativacoes.contains(&comando.peer_id) {
            return false;
        }
        let Some(jogador) = self.jogadores.get(&comando.peer_id) else {
            return false;
        };
        if validar_coleta_eficiente(self, jogador, comando.destino).is_err() {
            return false;
        }
        if !ativacoes.insert(comando.peer_id) {
            return false;
        }
        let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) else {
            return false;
        };
        jogador.folego = jogador.folego.saturating_sub(CUSTO_COLETA_EFICIENTE_FOLEGO);
        jogador.coleta_eficiente_ticks = TICKS_BUFF_COLETA_EFICIENTE;
        jogador.coleta_eficiente_recarga_ticks = RECARGA_COLETA_EFICIENTE_TICKS;
        // A unidade extra é consumida por `fase_finish` no próprio tick da ação.
        jogador.combate_ticks = TICKS_COMBATE + 1;
        true
    }

    /// Registra o crítico da Ilha Meio: debita Fôlego e grava o tick corrente.
    ///
    /// Sem efeito sobre resultado, loot ou pessoas (BF-009a); retorna `false`
    /// sem mutar quando a validação falha ou a ação já ocorreu neste tick.
    fn aplicar_critico_ilha_meio(
        &mut self,
        comando: &Comando,
        criticos: &mut BTreeSet<u64>,
    ) -> bool {
        if criticos.contains(&comando.peer_id) {
            return false;
        }
        let Some(jogador) = self.jogadores.get(&comando.peer_id) else {
            return false;
        };
        if validar_critico_ilha_meio(self, jogador).is_err() {
            return false;
        }
        if !criticos.insert(comando.peer_id) {
            return false;
        }
        let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) else {
            return false;
        };
        jogador.folego = jogador.folego.saturating_sub(CUSTO_CRITICO_FOLEGO);
        jogador.critico_ilha_meio = Some(self.tick);
        true
    }

    /// Aplica a Fuga pelas Sombras: debita Fôlego, inicia a recarga e concede
    /// invisibilidade estendida havendo barricada a até 3 m do jogador.
    ///
    /// Retorna `false` sem mutar quando a validação falha ou a ação já
    /// ocorreu neste tick. Sem efeito sobre resultado, loot ou pessoas.
    fn aplicar_fuga_pelas_sombras(&mut self, comando: &Comando, fugas: &mut BTreeSet<u64>) -> bool {
        if fugas.contains(&comando.peer_id) {
            return false;
        }
        let Some(jogador) = self.jogadores.get(&comando.peer_id) else {
            return false;
        };
        if validar_fuga_pelas_sombras(self, jogador).is_err() {
            return false;
        }
        let perto_de_barricada = self.barreiras.values().any(|barreira| {
            dentro_do_alcance(jogador.posicao, barreira.posicao, ALCANCE_ESTRUTURA_FUGA_M)
        });
        if !fugas.insert(comando.peer_id) {
            return false;
        }
        let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) else {
            return false;
        };
        jogador.folego = jogador.folego.saturating_sub(CUSTO_FUGA_FOLEGO);
        jogador.fuga_recarga_ticks = RECARGA_FUGA_TICKS;
        jogador.invisivel_ticks = if perto_de_barricada {
            TICKS_FUGA_ESTRUTURA
        } else {
            TICKS_FUGA_BASE
        };
        true
    }

    /// Avança um tick as coletas em curso, sem depender de comandos.
    fn avancar_coletas_automaticas(&mut self, avancada: &mut BTreeSet<u64>) {
        let mut concluidas: Vec<u64> = Vec::new();
        for (&peer_id, jogador) in &mut self.jogadores {
            if avancada.contains(&peer_id) {
                continue;
            }
            let Some(ponto) = jogador.coleta_ponto else {
                continue;
            };
            if !ponto_igual(ponto, jogador.posicao) {
                jogador.coleta_ticks = 0;
                jogador.coleta_ponto = None;
                continue;
            }
            jogador.coleta_ticks += if jogador.coleta_eficiente_ticks > 0 {
                2
            } else {
                1
            };
            avancada.insert(peer_id);
            if jogador.coleta_ticks >= TICKS_COLETA {
                concluidas.push(peer_id);
            }
        }
        for peer_id in concluidas {
            self.concluir_coleta(peer_id);
        }
    }

    /// Inicia ou sustenta a canalização de um ciclo no ponto de coleta.
    ///
    /// O primeiro comando aceito fixa o coletor; comandos de outros peers são
    /// ignorados enquanto o ciclo corre e a progressão acontece em
    /// [`Mundo::avancar_pontos_coleta`].
    fn aplicar_coleta_ponto(&mut self, comando: &Comando) {
        let Some(ponto) = comando.destino else {
            return;
        };
        let Some(id) = self.ponto_coleta_id_em_ponto(ponto) else {
            return;
        };
        let Some(jogador) = self.jogadores.get(&comando.peer_id) else {
            return;
        };
        if !dentro_do_alcance(jogador.posicao, ponto, ALCANCE_PONTO_COLETA_M) {
            return;
        }
        let Some(estado) = self.pontos_coleta.get_mut(&id) else {
            return;
        };
        if estado.monopolio_ticks > 0 && estado.monopolio_dono != Some(comando.peer_id) {
            return;
        }
        if estado.recarga_ticks > 0 || estado.ciclos_restantes == 0 {
            return;
        }
        if estado.coletor.is_none() {
            estado.coletor = Some(comando.peer_id);
            estado.ciclo_ticks = 0;
        }
    }

    /// Avança um tick os ciclos dos pontos de coleta, sem depender de comandos.
    ///
    /// Sair do alcance cancela o ciclo sem crédito; completar
    /// [`TICKS_CICLO_PONTO_COLETA`] credita [`MATERIAIS_POR_CICLO_PONTO`] ao
    /// coletor e consome um ciclo do estoque. Ao zerar o estoque o ponto entra
    /// em recarga de [`TICKS_RECARGA_PONTO_COLETA`] ticks.
    fn avancar_pontos_coleta(&mut self) {
        let mut creditos: Vec<(u64, i64)> = Vec::new();
        let mut esgotados: Vec<u64> = Vec::new();
        for (&id, estado) in &mut self.pontos_coleta {
            if estado.recarga_ticks > 0 {
                estado.recarga_ticks = estado.recarga_ticks.saturating_sub(1);
                if estado.recarga_ticks == 0 {
                    estado.ciclos_restantes = CICLOS_ESTOQUE_PONTO;
                }
                continue;
            }
            let Some(coletor) = estado.coletor else {
                continue;
            };
            if estado.monopolio_ticks > 0 && estado.monopolio_dono != Some(coletor) {
                estado.coletor = None;
                estado.ciclo_ticks = 0;
                continue;
            }
            let fora_do_alcance = self.jogadores.get(&coletor).is_none_or(|jogador| {
                !dentro_do_alcance(jogador.posicao, estado.posicao, ALCANCE_PONTO_COLETA_M)
            });
            if fora_do_alcance {
                estado.coletor = None;
                estado.ciclo_ticks = 0;
                continue;
            }
            // Renda inimiga congelada pela janela (GDD §10.7, inclusive
            // Camponeses): o ciclo não avança, mas não perde progresso.
            if self.boicote_ticks > 0
                && self
                    .jogadores
                    .get(&coletor)
                    .is_some_and(|jogador| jogador.equipe != self.boicote_equipe)
            {
                continue;
            }
            estado.ciclo_ticks += 1;
            if estado.ciclo_ticks < TICKS_CICLO_PONTO_COLETA {
                continue;
            }
            estado.ciclo_ticks = 0;
            estado.ciclos_restantes = estado.ciclos_restantes.saturating_sub(1);
            creditos.push((coletor, MATERIAIS_POR_CICLO_PONTO));
            if estado.ciclos_restantes == 0 {
                estado.recarga_ticks = TICKS_RECARGA_PONTO_COLETA;
                estado.coletor = None;
                esgotados.push(id);
            }
        }
        for (peer_id, quantidade) in creditos {
            if let Some(jogador) = self.jogadores.get_mut(&peer_id) {
                jogador.materiais += quantidade;
            }
        }
        for id in esgotados {
            self.sinais.push_back(format!("ponto_esgotado:{id}"));
        }
    }

    /// Avança um tick os monopólios ativos: credita
    /// [`OURO_MONOPOLIO_POR_SEGUNDO`] ao time a cada
    /// [`TICKS_MONOPOLIO_CREDITO`] ticks e libera o ponto ao fim de
    /// [`DURACAO_MONOPOLIO_TICKS`].
    fn avancar_monopolios(&mut self) {
        let mut renda = 0;
        for ponto in self.pontos_coleta.values_mut() {
            if ponto.monopolio_ticks <= 0 {
                continue;
            }
            ponto.monopolio_ticks -= 1;
            if ponto.monopolio_ticks % TICKS_MONOPOLIO_CREDITO == 0 {
                let dono = ponto.monopolio_dono;
                let boicotado = self.boicote_ticks > 0
                    && dono.is_some_and(|dono| {
                        self.jogadores
                            .get(&dono)
                            .is_some_and(|jogador| jogador.equipe != self.boicote_equipe)
                    });
                if !boicotado {
                    renda += OURO_MONOPOLIO_POR_SEGUNDO;
                }
            }
            if ponto.monopolio_ticks == 0 {
                ponto.monopolio_dono = None;
            }
        }
        self.ouro += renda;
    }

    /// Crédito atômico e limpeza da canalização de coleta concluída.
    fn concluir_coleta(&mut self, peer_id: u64) {
        let Some(jogador) = self.jogadores.get_mut(&peer_id) else {
            return;
        };
        jogador.suprimentos += 3;
        jogador.materiais += 2;
        jogador.coleta_ticks = 0;
        jogador.coleta_ponto = None;
    }

    /// Aplica um comando de construção com guarda de saldo e débito atômico.
    fn aplicar_construcao(&mut self, comando: &Comando, avancada: &mut BTreeSet<u64>) {
        if avancada.contains(&comando.peer_id) {
            return;
        }
        let Some(ponto) = comando.destino else {
            return;
        };
        let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) else {
            return;
        };
        // Comando forjado com saldo insuficiente: não inicia a canalização.
        if jogador.materiais < CUSTO_BARREIRA_MATERIAIS {
            avancada.insert(comando.peer_id);
            return;
        }
        if !ponto_igual(ponto, jogador.posicao) {
            return;
        }
        jogador.construcao_ticks = match jogador.construcao_ponto {
            Some(anterior) if ponto_igual(anterior, ponto) => jogador.construcao_ticks,
            _ => 0,
        };
        jogador.construcao_ponto = Some(ponto);
        jogador.construcao_ticks += 1;
        avancada.insert(comando.peer_id);
        if jogador.construcao_ticks == TICKS_CONSTRUCAO_BARREIRA {
            self.concluir_construcao(comando.peer_id, ponto);
        }
    }

    /// Avança um tick as canalizações em curso, sem depender de comandos.
    fn avancar_construcoes_automaticas(&mut self, avancada: &mut BTreeSet<u64>) {
        let mut concluidas: Vec<(u64, (f64, f64))> = Vec::new();
        for (&peer_id, jogador) in &mut self.jogadores {
            let Some(ponto) = jogador.construcao_ponto else {
                continue;
            };
            if jogador.materiais < CUSTO_BARREIRA_MATERIAIS || !ponto_igual(ponto, jogador.posicao)
            {
                jogador.construcao_ticks = 0;
                jogador.construcao_ponto = None;
                continue;
            }
            jogador.construcao_ticks += 1;
            avancada.insert(peer_id);
            if jogador.construcao_ticks == TICKS_CONSTRUCAO_BARREIRA {
                concluidas.push((peer_id, ponto));
            }
        }
        for (peer_id, ponto) in concluidas {
            self.concluir_construcao(peer_id, ponto);
        }
    }

    /// Débito atômico, criação da barreira e limpeza da canalização.
    fn concluir_construcao(&mut self, peer_id: u64, ponto: (f64, f64)) {
        let Some(jogador) = self.jogadores.get_mut(&peer_id) else {
            return;
        };
        let com_saldo = jogador.materiais >= CUSTO_BARREIRA_MATERIAIS;
        if com_saldo {
            jogador.materiais -= CUSTO_BARREIRA_MATERIAIS;
        }
        jogador.construcao_ticks = 0;
        jogador.construcao_ponto = None;
        if com_saldo {
            self.criar_barreira(peer_id, ponto);
        }
    }

    /// Cria a barricada e remove a mais antiga quando o limite é excedido.
    fn criar_barreira(&mut self, dono: u64, posicao: (f64, f64)) {
        let id = self.proxima_barreira_id;
        self.proxima_barreira_id += 1;
        self.barreiras.insert(
            id,
            Barreira {
                id,
                dono,
                posicao,
                pv: PV_BARREIRA,
                // O tick de criação consome a unidade extra: o valor
                // serializado ao fim dele é `TICKS_DURACAO_BARREIRA`.
                ticks_restantes: TICKS_DURACAO_BARREIRA + 1,
                defesa_ticks: 0,
            },
        );
        if self
            .barreiras
            .values()
            .filter(|barreira| barreira.dono == dono)
            .count()
            > MAX_BARREIRAS_POR_JOGADOR
        {
            let antiga = self
                .barreiras
                .values()
                .filter(|barreira| barreira.dono == dono)
                .map(|barreira| barreira.id)
                .min();
            if let Some(id_antigo) = antiga {
                self.barreiras.remove(&id_antigo);
            }
        }
    }

    /// Aplica um comando de construção de ponte com guarda de saldo e débito atômico.
    fn aplicar_construcao_ponte(&mut self, comando: &Comando, avancada: &mut BTreeSet<u64>) {
        if avancada.contains(&comando.peer_id) {
            return;
        }
        let Some(ponto) = comando.destino else {
            return;
        };
        let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) else {
            return;
        };
        if !ponto_igual(ponto, jogador.posicao) {
            return;
        }
        // Comando forjado com saldo insuficiente: não inicia a canalização.
        if jogador.materiais < CUSTO_PONTE_MATERIAIS {
            avancada.insert(comando.peer_id);
            return;
        }
        jogador.ponte_ticks = match jogador.ponte_ponto {
            Some(anterior) if ponto_igual(anterior, ponto) => jogador.ponte_ticks,
            _ => 0,
        };
        jogador.ponte_ponto = Some(ponto);
        jogador.ponte_ticks += 1;
        avancada.insert(comando.peer_id);
        if jogador.ponte_ticks == TICKS_CONSTRUCAO_PONTE {
            self.concluir_construcao_ponte(comando.peer_id, ponto);
        }
    }

    /// Avança um tick as canalizações de ponte em curso, sem depender de comandos.
    fn avancar_construcoes_ponte_automaticas(&mut self, avancada: &mut BTreeSet<u64>) {
        let mut concluidas: Vec<(u64, (f64, f64))> = Vec::new();
        for (&peer_id, jogador) in &mut self.jogadores {
            let Some(ponto) = jogador.ponte_ponto else {
                continue;
            };
            if jogador.materiais < CUSTO_PONTE_MATERIAIS || !ponto_igual(ponto, jogador.posicao) {
                jogador.ponte_ticks = 0;
                jogador.ponte_ponto = None;
                continue;
            }
            jogador.ponte_ticks += 1;
            avancada.insert(peer_id);
            if jogador.ponte_ticks == TICKS_CONSTRUCAO_PONTE {
                concluidas.push((peer_id, ponto));
            }
        }
        for (peer_id, ponto) in concluidas {
            self.concluir_construcao_ponte(peer_id, ponto);
        }
    }

    /// Débito atômico, criação da ponte e limpeza da canalização.
    fn concluir_construcao_ponte(&mut self, peer_id: u64, ponto: (f64, f64)) {
        let Some(jogador) = self.jogadores.get_mut(&peer_id) else {
            return;
        };
        let com_saldo = jogador.materiais >= CUSTO_PONTE_MATERIAIS;
        if com_saldo {
            jogador.materiais -= CUSTO_PONTE_MATERIAIS;
        }
        jogador.ponte_ticks = 0;
        jogador.ponte_ponto = None;
        if com_saldo {
            self.criar_ponte(peer_id, ponto);
        }
    }

    /// Cria a ponte com PV e duração cheios no tick da conclusão.
    fn criar_ponte(&mut self, dono: u64, posicao: (f64, f64)) {
        let id = self.proxima_ponte_id;
        self.proxima_ponte_id += 1;
        self.pontes.insert(
            id,
            Ponte {
                id,
                dono,
                posicao,
                pv: PV_PONTE,
                // O tick de criação consome a unidade extra: o valor
                // serializado ao fim dele é `TICKS_DURACAO_PONTE`.
                ticks_restantes: TICKS_DURACAO_PONTE + 1,
            },
        );
    }

    /// Encontra o Súdito em `ponto`, preferindo o menor `id` em caso de empate.
    fn sudito_id_em_ponto(&self, ponto: (f64, f64)) -> Option<u64> {
        self.suditos
            .iter()
            .find(|(_, sudito)| ponto_igual(sudito.posicao, ponto))
            .map(|(&id, _)| id)
    }

    /// Encontra o PNJ ativo em `ponto`, preferindo o menor `id` em caso de empate.
    fn pnj_id_ativo_em_ponto(&self, ponto: (f64, f64)) -> Option<u64> {
        self.pnjs
            .iter()
            .find(|(_, pnj)| pnj.ativo && ponto_igual(pnj.posicao, ponto))
            .map(|(&id, _)| id)
    }

    /// Fixa o alvo e avança a exposição em um tick, no máximo uma vez por Súdito.
    fn aplicar_propaganda(&mut self, comando: &Comando, avancada: &mut BTreeSet<u64>) {
        let Some(ponto) = comando.destino else {
            return;
        };
        let Some(id) = self.sudito_id_em_ponto(ponto) else {
            return;
        };
        let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) else {
            return;
        };
        if !ponto_igual(ponto, jogador.posicao) {
            return;
        }
        jogador.propaganda_alvo = Some(id);
        if avancada.contains(&id) {
            return;
        }
        avancada.insert(id);
        self.avancar_propaganda_sudito(id);
    }

    /// Avança a exposição automática enquanto o jogador permanece no ponto do alvo.
    fn avancar_propagandas_automaticas(&mut self, avancada: &mut BTreeSet<u64>) {
        let alvos: Vec<(u64, u64, (f64, f64))> = self
            .jogadores
            .iter()
            .filter_map(|(&peer_id, jogador)| {
                jogador
                    .propaganda_alvo
                    .map(|id| (peer_id, id, jogador.posicao))
            })
            .collect();
        for (peer_id, id, posicao) in alvos {
            let Some(sudito) = self.suditos.get(&id) else {
                continue;
            };
            if !ponto_igual(sudito.posicao, posicao) {
                if let Some(jogador) = self.jogadores.get_mut(&peer_id) {
                    jogador.propaganda_alvo = None;
                }
                continue;
            }
            if avancada.contains(&id) {
                continue;
            }
            avancada.insert(id);
            self.avancar_propaganda_sudito(id);
        }
    }

    /// Avança a exposição e converte o Súdito ao atingir o limiar canônico.
    fn avancar_propaganda_sudito(&mut self, id: u64) {
        let Some(sudito) = self.suditos.get_mut(&id) else {
            return;
        };
        if sudito.convertido {
            return;
        }
        sudito.propaganda_ticks += 1;
        if sudito.propaganda_ticks == TICKS_PROPAGANDA {
            sudito.convertido = true;
        }
    }

    /// Encontra o Nó em `ponto`, preferindo o menor `id` em caso de empate.
    /// Identifica o ponto de coleta cuja posição coincide com `ponto`.
    fn ponto_coleta_id_em_ponto(&self, ponto: (f64, f64)) -> Option<u64> {
        self.pontos_coleta
            .iter()
            .find(|(_, estado)| ponto_igual(estado.posicao, ponto))
            .map(|(&id, _)| id)
    }

    /// Indica se `posicao` está no Delta (Ilha Inferior) para a Familiaridade:
    /// a até [`ALCANCE_DELTA_M`] de um Ponto de Coleta — pontos só existem na
    /// Ilha Inferior (adaptação declarada, molde Resiliência/069; ciclo 088).
    fn dentro_do_delta(&self, posicao: (f64, f64)) -> bool {
        self.pontos_coleta
            .values()
            .any(|ponto| dentro_do_alcance(posicao, ponto.posicao, ALCANCE_DELTA_M))
    }

    fn no_id_em_ponto(&self, ponto: (f64, f64)) -> Option<u64> {
        self.nos
            .iter()
            .find(|(_, no)| ponto_igual(no.posicao, ponto))
            .map(|(&id, _)| id)
    }

    /// Fixa o alvo e avança a Propaganda em um tick, no máximo uma vez por Nó.
    fn aplicar_propaganda_no(&mut self, comando: &Comando, avancada: &mut BTreeSet<u64>) {
        let Some(ponto) = comando.destino else {
            return;
        };
        let Some(id) = self.no_id_em_ponto(ponto) else {
            return;
        };
        let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) else {
            return;
        };
        if !ponto_igual(ponto, jogador.posicao) {
            return;
        }
        jogador.no_alvo = Some(id);
        jogador.no_acao_no = AcaoNo::Propaganda;
        if avancada.contains(&id) {
            return;
        }
        avancada.insert(id);
        self.avancar_propaganda_no(id);
    }

    /// Avança a Propaganda automática enquanto o jogador permanece no ponto do Nó.
    fn avancar_propagandas_no_automaticas(&mut self, avancada: &mut BTreeSet<u64>) {
        let alvos: Vec<(u64, u64, (f64, f64), AcaoNo)> = self
            .jogadores
            .iter()
            .filter_map(|(&peer_id, jogador)| {
                jogador
                    .no_alvo
                    .map(|id| (peer_id, id, jogador.posicao, jogador.no_acao_no))
            })
            .collect();
        for (peer_id, id, posicao, acao) in alvos {
            let Some(no) = self.nos.get(&id) else {
                continue;
            };
            if !ponto_igual(no.posicao, posicao) {
                if let Some(jogador) = self.jogadores.get_mut(&peer_id) {
                    jogador.no_alvo = None;
                }
                continue;
            }
            let sem_propaganda_previa = acao == AcaoNo::Ataque && no.propaganda_ticks == 0;
            if no.convertido
                || no.inativo_ticks > 0
                || avancada.contains(&id)
                || sem_propaganda_previa
            {
                continue;
            }
            avancada.insert(id);
            self.avancar_propaganda_no(id);
        }
    }

    /// Avança a exposição e converte o Nó ao atingir o limiar de protótipo.
    fn avancar_propaganda_no(&mut self, id: u64) {
        let convertido_agora = {
            let Some(no) = self.nos.get_mut(&id) else {
                return;
            };
            if no.convertido || no.inativo_ticks > 0 {
                return;
            }
            no.propaganda_ticks = (no.propaganda_ticks + 1).min(TICKS_PROPAGANDA_NO);
            no.convertido = no.propaganda_ticks == TICKS_PROPAGANDA_NO;
            no.convertido
        };
        if convertido_agora {
            if self.nos.len() == TOTAL_NOS && self.nos.values().all(|no| no.convertido) {
                // O último Nó deixa a barra em 10 para o pulso final do tick seguinte.
                self.resistencia_ideologica = Self::resistencia_pre_pulso();
            } else {
                self.resistencia_ideologica = self
                    .resistencia_ideologica
                    .saturating_sub(CONTRIBUICAO_NO)
                    .max(PISO_DANO_COM_NOS);
            }
        }
    }

    /// Fixa o alvo e aplica dano limitado, sem converter o Nó nem apagar Propaganda.
    /// Dano nulo não inicia inatividade.
    fn aplicar_atacar_no(&mut self, comando: &Comando, avancada: &mut BTreeSet<u64>) {
        let Some(ponto) = comando.destino else {
            return;
        };
        let Some(id) = self.no_id_em_ponto(ponto) else {
            return;
        };
        let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) else {
            return;
        };
        if !ponto_igual(ponto, jogador.posicao) {
            return;
        }
        jogador.no_alvo = Some(id);
        jogador.no_acao_no = AcaoNo::Ataque;
        if avancada.contains(&id) || self.resultado.is_some() {
            return;
        }
        avancada.insert(id);
        if self.nos.values().filter(|no| no.convertido).count() >= TOTAL_NOS {
            return;
        }
        let Some(no) = self.nos.get(&id) else {
            return;
        };
        if no.convertido || no.inativo_ticks > 0 {
            return;
        }
        let alavanca = self
            .jogadores
            .get(&comando.peer_id)
            .is_some_and(|jogador| jogador.alavanca_ticks > 0);
        let dano = self.dano_direto_ao_no();
        let dano = if alavanca {
            dano + dano.saturating_mul(BONUS_ALAVANCA_PERCENT) / 100
        } else {
            dano
        };
        if dano == 0 {
            return;
        }
        self.resistencia_ideologica = self.resistencia_ideologica.saturating_sub(dano);
        // Atacar quebra a Fuga pelas Sombras (GDD §10.4).
        if let Some(atacante) = self.jogadores.get_mut(&comando.peer_id) {
            atacante.invisivel_ticks = 0;
        }
        if let Some(no) = self.nos.get_mut(&id) {
            // A unidade extra é consumida por `fase_vitoria` no próprio tick do dano.
            no.inativo_ticks = TICKS_INATIVIDADE_NO + 1;
        }
    }

    /// Aplica `linha_defesa`: ergue a linha de 8 s do Guerreiro no destino,
    /// no máximo uma vez por tick (`[HIPÓTESE]`/GDD §10.6, ciclo 090).
    ///
    /// Exige destino a ≤8 m e distinto da origem, Fôlego, Materiais e recarga.
    /// O lado protegido é a direita do vetor de erguimento (convenção do
    /// protótipo). Retorna `true` somente quando a linha foi criada.
    fn aplicar_linha_defesa(&mut self, comando: &Comando, linhas: &mut BTreeSet<u64>) -> bool {
        let Some(destino) = comando.destino else {
            return false;
        };
        let Some((origem, folego, materiais, recarga, equipe)) =
            self.jogadores.get(&comando.peer_id).map(|jogador| {
                (
                    jogador.posicao,
                    jogador.folego,
                    jogador.materiais,
                    jogador.linha_defesa_recarga_ticks,
                    jogador.equipe,
                )
            })
        else {
            return false;
        };
        let distancia = (destino.0 - origem.0).hypot(destino.1 - origem.1);
        if !distancia.is_finite()
            || distancia > ALCANCE_LINHA_DEFESA_M
            || ponto_igual(destino, origem)
            || folego < CUSTO_LINHA_DEFESA_FOLEGO
            || materiais < CUSTO_LINHA_DEFESA_MATERIAIS
            || recarga > 0
        {
            return false;
        }
        if !linhas.insert(comando.peer_id) {
            return false;
        }
        // Convenção do protótipo ([HIPÓTESE]): o lado protegido é a direita do
        // vetor origem→destino (produto vetorial negativo) — o conjurador está
        // sobre a linha, então não há lado "dele" a derivar da posição.
        let lado_protegido = -1.0;
        let id = self.proxima_linha_defesa_id;
        self.proxima_linha_defesa_id += 1;
        self.linhas_defesa.insert(
            id,
            LinhaDefesa {
                id,
                dono: comando.peer_id,
                equipe,
                inicio: origem,
                fim: destino,
                lado_protegido,
                ticks_restantes: TICKS_DURACAO_LINHA_DEFESA,
            },
        );
        if let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) {
            jogador.folego -= CUSTO_LINHA_DEFESA_FOLEGO;
            jogador.materiais = jogador
                .materiais
                .saturating_sub(CUSTO_LINHA_DEFESA_MATERIAIS);
            jogador.linha_defesa_recarga_ticks = RECARGA_LINHA_DEFESA_TICKS;
        }
        self.sinais
            .push_back(format!("linha_defesa:{}:{id}", comando.peer_id));
        true
    }

    /// Fator de resistência (em percentual de dano recebido preservado) para um
    /// jogador protegido por alguma Linha de Defesa aliada.
    ///
    /// Retorna a maior proteção aplicável (`REDUCAO_LINHA_DEFESA_PERCENT`, não
    /// acumula entre linhas) ou zero.
    fn reducao_linha_defesa(&self, peer_id: u64) -> i64 {
        let Some(jogador) = self.jogadores.get(&peer_id) else {
            return 0;
        };
        let protegido = self.linhas_defesa.values().any(|linha| {
            let lado = lado_do_segmento(linha.inicio, linha.fim, jogador.posicao).signum();
            linha.equipe == jogador.equipe
                && lado.total_cmp(&linha.lado_protegido) == std::cmp::Ordering::Equal
                && distancia_ponto_segmento(jogador.posicao, linha.inicio, linha.fim)
                    <= RAIO_RESISTENCIA_LINHA_M
        });
        if protegido {
            REDUCAO_LINHA_DEFESA_PERCENT
        } else {
            0
        }
    }

    /// Aplica `discurso_inspirador`: aura de moral no tick do cast, no máximo
    /// uma vez por tick (`[HIPÓTESE]`/GDD §10.2, ciclo 092).
    ///
    /// Exige Fôlego e recarga zerada (sem destino). Atribui `moral_ticks` ao
    /// conjurador, aos jogadores da mesma equipe e aos Súditos a até 8 m
    /// (atribuição, nunca acúmulo). Retorna `true` quando o discurso ocorreu.
    fn aplicar_discurso_inspirador(
        &mut self,
        comando: &Comando,
        discursos: &mut BTreeSet<u64>,
    ) -> bool {
        let Some((origem, folego, recarga, equipe)) =
            self.jogadores.get(&comando.peer_id).map(|jogador| {
                (
                    jogador.posicao,
                    jogador.folego,
                    jogador.discurso_recarga_ticks,
                    jogador.equipe,
                )
            })
        else {
            return false;
        };
        if folego < CUSTO_DISCURSO_FOLEGO || recarga > 0 {
            return false;
        }
        if !discursos.insert(comando.peer_id) {
            return false;
        }
        let aliados: Vec<u64> = self
            .jogadores
            .iter()
            .filter(|(_, jogador)| {
                jogador.equipe == equipe
                    && dentro_do_alcance(origem, jogador.posicao, ALCANCE_DISCURSO_M)
            })
            .map(|(&id, _)| id)
            .collect();
        for id in aliados {
            if let Some(jogador) = self.jogadores.get_mut(&id) {
                jogador.moral_ticks = TICKS_MORAL;
            }
        }
        let suditos: Vec<u64> = self
            .suditos
            .iter()
            .filter(|(_, sudito)| dentro_do_alcance(origem, sudito.posicao, ALCANCE_DISCURSO_M))
            .map(|(&id, _)| id)
            .collect();
        for id in suditos {
            if let Some(sudito) = self.suditos.get_mut(&id) {
                sudito.moral_ticks = TICKS_MORAL;
            }
        }
        if let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) {
            jogador.folego -= CUSTO_DISCURSO_FOLEGO;
            jogador.discurso_recarga_ticks = RECARGA_DISCURSO_TICKS;
        }
        self.sinais
            .push_back(format!("discurso_inspirador:{}", comando.peer_id));
        true
    }

    /// Aplica `a_revolta`: invoca três paramilitares aliados ao redor do
    /// conjurador por 12 s, no máximo uma vez por tick (`[HIPÓTESE]`/GDD §10.5,
    /// ciclo 093).
    ///
    /// Exige Fôlego e Suprimentos suficientes e recarga zerada (ação pessoal,
    /// sem destino). Os paramilitares nascem em offsets fixos e atacam jogadores
    /// da equipe adversária. Retorna `true` quando a revolta ocorreu.
    fn aplicar_a_revolta(&mut self, comando: &Comando, revoltas: &mut BTreeSet<u64>) -> bool {
        let Some((origem, folego, suprimentos, recarga, equipe)) =
            self.jogadores.get(&comando.peer_id).map(|jogador| {
                (
                    jogador.posicao,
                    jogador.folego,
                    jogador.suprimentos,
                    jogador.revolta_recarga_ticks,
                    jogador.equipe,
                )
            })
        else {
            return false;
        };
        if folego < CUSTO_REVOLTA_FOLEGO || suprimentos < CUSTO_REVOLTA_SUPRIMENTOS || recarga > 0 {
            return false;
        }
        if !revoltas.insert(comando.peer_id) {
            return false;
        }
        for indice in 0..PARAMILITARES_POR_REVOLTA {
            let id = self.proximo_paramilitar_id;
            self.proximo_paramilitar_id += 1;
            // Três posições fixas a 2 m: frente, e duas atrás em diagonal.
            let posicao = match indice {
                0 => (origem.0, origem.1 + OFFSET_PARAMILITAR_M),
                1 => (
                    origem.0 - OFFSET_PARAMILITAR_M,
                    origem.1 - OFFSET_PARAMILITAR_M,
                ),
                _ => (
                    origem.0 + OFFSET_PARAMILITAR_M,
                    origem.1 - OFFSET_PARAMILITAR_M,
                ),
            };
            self.paramilitares.insert(
                id,
                Paramilitar {
                    id,
                    dono: comando.peer_id,
                    equipe,
                    posicao,
                    pv: PV_PARAMILITAR,
                    ataque_ticks: 0,
                    ticks_restantes: TICKS_PARAMILITAR,
                },
            );
        }
        if let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) {
            jogador.folego -= CUSTO_REVOLTA_FOLEGO;
            jogador.suprimentos = jogador
                .suprimentos
                .saturating_sub(CUSTO_REVOLTA_SUPRIMENTOS);
            jogador.revolta_recarga_ticks = RECARGA_REVOLTA_TICKS;
        }
        self.sinais.push_back(format!(
            "a_revolta:{}:{}",
            comando.peer_id, PARAMILITARES_POR_REVOLTA
        ));
        true
    }

    /// Avança a recarga da revolta, a cadência e a vida dos paramilitares.
    ///
    /// Cada paramilitar ataca o jogador de equipe diferente mais próximo a até
    /// [`ALCANCE_ATAQUE_PNJ_M`], com `DANO_ATAQUE_PNJ`, e desaparece ao fim de
    /// seus 12 s (`[HIPÓTESE]`/GDD §10.5, ciclo 093).
    fn avancar_paramilitares(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.revolta_recarga_ticks = jogador.revolta_recarga_ticks.saturating_sub(1).max(0);
        }
        let ids: Vec<u64> = self.paramilitares.keys().copied().collect();
        for id in ids {
            let Some(paramilitar) = self.paramilitares.get_mut(&id) else {
                continue;
            };
            paramilitar.ticks_restantes -= 1;
            if paramilitar.ticks_restantes <= 0 {
                self.paramilitares.remove(&id);
                continue;
            }
            paramilitar.ataque_ticks += 1;
            if paramilitar.ataque_ticks < TICKS_ATAQUE_PNJ {
                continue;
            }
            paramilitar.ataque_ticks = 0;
            let (origem, equipe) = (paramilitar.posicao, paramilitar.equipe);
            let alvo = self
                .jogadores
                .iter()
                .filter(|(_, jogador)| jogador.equipe != equipe && jogador.vida > 0)
                .map(|(&alvo_id, jogador)| {
                    (
                        (jogador.posicao.0 - origem.0).hypot(jogador.posicao.1 - origem.1),
                        alvo_id,
                    )
                })
                .filter(|(distancia, _)| *distancia <= ALCANCE_ATAQUE_PNJ_M)
                .min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
            if let Some((_, alvo_id)) = alvo {
                let _ = self.aplicar_dano_a_jogador(alvo_id, DANO_ATAQUE_PNJ);
            }
        }
    }

    /// Inicia a canalização de `plano_mestre` no Nó do destino
    /// (`[HIPÓTESE]`/GDD §10.2, ciclo 094).
    ///
    /// Exige Nó a ≤25 m, não convertido, Fôlego, recarga zerada e não
    /// silenciado. Debita **metade** do custo agora; a outra metade sai no
    /// completion (`avancar_planos`) — interromper consome só a primeira.
    fn iniciar_plano(&mut self, comando: &Comando, planos: &mut BTreeSet<u64>) -> bool {
        let Some(ponto) = comando.destino else {
            return false;
        };
        let Some(id) = self.no_id_em_ponto(ponto) else {
            return false;
        };
        let Some((origem, folego, recarga, silenciado, vida)) =
            self.jogadores.get(&comando.peer_id).map(|jogador| {
                (
                    jogador.posicao,
                    jogador.folego,
                    jogador.plano_recarga_ticks,
                    jogador.silenciado_ticks,
                    jogador.vida,
                )
            })
        else {
            return false;
        };
        let alvo_invalido = self.nos.get(&id).is_none_or(|no| no.convertido);
        if self.resultado.is_some()
            || alvo_invalido
            || vida <= 0
            || (ponto.0 - origem.0).hypot(ponto.1 - origem.1) > ALCANCE_PLANO_M
            || folego < CUSTO_PLANO_FOLEGO
            || recarga > 0
            || silenciado > 0
        {
            return false;
        }
        if !planos.insert(comando.peer_id) {
            return false;
        }
        if let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) {
            jogador.folego -= CUSTO_PLANO_FOLEGO / 2;
            jogador.plano_recarga_ticks = RECARGA_PLANO_TICKS;
            jogador.plano_no_alvo = Some(id);
            jogador.plano_ticks = 0;
        }
        true
    }

    /// Avança a recarga e as canalizações do `plano_mestre` em um tick.
    ///
    /// Cancela quando o alvo some/é convertido, ou o jogador morre, é
    /// silenciado ou sai do alcance (a metade já debitada permanece). No
    /// completion debita a outra metade, acrescenta 1 ao enfraquecimento do
    /// Nó (máx. 3) e emite o sinal (`[HIPÓTESE]`/GDD §10.2, ciclo 094).
    fn avancar_planos(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.plano_recarga_ticks = jogador.plano_recarga_ticks.saturating_sub(1).max(0);
        }
        let alvos: Vec<(u64, u64)> = self
            .jogadores
            .iter()
            .filter_map(|(&peer_id, jogador)| jogador.plano_no_alvo.map(|id| (peer_id, id)))
            .collect();
        for (peer_id, id) in alvos {
            let Some((vida, silenciado, posicao)) = self
                .jogadores
                .get(&peer_id)
                .map(|jogador| (jogador.vida, jogador.silenciado_ticks, jogador.posicao))
            else {
                continue;
            };
            let alvo_invalido = self.nos.get(&id).is_none_or(|no| {
                no.convertido
                    || (no.posicao.0 - posicao.0).hypot(no.posicao.1 - posicao.1) > ALCANCE_PLANO_M
            });
            if self.resultado.is_some() || vida <= 0 || silenciado > 0 || alvo_invalido {
                if let Some(jogador) = self.jogadores.get_mut(&peer_id) {
                    jogador.plano_no_alvo = None;
                    jogador.plano_ticks = 0;
                }
                continue;
            }
            let Some(jogador) = self.jogadores.get_mut(&peer_id) else {
                continue;
            };
            jogador.plano_ticks += 1;
            if jogador.plano_ticks < TICKS_PLANO {
                continue;
            }
            jogador.plano_ticks = 0;
            jogador.plano_no_alvo = None;
            jogador.folego = jogador.folego.saturating_sub(CUSTO_PLANO_FOLEGO / 2).max(0);
            if let Some(no) = self.nos.get_mut(&id) {
                no.enfraquecimento = (no.enfraquecimento + 1).min(MAX_ENFRAQUECIMENTO_NO);
            }
            self.sinais
                .push_back(format!("plano_mestre:{peer_id}:{id}"));
        }
    }

    /// Dano de ataque de PNJ efetivo após o enfraquecimento dos Nós.
    ///
    /// O GDD escopa a -10% por acúmulo aos NPCs da ilha; o protótipo não
    /// associa PNJ↔ilha, então vale o maior acúmulo entre os Nós
    /// (adaptação declarada; ciclo 094).
    fn dano_ataque_pnj_efetivo(&self) -> i64 {
        let maximo = self
            .nos
            .values()
            .map(|no| no.enfraquecimento)
            .max()
            .unwrap_or(0);
        let reducao = i64::from(maximo) * REDUCAO_PNJ_POR_ENFRAQUECIMENTO;
        DANO_ATAQUE_PNJ - DANO_ATAQUE_PNJ * reducao / 100
    }

    /// Dano direto a um Nó respeitando o piso e o teto do GDD §6.2.
    ///
    /// Compartilhado por `atacar_no` e pelo completion da
    /// `sabotagem_estrutural` (ciclo 089), para não duplicar a fórmula.
    fn dano_direto_ao_no(&self) -> i64 {
        let mut piso = RESISTENCIA_INICIAL - DANO_MAXIMO_NOS;
        for _ in self.nos.values().filter(|no| no.convertido) {
            piso -= CONTRIBUICAO_NO;
        }
        let piso = piso.max(PISO_DANO_COM_NOS);
        self.resistencia_ideologica
            .saturating_sub(piso)
            .min(DANO_MAXIMO_NOS)
    }

    /// Inicia a canalização de `sabotagem_estrutural` no Nó do destino.
    ///
    /// Exige destino no ponto de um Nó a ≤5 m, Fôlego e Materiais
    /// suficientes, recarga zerada, não silenciado e Nó não convertido.
    /// Debita o Fôlego e fixa a recarga; os Materiais só saem no
    /// completion (`avancar_sabotagens`). Retorna `true` só quando a
    /// canalização começou.
    fn iniciar_sabotagem(&mut self, comando: &Comando, sabotagens: &mut BTreeSet<u64>) -> bool {
        let Some(ponto) = comando.destino else {
            return false;
        };
        let Some(id) = self.no_id_em_ponto(ponto) else {
            return false;
        };
        let Some((origem, folego, materiais, recarga, silenciado)) =
            self.jogadores.get(&comando.peer_id).map(|jogador| {
                (
                    jogador.posicao,
                    jogador.folego,
                    jogador.materiais,
                    jogador.sabotagem_recarga_ticks,
                    jogador.silenciado_ticks,
                )
            })
        else {
            return false;
        };
        let alvo_indisponivel = self
            .nos
            .get(&id)
            .is_none_or(|no| no.convertido || no.inativo_ticks > 0);
        if self.resultado.is_some()
            || alvo_indisponivel
            || (ponto.0 - origem.0).hypot(ponto.1 - origem.1) > ALCANCE_SABOTAGEM_M
            || folego < CUSTO_SABOTAGEM_FOLEGO
            || materiais < CUSTO_SABOTAGEM_MATERIAIS
            || recarga > 0
            || silenciado > 0
        {
            return false;
        }
        if !sabotagens.insert(comando.peer_id) {
            return false;
        }
        if let Some(jogador) = self.jogadores.get_mut(&comando.peer_id) {
            jogador.folego -= CUSTO_SABOTAGEM_FOLEGO;
            jogador.sabotagem_recarga_ticks = RECARGA_SABOTAGEM_TICKS;
            jogador.sabotagem_no_alvo = Some(id);
            jogador.sabotagem_ticks = 0;
        }
        true
    }

    /// Avança a recarga e as canalizações de `sabotagem_estrutural`.
    ///
    /// Cancela (zera alvo/ticks, sem consumir Materiais) quando o alvo
    /// some, é convertido ou fica inativo, ou o jogador morre, é
    /// silenciado ou sai do alcance. No completion (4 s) debita 30
    /// Materiais, aplica o dano do §6.2, a inoperância de 8 s no Nó e o
    /// sinal.
    fn avancar_sabotagens(&mut self) {
        for jogador in self.jogadores.values_mut() {
            jogador.sabotagem_recarga_ticks =
                jogador.sabotagem_recarga_ticks.saturating_sub(1).max(0);
        }
        if self.resultado.is_some() {
            for jogador in self.jogadores.values_mut() {
                jogador.sabotagem_no_alvo = None;
                jogador.sabotagem_ticks = 0;
            }
            return;
        }
        let alvos: Vec<(u64, u64)> = self
            .jogadores
            .iter()
            .filter_map(|(&peer_id, jogador)| jogador.sabotagem_no_alvo.map(|id| (peer_id, id)))
            .collect();
        for (peer_id, id) in alvos {
            let Some((vida, silenciado, posicao)) = self
                .jogadores
                .get(&peer_id)
                .map(|jogador| (jogador.vida, jogador.silenciado_ticks, jogador.posicao))
            else {
                continue;
            };
            let alvo_invalido = self.nos.get(&id).is_none_or(|no| {
                no.convertido
                    || no.inativo_ticks > 0
                    || (no.posicao.0 - posicao.0).hypot(no.posicao.1 - posicao.1)
                        > ALCANCE_SABOTAGEM_M
            });
            if vida <= 0 || silenciado > 0 || alvo_invalido {
                if let Some(jogador) = self.jogadores.get_mut(&peer_id) {
                    jogador.sabotagem_no_alvo = None;
                    jogador.sabotagem_ticks = 0;
                }
                continue;
            }
            // Materiais podem ter sido gastos durante a canalização por outra
            // ação: sem o saldo no completion, a canalização é cancelada sem
            // efeito (nunca completa com débito parcial).
            let saldo_suficiente = self
                .jogadores
                .get(&peer_id)
                .is_some_and(|jogador| jogador.materiais >= CUSTO_SABOTAGEM_MATERIAIS);
            let Some(jogador) = self.jogadores.get_mut(&peer_id) else {
                continue;
            };
            if !saldo_suficiente {
                jogador.sabotagem_no_alvo = None;
                jogador.sabotagem_ticks = 0;
                continue;
            }
            jogador.sabotagem_ticks += 1;
            if jogador.sabotagem_ticks < TICKS_SABOTAGEM {
                continue;
            }
            jogador.sabotagem_ticks = 0;
            jogador.sabotagem_no_alvo = None;
            jogador.materiais = jogador.materiais.saturating_sub(CUSTO_SABOTAGEM_MATERIAIS);
            let alavanca = self
                .jogadores
                .get(&peer_id)
                .is_some_and(|jogador| jogador.alavanca_ticks > 0);
            let dano = self.dano_direto_ao_no();
            let dano = if alavanca {
                dano + dano.saturating_mul(BONUS_ALAVANCA_PERCENT) / 100
            } else {
                dano
            };
            if dano > 0 {
                self.resistencia_ideologica = self.resistencia_ideologica.saturating_sub(dano);
            }
            if let Some(no) = self.nos.get_mut(&id) {
                no.inativo_ticks = TICKS_INOPERANCIA_SABOTAGEM + 1;
            }
            self.sinais
                .push_back(format!("sabotagem_estrutural:{peer_id}:{id}"));
        }
    }

    /// Resistência deixada pelas três conversões antes do pulso final (`[HIPÓTESE]`).
    fn resistencia_pre_pulso() -> i64 {
        let mut resistencia = RESISTENCIA_INICIAL;
        for _ in 0..TOTAL_NOS {
            resistencia -= CONTRIBUICAO_NO;
        }
        resistencia
    }

    /// Decrementa a inatividade dos Nós e aplica o pulso final de vitória.
    ///
    /// A contagem de convertidos no início do tick garante que a terceira conversão
    /// gere o pulso apenas no tick seguinte (`[HIPÓTESE]`/protótipo, não cânone).
    fn fase_vitoria(&mut self, convertidos_no_inicio: usize) {
        for no in self.nos.values_mut() {
            no.inativo_ticks = no.inativo_ticks.saturating_sub(1).max(0);
        }
        if self.resultado.is_some()
            || self.nos.len() != TOTAL_NOS
            || convertidos_no_inicio != TOTAL_NOS
        {
            return;
        }
        if self.resistencia_ideologica != Self::resistencia_pre_pulso() {
            return;
        }
        self.resistencia_ideologica = self.resistencia_ideologica.saturating_sub(PULSO_FINAL);
        self.resultado = Some(ResultadoPartida::Vitoria);
    }

    /// Registra a derrota por tempo ou por reconquistas, sem sobrescrever a vitória.
    ///
    /// A guarda inicial congela qualquer desfecho já definido por `fase_vitoria`,
    /// que roda antes desta fase no mesmo tick (`[HIPÓTESE]`/protótipo, não cânone).
    fn fase_derrota(&mut self) {
        if self.resultado.is_some() {
            return;
        }
        if self.tick >= TICKS_LIMITE_PARTIDA {
            self.resultado = Some(ResultadoPartida::DerrotaPorTempo);
        } else if self.ilhas_reconquistadas.len() >= MAX_RECONQUISTAS {
            self.resultado = Some(ResultadoPartida::DerrotaPorReconquista);
        }
    }

    /// Descarta comandos, regenera Fôlego e expira barricadas e pontes vencidas.
    fn fase_finish(&mut self) {
        self.comandos_do_tick.clear();
        self.avancar_niveis();
        self.regenerar_folego();
        self.avancar_resiliencia();
        self.barreiras.retain(|_, barreira| {
            // A unidade extra da criação é consumida no próprio tick de criação;
            // o último tick decrementa de 1 para 0 e remove a barricada.
            if barreira.ticks_restantes > 0 {
                barreira.ticks_restantes -= 1;
            }
            barreira.ticks_restantes > 0
        });
        self.pontes.retain(|_, ponte| {
            if ponte.ticks_restantes > 0 {
                ponte.ticks_restantes -= 1;
            }
            ponte.ticks_restantes > 0
        });
    }

    /// Incrementa o nível a cada `TICKS_POR_NIVEL` ticks, saturando em `NIVEL_MAXIMO`.
    ///
    /// Usa apenas o acumulador do jogador e a ordem estável de `peer_id`
    /// (`[HIPÓTESE]`/protótipo, não cânone).
    fn avancar_niveis(&mut self) {
        for jogador in self.jogadores.values_mut() {
            if jogador.nivel >= NIVEL_MAXIMO {
                continue;
            }
            jogador.nivel_ticks += 1;
            if jogador.nivel_ticks >= TICKS_POR_NIVEL {
                jogador.nivel = (jogador.nivel + 1).min(NIVEL_MAXIMO);
                jogador.nivel_ticks = 0;
            }
        }
    }

    /// Regenera o Fôlego com acumulador próprio, em ordem estável de `peer_id`.
    ///
    /// Em combate a taxa é +1 a cada 6 ticks; fora de combate, +1 a cada 3 ticks
    /// (`[HIPÓTESE]`/protótipo, não cânone). `combate_ticks` decresce um por tick.
    fn regenerar_folego(&mut self) {
        for jogador in self.jogadores.values_mut() {
            // Gás lacrimogêneo suspende a regeneração enquanto durar a
            // exposição (`[HIPÓTESE]`/GDD §10.5:664).
            if jogador.gas_lacrimogeneo_ticks > 0 {
                continue;
            }
            jogador.folego_ticks += 1;
            let periodo = if jogador.combate_ticks > 0 {
                jogador.combate_ticks -= 1;
                TICKS_REGENERACAO_COMBATE
            } else {
                TICKS_REGENERACAO_FORA_COMBATE
            };
            if jogador.folego_ticks >= periodo {
                jogador.folego_ticks = 0;
                jogador.folego = (jogador.folego + 1).min(FOLEGO_MAXIMO);
            }
        }
    }

    /// Recupera vida por resiliência: acumula ticks (como a regeneração de
    /// Fôlego) e concede 1 de vida ao limiar — mais rápido junto a ponto de
    /// coleta. Gás congela o acúmulo; vida cheia zera o acumulador.
    fn avancar_resiliencia(&mut self) {
        let posicoes_pontos: Vec<(f64, f64)> = self
            .pontos_coleta
            .values()
            .map(|ponto| ponto.posicao)
            .collect();
        for jogador in self.jogadores.values_mut() {
            if jogador.nivel < 3 || jogador.vida <= 0 {
                continue;
            }
            if jogador.vida >= VIDA_MAXIMA {
                jogador.resiliencia_ticks = 0;
                continue;
            }
            // Congela sob exposição; no tick em que o gás expira (zerado por
            // `avancar_gas` antes desta fase), o acúmulo já retoma — mesmo
            // comportamento da regeneração de Fôlego.
            if jogador.gas_lacrimogeneo_ticks > 0 {
                continue;
            }
            let limiar = if posicoes_pontos
                .iter()
                .any(|&ponto| dentro_do_alcance(jogador.posicao, ponto, ALCANCE_RECURSO_NATURAL_M))
            {
                TICKS_RESILIENCIA_AURA
            } else {
                TICKS_RESILIENCIA_BASE
            };
            // Ração (Oficina de Campo): +20% de velocidade de regeneração,
            // modelada como limiar efetivo de 5/6 (`[HIPÓTESE]`, GDD §11.5).
            let limiar = if jogador.racao_ticks > 0 {
                limiar * 5 / 6
            } else {
                limiar
            };
            jogador.resiliencia_ticks += 1;
            if jogador.resiliencia_ticks >= limiar {
                // Sem carryover (como `regenerar_folego`): entrar na aura com
                // acúmulo base não cura em ticks consecutivos.
                jogador.resiliencia_ticks = 0;
                jogador.vida = (jogador.vida + 1).min(VIDA_MAXIMA);
            }
        }
    }

    /// Serializa os jogadores em ordem de `peer_id` para o hash canônico.
    fn serializar_jogadores(&self) -> String {
        self.jogadores
            .iter()
            .map(|(&peer_id, jogador)| {
                let (x, y) = jogador.posicao;
                format!(
                    concat!(
                        "{peer_id}:{x}:{y}:{vida}:{seq}:{request_id}:{materiais}:",
                        "{suprimentos}:{coleta_ticks}:{coleta_ponto:?}:{construcao_ticks}:",
                        "{construcao_ponto:?}:{pontos_autogestao}:{ponte_ticks}:",
                        "{ponte_ponto:?}:{propaganda_alvo:?}:{folego}:{folego_ticks}:",
                        "{combate_ticks}:{analise_recarga_ticks}:{no_alvo:?}:{no_acao_no:?}:",
                        "{funcao:?}:{nivel}:{nivel_ticks}:{escudo_pv}:{escudo_ticks}:",
                        "{escudo_recarga_ticks}:{escudo_alvo:?}:{equipe}:",
                        "{armadilha_recarga_ticks}:{imobilizado_ticks}:{silenciado_ticks}:",
                        "{vandalismo_recarga_ticks}:{coleta_eficiente_ticks}:",
                        "{coleta_eficiente_recarga_ticks}:{gas_lacrimogeneo_ticks}:",
                        "{gas_lacrimogeneo_decimos}:{critico_ilha_meio:?}:",
                        "{invisivel_ticks}:{fuga_recarga_ticks}:{resiliencia_ticks}:{rumores_recarga_ticks}:{greve_recarga_ticks}:{revelado_ticks}:{carga_recarga_ticks}:{lentidao_ticks}:{ferramentas_recarga_ticks}:{escambo_recarga_ticks}:{postura:?}:{sabotagem_recarga_ticks}:{sabotagem_ticks}:{sabotagem_no_alvo:?}:{linha_defesa_recarga_ticks}:{discurso_recarga_ticks}:{moral_ticks}:{revolta_recarga_ticks}:{plano_recarga_ticks}:{plano_ticks}:{plano_no_alvo:?}:{monopolio_recarga_ticks}:{rota_ticks}:{rota_destino:?}:{rota_recarga_ticks}:{boicote_ticks}:{boicote_destino:?}:{boicote_recarga_ticks}:{oficina_ticks}:{oficina_destino:?}:{oficina_recarga_ticks}:{alavanca_ticks}:{racao_ticks}:{ataque_forte_ticks}:{ataque_forte_alvo:?}:{ataque_forte_recarga_ticks}"
                    ),
                    peer_id = peer_id,
                    x = x,
                    y = y,
                    vida = jogador.vida,
                    seq = jogador.seq,
                    request_id = jogador.request_id,
                    materiais = jogador.materiais,
                    suprimentos = jogador.suprimentos,
                    coleta_ticks = jogador.coleta_ticks,
                    coleta_ponto = jogador.coleta_ponto,
                    construcao_ticks = jogador.construcao_ticks,
                    construcao_ponto = jogador.construcao_ponto,
                    pontos_autogestao = jogador.pontos_autogestao,
                    ponte_ticks = jogador.ponte_ticks,
                    ponte_ponto = jogador.ponte_ponto,
                    propaganda_alvo = jogador.propaganda_alvo,
                    folego = jogador.folego,
                    folego_ticks = jogador.folego_ticks,
                    combate_ticks = jogador.combate_ticks,
                    analise_recarga_ticks = jogador.analise_recarga_ticks,
                    no_alvo = jogador.no_alvo,
                    no_acao_no = jogador.no_acao_no,
                    funcao = jogador.funcao,
                    nivel = jogador.nivel,
                    nivel_ticks = jogador.nivel_ticks,
                    escudo_pv = jogador.escudo_pv,
                    escudo_ticks = jogador.escudo_ticks,
                    escudo_recarga_ticks = jogador.escudo_recarga_ticks,
                    escudo_alvo = jogador.escudo_alvo,
                    equipe = jogador.equipe,
                    armadilha_recarga_ticks = jogador.armadilha_recarga_ticks,
                    imobilizado_ticks = jogador.imobilizado_ticks,
                    silenciado_ticks = jogador.silenciado_ticks,
                    vandalismo_recarga_ticks = jogador.vandalismo_recarga_ticks,
                    ataque_forte_ticks = jogador.ataque_forte_ticks,
                    ataque_forte_alvo = jogador.ataque_forte_alvo,
                    ataque_forte_recarga_ticks = jogador.ataque_forte_recarga_ticks,
                    coleta_eficiente_ticks = jogador.coleta_eficiente_ticks,
                    coleta_eficiente_recarga_ticks = jogador.coleta_eficiente_recarga_ticks,
                    gas_lacrimogeneo_ticks = jogador.gas_lacrimogeneo_ticks,
                    gas_lacrimogeneo_decimos = jogador.gas_lacrimogeneo_decimos,
                    critico_ilha_meio = jogador.critico_ilha_meio,
                    invisivel_ticks = jogador.invisivel_ticks,
                    fuga_recarga_ticks = jogador.fuga_recarga_ticks,
                    resiliencia_ticks = jogador.resiliencia_ticks,
                    rumores_recarga_ticks = jogador.rumores_recarga_ticks,
                    greve_recarga_ticks = jogador.greve_recarga_ticks,
                    revelado_ticks = jogador.revelado_ticks,
                    carga_recarga_ticks = jogador.carga_recarga_ticks,
                    lentidao_ticks = jogador.lentidao_ticks,
                    ferramentas_recarga_ticks = jogador.ferramentas_recarga_ticks,
                    escambo_recarga_ticks = jogador.escambo_recarga_ticks,
                    monopolio_recarga_ticks = jogador.monopolio_recarga_ticks,
                    rota_ticks = jogador.rota_ticks,
                    rota_destino = jogador.rota_destino,
                    rota_recarga_ticks = jogador.rota_recarga_ticks,
                    boicote_ticks = jogador.boicote_ticks,
                    boicote_destino = jogador.boicote_destino,
                    boicote_recarga_ticks = jogador.boicote_recarga_ticks,
                    oficina_ticks = jogador.oficina_ticks,
                    oficina_destino = jogador.oficina_destino,
                    oficina_recarga_ticks = jogador.oficina_recarga_ticks,
                    alavanca_ticks = jogador.alavanca_ticks,
                    racao_ticks = jogador.racao_ticks,
                    postura = jogador.postura,
                    sabotagem_recarga_ticks = jogador.sabotagem_recarga_ticks,
                    sabotagem_ticks = jogador.sabotagem_ticks,
                    sabotagem_no_alvo = jogador.sabotagem_no_alvo,
                    linha_defesa_recarga_ticks = jogador.linha_defesa_recarga_ticks,
                    discurso_recarga_ticks = jogador.discurso_recarga_ticks,
                    moral_ticks = jogador.moral_ticks,
                    revolta_recarga_ticks = jogador.revolta_recarga_ticks,
                    plano_recarga_ticks = jogador.plano_recarga_ticks,
                    plano_ticks = jogador.plano_ticks,
                    plano_no_alvo = jogador.plano_no_alvo,
                )
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Serializa as barricadas para o hash canônico.
    #[must_use]
    fn serializar_barreiras(&self) -> String {
        self.barreiras
            .values()
            .map(|barreira| {
                let (x, y) = barreira.posicao;
                let id = barreira.id;
                let dono = barreira.dono;
                let pv = barreira.pv;
                let ticks = barreira.ticks_restantes;
                let defesa = barreira.defesa_ticks;
                format!("{id}:{dono}:{x}:{y}:{pv}:{ticks}:{defesa}")
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Serializa as pontes para o hash canônico.
    #[must_use]
    fn serializar_pontes(&self) -> String {
        self.pontes
            .values()
            .map(|ponte| {
                let (x, y) = ponte.posicao;
                let id = ponte.id;
                let dono = ponte.dono;
                let pv = ponte.pv;
                let ticks = ponte.ticks_restantes;
                format!("{id}:{dono}:{x}:{y}:{pv}:{ticks}")
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Serializa as armadilhas para o hash canônico.
    #[must_use]
    fn serializar_armadilhas(&self) -> String {
        self.armadilhas
            .values()
            .map(|armadilha| {
                let (x, y) = armadilha.posicao;
                let id = armadilha.id;
                let dono = armadilha.dono;
                let arme = armadilha.ticks_armar;
                let ticks = armadilha.ticks_restantes;
                let inoperante = armadilha.inoperante_ticks;
                format!("{id}:{dono}:{x}:{y}:{arme}:{ticks}:{inoperante}")
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Serializa os súditos para o hash canônico.
    #[must_use]
    fn serializar_suditos(&self) -> String {
        self.suditos
            .values()
            .map(|sudito| {
                let (x, y) = sudito.posicao;
                format!(
                    "{}:{}:{}:{}:{}:{}:{}",
                    sudito.id,
                    x,
                    y,
                    sudito.convertido,
                    sudito.propaganda_ticks,
                    sudito.reversao_ticks,
                    sudito.moral_ticks
                )
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Serializa os PNJs para o hash canônico.
    #[must_use]
    fn serializar_pnjs(&self) -> String {
        self.pnjs
            .values()
            .map(|pnj| {
                let (x, y) = pnj.posicao;
                let id = pnj.id;
                let pv = pnj.pv;
                let ativo = pnj.ativo;
                let ticks = pnj.ataque_ticks;
                let marca = pnj.marca_ticks;
                let confuso = pnj.confuso_ticks;
                let elite = pnj.elite;
                let inoperante = pnj.inoperante_ticks;
                let lentidao_pnj = pnj.lentidao_ticks;
                format!(
                    "{id}:{x}:{y}:{pv}:{ativo}:{ticks}:{marca}:{confuso}:{elite}:{inoperante}:{lentidao_pnj}"
                )
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Serializa as ilhas para o hash canônico.
    #[must_use]
    fn serializar_ilhas(&self) -> String {
        self.ilhas
            .values()
            .map(|ilha| format!("{}:{}:{}", ilha.id, ilha.controlada, ilha.controle_ticks))
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Serializa as ilhas reconquistadas para o hash canônico.
    #[must_use]
    fn serializar_ilhas_reconquistadas(&self) -> String {
        self.ilhas_reconquistadas
            .iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Serializa as alavancas para o hash canônico.
    #[must_use]
    fn serializar_alavancas(&self) -> String {
        self.alavancas
            .values()
            .map(|alavanca| {
                let (x, y) = alavanca.posicao;
                format!("{}:{}:{x}:{y}", alavanca.id, alavanca.ilha_id)
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Serializa os desafios de alavanca para o hash canônico.
    #[must_use]
    fn serializar_desafios_alavanca(&self) -> String {
        self.desafios_alavanca
            .values()
            .map(|desafio| {
                let ordem = desafio
                    .ordem
                    .iter()
                    .map(std::string::ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(",");
                format!(
                    concat!("{}:{}:{}:{}:{}:{}:{}:{}",),
                    desafio.ilha_id,
                    ordem,
                    desafio.progresso,
                    desafio.ticks_janela,
                    desafio.bloqueado_ticks,
                    desafio.ticks_restantes,
                    desafio.capturada,
                    desafio.penalidade_ativa,
                )
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Serializa os sinais para o hash canônico.
    #[must_use]
    fn serializar_sinais(&self) -> String {
        self.sinais
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Serializa barricadas, pontes, armadilhas, súditos, ilhas, reconquistas e sinais.
    fn serializar_estruturas(&self) -> String {
        let barreiras = self.serializar_barreiras();
        let pontes = self.serializar_pontes();
        let armadilhas = self.serializar_armadilhas();
        let suditos = self.serializar_suditos();
        let pnjs = self.serializar_pnjs();
        let ilhas = self.serializar_ilhas();
        let ilhas_reconquistadas = self.serializar_ilhas_reconquistadas();
        let sinais = self.serializar_sinais();
        let alavancas = self.serializar_alavancas();
        let desafios_alavanca = self.serializar_desafios_alavanca();
        let pontos_coleta = self.serializar_pontos_coleta();
        let rotas = self.serializar_rotas();
        let oficinas = self.serializar_oficinas();

        format!(
            concat!(
                "{barreiras}|{pontes}|{armadilhas}|{suditos}|{pnjs}|",
                "{ilhas}|{ilhas_reconquistadas}|{sinais}|{alavancas}|{desafios_alavanca}|",
                "{pontos_coleta}|{rotas}|{oficinas}"
            ),
            barreiras = barreiras,
            pontes = pontes,
            armadilhas = armadilhas,
            suditos = suditos,
            pnjs = pnjs,
            ilhas = ilhas,
            ilhas_reconquistadas = ilhas_reconquistadas,
            sinais = sinais,
            alavancas = alavancas,
            desafios_alavanca = desafios_alavanca,
            pontos_coleta = pontos_coleta,
            rotas = rotas,
            oficinas = oficinas,
        )
    }

    /// Serializa as bancas para o hash canônico.
    #[must_use]
    fn serializar_oficinas(&self) -> String {
        self.oficinas
            .values()
            .map(|oficina| {
                let (x, y) = oficina.posicao;
                format!(
                    "{}:{}:{}:{x}:{y}:{}",
                    oficina.id, oficina.dono, oficina.equipe, oficina.ticks_restantes
                )
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Serializa as rotas para o hash canônico.
    #[must_use]
    fn serializar_rotas(&self) -> String {
        self.rotas
            .values()
            .map(|rota| {
                let (ix, iy) = rota.inicio;
                let (fx, fy) = rota.fim;
                format!(
                    "{}:{}:{}:{ix}:{iy}:{fx}:{fy}:{}:{}",
                    rota.id, rota.dono, rota.equipe, rota.ticks_restantes, rota.travessias
                )
            })
            .collect::<Vec<_>>()
            .join(";")
    }
    /// Serializa os pontos de coleta em ordem de `id`, incluindo o coletor.
    fn serializar_pontos_coleta(&self) -> String {
        self.pontos_coleta
            .values()
            .map(|ponto| {
                let (x, y) = ponto.posicao;
                let id = ponto.id;
                let ciclos = ponto.ciclos_restantes;
                let recarga = ponto.recarga_ticks;
                let ciclo = ponto.ciclo_ticks;
                let coletor = ponto
                    .coletor
                    .map_or_else(|| "-1".to_owned(), |v| v.to_string());
                let monopolio = ponto.monopolio_ticks;
                let dono = ponto
                    .monopolio_dono
                    .map_or_else(|| "-1".to_owned(), |v| v.to_string());
                format!("{id}:{x}:{y}:{ciclos}:{recarga}:{ciclo}:{coletor}:{monopolio}:{dono}")
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Calcula o hash SHA-256 canônico do estado corrente.
    #[must_use]
    pub fn hash_estado(&self) -> String {
        let jogadores = self.serializar_jogadores();
        let estruturas = self.serializar_estruturas();

        let nos: String = self
            .nos
            .values()
            .map(|no| {
                let (x, y) = no.posicao;
                let id = no.id;
                let convertido = no.convertido;
                let propaganda = no.propaganda_ticks;
                let inatividade = no.inativo_ticks;
                let enfraquecido = no.enfraquecimento;
                format!("{id}:{x}:{y}:{convertido}:{propaganda}:{inatividade}:{enfraquecido}")
            })
            .collect::<Vec<_>>()
            .join(";");
        let resultado = match self.resultado {
            Some(ResultadoPartida::Vitoria) => "vitoria",
            Some(ResultadoPartida::DerrotaPorTempo) => "derrota_por_tempo",
            Some(ResultadoPartida::DerrotaPorReconquista) => "derrota_por_reconquista",
            None => "nenhum",
        };

        let ultima_recusa = match self.ultima_recusa {
            Some(codigo) => codigo.to_string(),
            None => "nenhuma".to_owned(),
        };

        let sinalizadores = self
            .sinalizadores_sincronia
            .iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
            .join(";");
        let escalonados = self
            .sinalizadores_escalonados
            .iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
            .join(";");
        let linhas_defesa: String = self
            .linhas_defesa
            .values()
            .map(|linha| {
                format!(
                    "{}:{}:{}:{:?}:{:?}:{}:{}",
                    linha.id,
                    linha.dono,
                    linha.equipe,
                    linha.inicio,
                    linha.fim,
                    linha.lado_protegido,
                    linha.ticks_restantes
                )
            })
            .collect::<Vec<_>>()
            .join(";");
        let paramilitares: String = self
            .paramilitares
            .values()
            .map(|m| {
                format!(
                    "{}:{}:{}:{:?}:{}:{}:{}",
                    m.id, m.dono, m.equipe, m.posicao, m.pv, m.ataque_ticks, m.ticks_restantes
                )
            })
            .collect::<Vec<_>>()
            .join(";");
        let entrada = format!(
            concat!(
                "{tick}|{epoch}|{match_id}|{jogadores}|{estruturas}|",
                "{nos}|{resistencia}|{resultado}|{ultima_recusa}|",
                "{sincronias_iniciadas}|{sincronia_ticks_restantes}|{sinalizadores}|",
                "{escalonada_ticks}|{escalonados}|{linhas_defesa}|{paramilitares}|{ouro}|",
                "{boicote_ticks}:{boicote_equipe}",
            ),
            tick = self.tick,
            epoch = self.epoch,
            match_id = self.match_id,
            jogadores = jogadores,
            estruturas = estruturas,
            nos = nos,
            resistencia = self.resistencia_ideologica,
            resultado = resultado,
            ultima_recusa = ultima_recusa,
            sincronias_iniciadas = self.sincronias_iniciadas,
            sincronia_ticks_restantes = self.sincronia_ticks_restantes,
            sinalizadores = sinalizadores,
            escalonada_ticks = self.escalonada_ticks_restantes,
            escalonados = escalonados,
            linhas_defesa = linhas_defesa,
            paramilitares = paramilitares,
            ouro = self.ouro,
            boicote_ticks = self.boicote_ticks,
            boicote_equipe = self.boicote_equipe,
        );
        let resumo = Sha256::digest(entrada.as_bytes());
        format!("{resumo:x}")
    }
}

/// Motivos pelos quais um comando é recusado.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Error)]
pub enum CodigoRecusa {
    /// O `peer_id` não está presente no mundo.
    #[error("peer nao autorizado")]
    PeerNaoAutorizado,
    /// `seq` ou `request_id` não são monotônicos.
    #[error("seq ou request_id em replay")]
    SeqOuRequestReplay,
    /// A ação não pertence ao contrato.
    #[error("acao desconhecida")]
    AcaoDesconhecida,
    /// Ação fora do nível do jogador, bloqueada por silêncio ou com buff de
    /// `coleta_eficiente` já ativo (`[HIPÓTESE]`/protótipo).
    #[error("acao bloqueada por nivel")]
    AcaoBloqueada,
    /// `atacar_forte` ou `vandalismo` sem alvo no destino ou além do alcance de contato.
    #[error("alvo invalido")]
    AlvoInvalido,
    /// Fôlego abaixo do custo de `atacar_forte`, `coleta_eficiente`, `vandalismo`,
    /// `analise_materialista`, `espalhar_rumores`, `greve_geral`, `escudo`,
    /// `armadilha` ou `rotas_comerciais`.
    #[error("folego insuficiente")]
    FolegoInsuficiente,
    /// `analise_materialista` durante a recarga de 450 ticks.
    #[error("analise materialista em recarga")]
    AnaliseEmRecarga,
    /// `espalhar_rumores` durante a recarga de 480 ticks (`[HIPÓTESE]`/protótipo).
    #[error("espalhar rumores em recarga")]
    RumoresEmRecarga,
    /// `greve_geral` durante a recarga de 3600 ticks (`[HIPÓTESE]`/protótipo).
    #[error("greve geral em recarga")]
    GreveEmRecarga,
    /// `carga_piquete` durante a recarga de 360 ticks (`[HIPÓTESE]`/GDD §10.6, ciclo 087).
    #[error("carga de piquete em recarga")]
    CargaEmRecarga,
    /// `ferramentas_agricolas` durante a recarga de 90 ticks (`[HIPÓTESE]`/GDD §10.5, ciclo 088).
    #[error("ferramentas agrícolas em recarga")]
    FerramentasEmRecarga,
    /// `escambo` durante a recarga de 240 ticks (`[HIPÓTESE]`/GDD §10.7, ciclo 096).
    #[error("escambo em recarga")]
    EscamboEmRecarga,
    /// `monopolio_local` durante a recarga de 540 ticks (GDD §10.7, ciclo 097).
    #[error("monopolio local em recarga")]
    MonopolioEmRecarga,
    /// `monopolio_local` num ponto que já está sob monopólio ativo (GDD §10.7).
    #[error("monopolio local ativo no ponto")]
    MonopolioAtivo,
    /// `sabotagem_estrutural` durante a recarga de 3000 ticks (`[HIPÓTESE]`/GDD §10.3, ciclo 089).
    #[error("sabotagem estrutural em recarga")]
    SabotagemEmRecarga,
    /// `linha_defesa` durante a recarga de 3150 ticks (`[HIPÓTESE]`/GDD §10.6, ciclo 090).
    #[error("linha de defesa em recarga")]
    LinhaDefesaEmRecarga,
    /// Deslocamento de `mover` que cruzaria uma `linha_defesa` ativa (`[HIPÓTESE]`/GDD §10.6, ciclo 090).
    #[error("caminho bloqueado por linha de defesa")]
    CaminhoBloqueado,
    /// `discurso_inspirador` durante a recarga de 240 ticks (`[HIPÓTESE]`/GDD §10.2, ciclo 092).
    #[error("discurso inspirador em recarga")]
    DiscursoEmRecarga,
    /// `a_revolta` durante a recarga de 3300 ticks (`[HIPÓTESE]`/GDD §10.5, ciclo 093).
    #[error("a revolta em recarga")]
    RevoltaEmRecarga,
    /// `plano_mestre` durante a recarga de 2700 ticks (`[HIPÓTESE]`/GDD §10.2, ciclo 094).
    #[error("plano mestre em recarga")]
    PlanoEmRecarga,
    /// `escudo` durante a recarga de 420 ticks (`[HIPÓTESE]`/protótipo, não cânone).
    #[error("escudo em recarga")]
    EscudoEmRecarga,
    /// `fuga_pelas_sombras` durante a recarga de 360 ticks (`[HIPÓTESE]`/GDD §10.4).
    #[error("fuga pelas sombras em recarga")]
    FugaEmRecarga,
    /// `armadilha` durante a recarga de 420 ticks (`[HIPÓTESE]`/GDD §10.3).
    #[error("armadilha em recarga")]
    ArmadilhaEmRecarga,
    /// `vandalismo` durante a recarga de 210 ticks (`[HIPÓTESE]`/protótipo).
    #[error("vandalismo em recarga")]
    VandalismoEmRecarga,
    /// `atacar_forte` durante a recarga de 180 ticks (GDD §16.4, `[HIPÓTESE]`).
    #[error("ataque forte em recarga")]
    AtaqueForteEmRecarga,
    /// `coleta_eficiente` durante a recarga de 300 ticks (`[HIPÓTESE]`/GDD §10.2:646).
    #[error("coleta eficiente em recarga")]
    ColetaEficienteEmRecarga,
    /// `coletar_ponto` em um ponto esgotado ou em recarga
    /// (`[HIPÓTESE]`/GDD §7.4:1504).
    #[error("ponto de coleta esgotado")]
    PontoDeColetaEsgotado,
    /// `sinalizar_alavanca` sem nenhuma alavanca a até `ALCANCE_ALAVANCA_M`.
    #[error("alavanca fora de alcance")]
    AlavancaForaDeAlcance,
    /// Destino ausente ou fora do ponto para `mover`, `coletar_materiais`,
    /// `construir_barreira`, `construir_ponte`, `propaganda`, `propaganda_no` ou
    /// `atacar_no`; `atacar_pnj` recusa destino sem PNJ ativo ou além de 2 m do
    /// jogador. `analise_materialista` recusa destino sem PNJ ativo ou além de 12 m,
    /// e `armadilha` recusa destino além de 3 m. Nó inativo também recusa `atacar_no`.
    #[error("destino ausente ou fora do ponto")]
    DestinoInvalido,
    /// Deslocamento acima de `LIMITE_MOVIMENTO_M`.
    #[error("movimento fora do limite")]
    MovimentoForaDoLimite,
    /// Materiais abaixo do custo de uma barricada, ponte ou armadilha; também
    /// recusa uma quarta armadilha ativa do mesmo conjurador.
    #[error("materiais insuficientes")]
    SaldoInsuficiente,
}

/// Validação isolada de comandos, espelhando `ValidacaoComandos` do contrato.
#[derive(Clone, Copy, Debug, Default)]
pub struct ValidacaoComandos;

/// Valida `atacar_forte` quanto a alvo, alcance de contato e Fôlego.
fn validar_ataque_forte(
    mundo: &Mundo,
    peer_id: u64,
    jogador: &Jogador,
    destino: Option<(f64, f64)>,
) -> Result<(), CodigoRecusa> {
    if mundo.resultado.is_some() || jogador.vida <= 0 {
        return Err(CodigoRecusa::AcaoBloqueada);
    }
    let ponto = destino.ok_or(CodigoRecusa::AlvoInvalido)?;
    let alvo_no_ponto = mundo
        .jogadores
        .iter()
        .any(|(&peer, alvo)| peer != peer_id && ponto_igual(alvo.posicao, ponto));
    if !alvo_no_ponto {
        return Err(CodigoRecusa::AlvoInvalido);
    }
    let (origem_x, origem_y) = jogador.posicao;
    if (ponto.0 - origem_x).hypot(ponto.1 - origem_y) > ALCANCE_CONTATO_M {
        return Err(CodigoRecusa::AlvoInvalido);
    }
    if jogador.folego < CUSTO_ATAQUE_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.ataque_forte_recarga_ticks > 0 {
        return Err(CodigoRecusa::AtaqueForteEmRecarga);
    }
    Ok(())
}

/// Valida `vandalismo` quanto a alvo, alcance, Fôlego, recarga e silêncio.
fn validar_vandalismo(
    mundo: &Mundo,
    jogador: &Jogador,
    destino: Option<(f64, f64)>,
) -> Result<(), CodigoRecusa> {
    let ponto = destino.ok_or(CodigoRecusa::AlvoInvalido)?;
    let alvo_no_ponto = mundo
        .jogadores
        .values()
        .any(|alvo| !std::ptr::eq(alvo, jogador) && ponto_igual(alvo.posicao, ponto));
    if !alvo_no_ponto {
        return Err(CodigoRecusa::AlvoInvalido);
    }
    let (origem_x, origem_y) = jogador.posicao;
    if (ponto.0 - origem_x).hypot(ponto.1 - origem_y) > ALCANCE_CONTATO_M {
        return Err(CodigoRecusa::AlvoInvalido);
    }
    if jogador.folego < CUSTO_VANDALISMO_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.vandalismo_recarga_ticks > 0 {
        return Err(CodigoRecusa::VandalismoEmRecarga);
    }
    if jogador.silenciado_ticks > 0 {
        return Err(CodigoRecusa::AcaoBloqueada);
    }
    Ok(())
}

/// Valida `analise_materialista` na ordem destino, Fôlego e recarga.
fn validar_analise_materialista(
    mundo: &Mundo,
    jogador: &Jogador,
    destino: Option<(f64, f64)>,
) -> Result<(), CodigoRecusa> {
    let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
    let distancia = (ponto.0 - jogador.posicao.0).hypot(ponto.1 - jogador.posicao.1);
    if distancia > ALCANCE_ANALISE_MATERIALISTA_M || mundo.pnj_id_ativo_em_ponto(ponto).is_none() {
        return Err(CodigoRecusa::DestinoInvalido);
    }
    if jogador.folego < CUSTO_ANALISE_MATERIALISTA {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.analise_recarga_ticks > 0 {
        return Err(CodigoRecusa::AnaliseEmRecarga);
    }
    Ok(())
}

/// Valida `espalhar_rumores` na ordem destino (alcance e área), Fôlego e recarga.
fn validar_espalhar_rumores(
    mundo: &Mundo,
    jogador: &Jogador,
    destino: Option<(f64, f64)>,
) -> Result<(), CodigoRecusa> {
    let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
    let distancia = (ponto.0 - jogador.posicao.0).hypot(ponto.1 - jogador.posicao.1);
    let area_com_pnj = mundo.pnjs.values().any(|pnj| {
        pnj.ativo && (pnj.posicao.0 - ponto.0).hypot(pnj.posicao.1 - ponto.1) <= RAIO_RUMORES_M
    });
    if distancia > ALCANCE_RUMORES_M || !area_com_pnj {
        return Err(CodigoRecusa::DestinoInvalido);
    }
    if jogador.folego < CUSTO_RUMORES {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.rumores_recarga_ticks > 0 {
        return Err(CodigoRecusa::RumoresEmRecarga);
    }
    Ok(())
}

/// Valida `greve_geral` na ordem destino, Fôlego e recarga.
fn validar_greve_geral(jogador: &Jogador, destino: Option<(f64, f64)>) -> Result<(), CodigoRecusa> {
    let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
    let distancia = (ponto.0 - jogador.posicao.0).hypot(ponto.1 - jogador.posicao.1);
    if distancia.total_cmp(&ALCANCE_GREVE_M) == std::cmp::Ordering::Greater {
        return Err(CodigoRecusa::DestinoInvalido);
    }
    if jogador.folego < CUSTO_GREVE {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.greve_recarga_ticks > 0 {
        return Err(CodigoRecusa::GreveEmRecarga);
    }
    Ok(())
}

/// Valida `atacar_pnj` quanto ao PNJ ativo no destino e ao alcance de 2 m.
fn validar_ataque_pnj(
    mundo: &Mundo,
    jogador: &Jogador,
    destino: Option<(f64, f64)>,
) -> Result<(), CodigoRecusa> {
    let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
    let distancia = (ponto.0 - jogador.posicao.0).hypot(ponto.1 - jogador.posicao.1);
    if distancia > ALCANCE_CONTATO_M || mundo.pnj_id_ativo_em_ponto(ponto).is_none() {
        return Err(CodigoRecusa::DestinoInvalido);
    }
    Ok(())
}

/// Valida `carga_piquete` quanto ao destino (≤6 m e ≠origem), Fôlego e recarga.
fn validar_carga_piquete(
    jogador: &Jogador,
    destino: Option<(f64, f64)>,
) -> Result<(), CodigoRecusa> {
    let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
    let distancia = (ponto.0 - jogador.posicao.0).hypot(ponto.1 - jogador.posicao.1);
    if !distancia.is_finite()
        || distancia.total_cmp(&ALCANCE_CARGA_M) == std::cmp::Ordering::Greater
        || ponto_igual(ponto, jogador.posicao)
    {
        return Err(CodigoRecusa::DestinoInvalido);
    }
    if jogador.folego < CUSTO_CARGA {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.carga_recarga_ticks > 0 {
        return Err(CodigoRecusa::CargaEmRecarga);
    }
    Ok(())
}

/// Valida `escambo` quanto ao posto neutro (ponto de coleta no destino e
/// jogador a ≤3 m), Fôlego, Ouro do time e recarga (`[HIPÓTESE]`/GDD §10.7, ciclo 096).
fn validar_escambo(
    mundo: &Mundo,
    jogador: &Jogador,
    destino: Option<(f64, f64)>,
) -> Result<(), CodigoRecusa> {
    let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
    if mundo.ponto_coleta_id_em_ponto(ponto).is_none()
        || !dentro_do_alcance(jogador.posicao, ponto, ALCANCE_ESCAMBO_M)
    {
        return Err(CodigoRecusa::DestinoInvalido);
    }
    if jogador.folego < CUSTO_ESCAMBO_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.escambo_recarga_ticks > 0 {
        return Err(CodigoRecusa::EscamboEmRecarga);
    }
    if mundo.ouro < CUSTO_ESCAMBO_OURO {
        return Err(CodigoRecusa::SaldoInsuficiente);
    }
    Ok(())
}

/// Valida `monopolio_local` quanto ao ponto de coleta no destino (≤10 m),
/// Fôlego, Ouro do time, recarga e monopólio já ativo
/// (`[HIPÓTESE]`/GDD §10.7, ciclo 097).
fn validar_monopolio(
    mundo: &Mundo,
    jogador: &Jogador,
    destino: Option<(f64, f64)>,
) -> Result<(), CodigoRecusa> {
    let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
    let Some(id) = mundo.ponto_coleta_id_em_ponto(ponto) else {
        return Err(CodigoRecusa::DestinoInvalido);
    };
    if !dentro_do_alcance(jogador.posicao, ponto, ALCANCE_MONOPOLIO_M) {
        return Err(CodigoRecusa::DestinoInvalido);
    }
    if jogador.folego < CUSTO_MONOPOLIO_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.monopolio_recarga_ticks > 0 {
        return Err(CodigoRecusa::MonopolioEmRecarga);
    }
    if mundo.ouro < CUSTO_MONOPOLIO_OURO {
        return Err(CodigoRecusa::SaldoInsuficiente);
    }
    if mundo
        .pontos_coleta
        .get(&id)
        .is_some_and(|estado| estado.monopolio_ticks > 0)
    {
        return Err(CodigoRecusa::MonopolioAtivo);
    }
    Ok(())
}

/// Valida `ferramentas_agricolas` quanto ao Fôlego e à recarga (ação pessoal,
/// sem destino; `[HIPÓTESE]`/GDD §10.5, ciclo 088).
fn validar_ferramentas_agricolas(jogador: &Jogador) -> Result<(), CodigoRecusa> {
    if jogador.folego < CUSTO_FERRAMENTAS_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.ferramentas_recarga_ticks > 0 {
        return Err(CodigoRecusa::FerramentasEmRecarga);
    }
    Ok(())
}

/// Valida `linha_defesa` quanto ao destino (≤8 m, ≠origem), Fôlego,
/// Materiais e recarga (`[HIPÓTESE]`/GDD §10.6, ciclo 090).
fn validar_linha_defesa(
    jogador: &Jogador,
    destino: Option<(f64, f64)>,
) -> Result<(), CodigoRecusa> {
    let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
    let distancia = (ponto.0 - jogador.posicao.0).hypot(ponto.1 - jogador.posicao.1);
    if !distancia.is_finite()
        || distancia > ALCANCE_LINHA_DEFESA_M
        || ponto_igual(ponto, jogador.posicao)
    {
        return Err(CodigoRecusa::DestinoInvalido);
    }
    if jogador.folego < CUSTO_LINHA_DEFESA_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.materiais < CUSTO_LINHA_DEFESA_MATERIAIS {
        return Err(CodigoRecusa::SaldoInsuficiente);
    }
    if jogador.linha_defesa_recarga_ticks > 0 {
        return Err(CodigoRecusa::LinhaDefesaEmRecarga);
    }
    Ok(())
}

/// Valida `plano_mestre` quanto ao alvo (Nó ≤25 m, não convertido), Fôlego,
/// recarga e vida (`[HIPÓTESE]`/GDD §10.2, ciclo 094).
fn validar_plano_mestre(
    mundo: &Mundo,
    jogador: &Jogador,
    destino: Option<(f64, f64)>,
) -> Result<(), CodigoRecusa> {
    if jogador.vida <= 0 {
        return Err(CodigoRecusa::AcaoBloqueada);
    }
    let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
    let Some(id) = mundo.no_id_em_ponto(ponto) else {
        return Err(CodigoRecusa::DestinoInvalido);
    };
    let distancia = (ponto.0 - jogador.posicao.0).hypot(ponto.1 - jogador.posicao.1);
    if !distancia.is_finite() || distancia > ALCANCE_PLANO_M {
        return Err(CodigoRecusa::DestinoInvalido);
    }
    if mundo.nos.get(&id).is_some_and(|no| no.convertido) {
        return Err(CodigoRecusa::DestinoInvalido);
    }
    if jogador.folego < CUSTO_PLANO_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.plano_recarga_ticks > 0 {
        return Err(CodigoRecusa::PlanoEmRecarga);
    }
    Ok(())
}

/// Valida `discurso_inspirador` quanto ao Fôlego e à recarga (ação pessoal,
/// sem destino; `[HIPÓTESE]`/GDD §10.2, ciclo 092).
fn validar_discurso_inspirador(jogador: &Jogador) -> Result<(), CodigoRecusa> {
    if jogador.folego < CUSTO_DISCURSO_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.discurso_recarga_ticks > 0 {
        return Err(CodigoRecusa::DiscursoEmRecarga);
    }
    Ok(())
}

/// Valida `a_revolta` quanto ao Fôlego, Suprimentos e recarga (ação pessoal,
/// sem destino; `[HIPÓTESE]`/GDD §10.5, ciclo 093).
fn validar_a_revolta(jogador: &Jogador) -> Result<(), CodigoRecusa> {
    if jogador.vida <= 0 {
        return Err(CodigoRecusa::AcaoBloqueada);
    }
    if jogador.folego < CUSTO_REVOLTA_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.suprimentos < CUSTO_REVOLTA_SUPRIMENTOS {
        return Err(CodigoRecusa::SaldoInsuficiente);
    }
    if jogador.revolta_recarga_ticks > 0 {
        return Err(CodigoRecusa::RevoltaEmRecarga);
    }
    Ok(())
}

/// Valida `sabotagem_estrutural` quanto ao alvo (Nó a ≤5 m), Fôlego,
/// Materiais, recarga e Nó não convertido (`[HIPÓTESE]`/GDD §10.3, ciclo 089).
fn validar_sabotagem_estrutural(
    mundo: &Mundo,
    jogador: &Jogador,
    destino: Option<(f64, f64)>,
) -> Result<(), CodigoRecusa> {
    let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
    let Some(id) = mundo.no_id_em_ponto(ponto) else {
        return Err(CodigoRecusa::DestinoInvalido);
    };
    let distancia = (ponto.0 - jogador.posicao.0).hypot(ponto.1 - jogador.posicao.1);
    if !distancia.is_finite() || distancia > ALCANCE_SABOTAGEM_M {
        return Err(CodigoRecusa::DestinoInvalido);
    }
    if mundo
        .nos
        .get(&id)
        .is_none_or(|no| no.convertido || no.inativo_ticks > 0)
    {
        return Err(CodigoRecusa::DestinoInvalido);
    }
    if jogador.folego < CUSTO_SABOTAGEM_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.materiais < CUSTO_SABOTAGEM_MATERIAIS {
        return Err(CodigoRecusa::SaldoInsuficiente);
    }
    if jogador.sabotagem_recarga_ticks > 0 {
        return Err(CodigoRecusa::SabotagemEmRecarga);
    }
    Ok(())
}

/// Valida `escudo` quanto ao alvo, alcance de 3 m, Fôlego e recarga.
fn validar_escudo(
    mundo: &Mundo,
    jogador: &Jogador,
    destino: Option<(f64, f64)>,
) -> Result<(), CodigoRecusa> {
    let ponto = destino.ok_or(CodigoRecusa::AlvoInvalido)?;
    let alvo_no_ponto = mundo
        .jogadores
        .values()
        .any(|alvo| ponto_igual(alvo.posicao, ponto));
    if !alvo_no_ponto {
        return Err(CodigoRecusa::AlvoInvalido);
    }
    let (origem_x, origem_y) = jogador.posicao;
    if (ponto.0 - origem_x).hypot(ponto.1 - origem_y) > ALCANCE_ESCUDO_M {
        return Err(CodigoRecusa::AlvoInvalido);
    }
    if jogador.folego < CUSTO_ESCUDO_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.escudo_recarga_ticks > 0 {
        return Err(CodigoRecusa::EscudoEmRecarga);
    }
    Ok(())
}

/// Valida `armadilha` na ordem destino/alcance, Fôlego, Materiais e recarga.
fn validar_armadilha(
    mundo: &Mundo,
    peer_id: u64,
    jogador: &Jogador,
    destino: Option<(f64, f64)>,
) -> Result<(), CodigoRecusa> {
    let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
    let distancia = (ponto.0 - jogador.posicao.0).hypot(ponto.1 - jogador.posicao.1);
    if distancia > ALCANCE_ARMADILHA_M {
        return Err(CodigoRecusa::DestinoInvalido);
    }
    if jogador.folego < CUSTO_ARMADILHA_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.materiais < CUSTO_ARMADILHA_MATERIAIS {
        return Err(CodigoRecusa::SaldoInsuficiente);
    }
    if jogador.armadilha_recarga_ticks > 0 {
        return Err(CodigoRecusa::ArmadilhaEmRecarga);
    }
    if mundo
        .armadilhas
        .values()
        .filter(|armadilha| armadilha.dono == peer_id)
        .count()
        >= MAX_ARMADILHAS_POR_JOGADOR
    {
        return Err(CodigoRecusa::SaldoInsuficiente);
    }
    Ok(())
}

/// Valida `coleta_eficiente` no ponto do jogador, com Fôlego, recarga zerada e
/// nenhum buff ativo (sem acumulação).
fn validar_coleta_eficiente(
    _mundo: &Mundo,
    jogador: &Jogador,
    destino: Option<(f64, f64)>,
) -> Result<(), CodigoRecusa> {
    let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
    if !ponto_igual(ponto, jogador.posicao) {
        return Err(CodigoRecusa::DestinoInvalido);
    }
    if jogador.folego < CUSTO_COLETA_EFICIENTE_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.coleta_eficiente_recarga_ticks > 0 {
        return Err(CodigoRecusa::ColetaEficienteEmRecarga);
    }
    if jogador.coleta_eficiente_ticks > 0 {
        return Err(CodigoRecusa::AcaoBloqueada);
    }
    Ok(())
}

/// Valida o crítico da Ilha Meio: partida em curso, jogador vivo, ainda não
/// criticou e Fôlego suficiente (`[HIPÓTESE]`, protótipo — ciclo 067, BF-009a).
///
/// O núcleo não tem enum de fases de partida; a pré-condição é o estado
/// observável equivalente (ver `specs/067-critico-ilha-meio/analyze.md`).
fn validar_critico_ilha_meio(mundo: &Mundo, jogador: &Jogador) -> Result<(), CodigoRecusa> {
    if mundo.resultado.is_some()
        || jogador.vida <= 0
        || jogador.critico_ilha_meio.is_some()
        || jogador.silenciado_ticks > 0
    {
        return Err(CodigoRecusa::AcaoBloqueada);
    }
    if jogador.folego < CUSTO_CRITICO_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    Ok(())
}

/// Valida a Fuga pelas Sombras: partida em curso, jogador vivo, sem silêncio,
/// Fôlego suficiente e recarga zerada (`[HIPÓTESE]`/GDD §10.4, ciclo 068).
fn validar_fuga_pelas_sombras(mundo: &Mundo, jogador: &Jogador) -> Result<(), CodigoRecusa> {
    if mundo.resultado.is_some() || jogador.vida <= 0 || jogador.silenciado_ticks > 0 {
        return Err(CodigoRecusa::AcaoBloqueada);
    }
    if jogador.folego < CUSTO_FUGA_FOLEGO {
        return Err(CodigoRecusa::FolegoInsuficiente);
    }
    if jogador.fuga_recarga_ticks > 0 {
        return Err(CodigoRecusa::FugaEmRecarga);
    }
    Ok(())
}

impl ValidacaoComandos {
    /// Valida um comando contra o estado autoritativo.
    ///
    /// # Errors
    ///
    /// Retorna o primeiro [`CodigoRecusa`] aplicável, na ordem do contrato:
    /// par, replay, ação, nível (`AcaoBloqueada`), destino (incluindo o limite
    /// de distância de `mover`), alvo/alcance e Fôlego para `atacar_forte`,
    /// saldo para `construir_barreira` e `construir_ponte`; `propaganda` exige
    /// Súdito no ponto do jogador, e `atacar_pnj` exige PNJ ativo em `destino`
    /// com o jogador a até 2 m desse ponto; `analise_materialista` exige PNJ ativo
    /// em `destino`, até 12 m de distância, Fôlego e recarga zerada.
    /// `espalhar_rumores` exige destino a até 10 m com PNJ ativo a até 5 m
    /// dele, Fôlego e recarga zerada. `greve_geral` exige destino a até
    /// 25 m, Fôlego e recarga zerada (bloqueada por silêncio).
    /// `propaganda_no`/`atacar_no` exigem Nó no ponto do jogador e não exigem
    /// saldo ou Fôlego. `escudo` exige um jogador no destino a até 3 m, Fôlego
    /// suficiente e recarga zerada. `armadilha` exige destino a até 3 m, Fôlego,
    /// Materiais, recarga zerada e no máximo três armadilhas ativas por jogador.
    /// `vandalismo` exige outro jogador no destino a até 2 m, Fôlego e recarga
    /// zerada; enquanto `silenciado_ticks > 0`, sinalização, propaganda,
    /// vandalismo e o crítico da Ilha Meio são recusados com `AcaoBloqueada`.
    /// `coleta_eficiente` exige o ponto do jogador, 15 de Fôlego, recarga zerada
    /// e nenhum buff ativo (a ativação não acumula). `sinalizar_alavanca` exige
    /// uma alavanca a até `ALCANCE_ALAVANCA_M` do jogador, sem destino.
    /// `rotas_comerciais` exige partida em curso, destino a até 12 m e
    /// distinto da posição, Fôlego e recarga zerada. `boicote_geral` exige
    /// partida em curso, destino dentro do Delta, Fôlego e recarga zerada.
    ///
    #[expect(clippy::too_many_lines, reason = "validação das 33 ações permitidas")]
    pub fn validar(
        mundo: &Mundo,
        peer_id: u64,
        acao: &str,
        seq: i64,
        request_id: i64,
        destino: Option<(f64, f64)>,
    ) -> Result<(), CodigoRecusa> {
        let jogador = mundo
            .jogadores
            .get(&peer_id)
            .ok_or(CodigoRecusa::PeerNaoAutorizado)?;

        if seq <= jogador.seq || request_id <= jogador.request_id {
            return Err(CodigoRecusa::SeqOuRequestReplay);
        }

        if !ACOES_PERMITIDAS.contains(&acao) {
            return Err(CodigoRecusa::AcaoDesconhecida);
        }

        // Mesmo mapa Q1/W2/E3/R6 usado pelo gate de `fase_skills`.
        if jogador.nivel < nivel_minimo_para_acao(acao) {
            return Err(CodigoRecusa::AcaoBloqueada);
        }

        if jogador.silenciado_ticks > 0 && acao_bloqueada_por_silencio(acao) {
            return Err(CodigoRecusa::AcaoBloqueada);
        }

        if acao == "sinalizar_alavanca" && mundo.alavanca_mais_proxima(jogador.posicao).is_none() {
            return Err(CodigoRecusa::AlavancaForaDeAlcance);
        }

        if acao == "mover" {
            let (x, y) = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
            let (origem_x, origem_y) = jogador.posicao;
            // Familiaridade no Delta (GDD §10.5): +25% de limite e menor
            // penalidade de lentidão apenas junto a Ponto de Coleta.
            let no_delta = jogador.postura == Some(PosturaAgricola::Familiaridade)
                && mundo.dentro_do_delta(jogador.posicao);
            let limite = if jogador.lentidao_ticks > 0 {
                if no_delta {
                    LIMITE_MOVIMENTO_M * FATOR_LENTIDAO_FAMILIARIDADE
                } else {
                    LIMITE_MOVIMENTO_M * FATOR_LENTIDAO_MOVIMENTO
                }
            } else if no_delta {
                LIMITE_MOVIMENTO_M * FATOR_MOVIMENTO_FAMILIARIDADE
            } else {
                LIMITE_MOVIMENTO_M
            };
            // Moral do Discurso (GDD §10.2): +20% sobre o limite acima,
            // compondo com lentidão/Familiaridade.
            let limite = if jogador.moral_ticks > 0 {
                limite * FATOR_MORAL_MOVIMENTO
            } else {
                limite
            };
            if (x - origem_x).hypot(y - origem_y) > limite {
                return Err(CodigoRecusa::MovimentoForaDoLimite);
            }
            // Linha de Defesa interdita a passagem (GDD §10.6): cruzar recusa.
            if mundo
                .linhas_defesa
                .values()
                .any(|linha| segmentos_se_cruzam(jogador.posicao, (x, y), linha.inicio, linha.fim))
            {
                return Err(CodigoRecusa::CaminhoBloqueado);
            }
            // Barricada bloqueia a passagem (GDD §10.3/§16: parede de 3 m).
            // Quem já está dentro do raio (o construtor a cria sob si) pode
            // sair; ninguém de fora entra nem atravessa.
            let meia_largura = LARGURA_BARREIRA_M / 2.0;
            if mundo.barreiras.values().any(|barreira| {
                let origem_dentro = (origem_x - barreira.posicao.0)
                    .hypot(origem_y - barreira.posicao.1)
                    <= meia_largura;
                !origem_dentro
                    && distancia_ponto_segmento(barreira.posicao, (origem_x, origem_y), (x, y))
                        <= meia_largura
            }) {
                return Err(CodigoRecusa::CaminhoBloqueado);
            }
        }

        if acao == "rotas_comerciais" {
            if mundo.resultado.is_some() {
                return Err(CodigoRecusa::AcaoBloqueada);
            }
            let destino = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
            if (destino.0 - jogador.posicao.0).hypot(destino.1 - jogador.posicao.1)
                > ALCANCE_ROTAS_M
                || ponto_igual(destino, jogador.posicao)
            {
                return Err(CodigoRecusa::DestinoInvalido);
            }
            if jogador.folego < CUSTO_ROTAS_FOLEGO {
                return Err(CodigoRecusa::FolegoInsuficiente);
            }
            if jogador.rota_recarga_ticks > 0 {
                return Err(CodigoRecusa::AcaoBloqueada);
            }
        }
        if acao == "boicote_geral" {
            if mundo.resultado.is_some() {
                return Err(CodigoRecusa::AcaoBloqueada);
            }
            let destino = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
            if !mundo.dentro_do_delta(destino) {
                return Err(CodigoRecusa::DestinoInvalido);
            }
            if jogador.folego < CUSTO_BOICOTE_FOLEGO {
                return Err(CodigoRecusa::FolegoInsuficiente);
            }
            if jogador.boicote_recarga_ticks > 0 {
                return Err(CodigoRecusa::AcaoBloqueada);
            }
        }
        if acao == "oficina_de_campo" {
            if mundo.resultado.is_some() || jogador.vida <= 0 {
                return Err(CodigoRecusa::AcaoBloqueada);
            }
            let destino = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
            if (destino.0 - jogador.posicao.0).hypot(destino.1 - jogador.posicao.1)
                > ALCANCE_OFICINA_M
            {
                return Err(CodigoRecusa::DestinoInvalido);
            }
            if jogador.folego < CUSTO_OFICINA_FOLEGO {
                return Err(CodigoRecusa::FolegoInsuficiente);
            }
            if jogador.materiais < CUSTO_OFICINA_MATERIAIS {
                return Err(CodigoRecusa::SaldoInsuficiente);
            }
            if jogador.oficina_recarga_ticks > 0 {
                return Err(CodigoRecusa::AcaoBloqueada);
            }
        }
        if let Some(item) = ItemOficina::do_token(acao) {
            if mundo.resultado.is_some() || jogador.vida <= 0 {
                return Err(CodigoRecusa::AcaoBloqueada);
            }
            let destino = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
            if mundo.oficina_em_alcance(destino, peer_id).is_none() {
                return Err(CodigoRecusa::DestinoInvalido);
            }
            let (preco_ouro, preco_materiais, preco_suprimentos) = item.precos();
            if mundo.ouro < preco_ouro
                || jogador.materiais < preco_materiais
                || jogador.suprimentos < preco_suprimentos
            {
                return Err(CodigoRecusa::SaldoInsuficiente);
            }
        }
        if acao == "atacar_forte" {
            validar_ataque_forte(mundo, peer_id, jogador, destino)?;
        }

        if acao == "vandalismo" {
            validar_vandalismo(mundo, jogador, destino)?;
        }

        if acao == "coletar_materiais" {
            let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
            if !ponto_igual(ponto, jogador.posicao) {
                return Err(CodigoRecusa::DestinoInvalido);
            }
        }

        if acao == "coletar_ponto" {
            let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
            if !dentro_do_alcance(jogador.posicao, ponto, ALCANCE_PONTO_COLETA_M) {
                return Err(CodigoRecusa::DestinoInvalido);
            }
            let Some(id) = mundo.ponto_coleta_id_em_ponto(ponto) else {
                return Err(CodigoRecusa::DestinoInvalido);
            };
            let estado = &mundo.pontos_coleta[&id];
            if estado.recarga_ticks > 0 || estado.ciclos_restantes == 0 {
                return Err(CodigoRecusa::PontoDeColetaEsgotado);
            }
        }

        if acao == "coleta_eficiente" {
            validar_coleta_eficiente(mundo, jogador, destino)?;
        }

        if acao == "intentar_critico_ilha_meio" {
            validar_critico_ilha_meio(mundo, jogador)?;
        }

        if acao == "fuga_pelas_sombras" {
            validar_fuga_pelas_sombras(mundo, jogador)?;
        }

        if acao == "construir_barreira" {
            let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
            if !ponto_igual(ponto, jogador.posicao) {
                return Err(CodigoRecusa::DestinoInvalido);
            }
            if jogador.materiais < CUSTO_BARREIRA_MATERIAIS {
                return Err(CodigoRecusa::SaldoInsuficiente);
            }
        }

        if acao == "construir_ponte" {
            let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
            if !ponto_igual(ponto, jogador.posicao) {
                return Err(CodigoRecusa::DestinoInvalido);
            }
            if jogador.materiais < CUSTO_PONTE_MATERIAIS {
                return Err(CodigoRecusa::SaldoInsuficiente);
            }
        }

        if acao == "propaganda" {
            let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
            let no_ponto = mundo.sudito_id_em_ponto(ponto).is_some();
            if !ponto_igual(ponto, jogador.posicao) || !no_ponto {
                return Err(CodigoRecusa::DestinoInvalido);
            }
        }

        if acao == "propaganda_no" || acao == "atacar_no" {
            let ponto = destino.ok_or(CodigoRecusa::DestinoInvalido)?;
            if !ponto_igual(ponto, jogador.posicao) {
                return Err(CodigoRecusa::DestinoInvalido);
            }
            let Some(id) = mundo.no_id_em_ponto(ponto) else {
                return Err(CodigoRecusa::DestinoInvalido);
            };
            if acao == "atacar_no" && mundo.nos[&id].inativo_ticks > 0 {
                return Err(CodigoRecusa::DestinoInvalido);
            }
        }

        if acao == "escudo" {
            validar_escudo(mundo, jogador, destino)?;
        }
        if acao == "armadilha" {
            validar_armadilha(mundo, peer_id, jogador, destino)?;
        }

        if acao == "analise_materialista" {
            validar_analise_materialista(mundo, jogador, destino)?;
        }

        if acao == "espalhar_rumores" {
            validar_espalhar_rumores(mundo, jogador, destino)?;
        }

        if acao == "greve_geral" {
            validar_greve_geral(jogador, destino)?;
        }

        if acao == "carga_piquete" {
            validar_carga_piquete(jogador, destino)?;
        }

        if acao == "ferramentas_agricolas" {
            validar_ferramentas_agricolas(jogador)?;
        }

        if acao == "sabotagem_estrutural" {
            validar_sabotagem_estrutural(mundo, jogador, destino)?;
        }

        if acao == "linha_defesa" {
            validar_linha_defesa(jogador, destino)?;
        }

        if acao == "discurso_inspirador" {
            validar_discurso_inspirador(jogador)?;
        }

        if acao == "a_revolta" {
            validar_a_revolta(jogador)?;
        }

        if acao == "plano_mestre" {
            validar_plano_mestre(mundo, jogador, destino)?;
        }

        if acao == "escambo_materiais" || acao == "escambo_suprimentos" {
            validar_escambo(mundo, jogador, destino)?;
        }

        if acao == "monopolio_local" {
            validar_monopolio(mundo, jogador, destino)?;
        }

        if acao == "atacar_pnj" {
            validar_ataque_pnj(mundo, jogador, destino)?;
        }

        Ok(())
    }
}
