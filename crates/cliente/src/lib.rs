#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

//! Layout puro e estado do jogador do cliente greybox do Núcleo Insurgência.
//!
//! Esta crate não depende da Bevy: o binário apenas consome as descrições
//! geométricas e o estado devolvidos aqui para desenhar a cena.

use std::collections::{BTreeSet, VecDeque};
use std::f32::consts::{FRAC_PI_4, SQRT_2};

use insurgencia_rede::rede::FilaComandos;
use insurgencia_sim::{
    Comando, Funcao, Jogador, Mundo, PosturaAgricola, ValidacaoComandos, ALCANCE_MONOPOLIO_M,
    CUSTO_ESCAMBO_FOLEGO, CUSTO_ESCAMBO_OURO, CUSTO_MONOPOLIO_FOLEGO, CUSTO_MONOPOLIO_OURO,
    POSICOES_NOS_LOCAIS, PV_BARREIRA, PV_PONTE, SINALIZADORES_SINCRONIA,
};

/// Meia-largura da área jogável, em unidades de tela.
pub const LIMITE_X: f32 = 580.0;

/// Modelo GLB do PNJ defensor da milícia (mesmo rig do guerreiro).
pub const MODELO_PNJ: &str =
    "modulos/insurgencia-vanilla/personagens/pnj_defensor_milicia.glb#Scene0";

/// Modelo GLB do súdito trabalhador (mesmo rig do camponês).
pub const MODELO_SUDITO: &str =
    "modulos/insurgencia-vanilla/personagens/sudito_trabalhador.glb#Scene0";

/// Modelo GLB do Nó de Controle central.
pub const MODELO_NO: &str = "modulos/insurgencia-vanilla/mapas/no_controle_central.glb#Scene0";

/// Modelo GLB da base da alavanca.
pub const MODELO_ALAVANCA: &str = "modulos/insurgencia-vanilla/mapas/alavanca_base.glb#Scene0";

/// Modelo GLB do ponto de coleta.
pub const MODELO_PONTO: &str = "modulos/insurgencia-vanilla/mapas/ponto_coleta_caixote.glb#Scene0";

/// Modelo GLB da barreira conforme o PV (`[HIPÓTESE]` visual, não cânone).
///
/// Limiares em fração do PV máximo do `sim`: 2/3 ou mais, intacta; acima de
/// zero, danificada; zerada, destruída (o `sim` normalmente já a removeu).
#[must_use]
pub fn modelo_barreira(pv: i64) -> &'static str {
    if pv.saturating_mul(3) >= PV_BARREIRA.saturating_mul(2) {
        "modulos/insurgencia-vanilla/mapas/barricada_intacta.glb#Scene0"
    } else if pv > 0 {
        "modulos/insurgencia-vanilla/mapas/barricada_danificada.glb#Scene0"
    } else {
        "modulos/insurgencia-vanilla/mapas/barricada_destruida.glb#Scene0"
    }
}

/// Modelo GLB da ponte conforme o PV (`[HIPÓTESE]` visual, não cânone).
#[must_use]
pub fn modelo_ponte(pv: i64) -> &'static str {
    if pv.saturating_mul(3) >= PV_PONTE.saturating_mul(2) {
        "modulos/insurgencia-vanilla/mapas/ponte_pronta.glb#Scene0"
    } else if pv.saturating_mul(3) >= PV_PONTE {
        "modulos/insurgencia-vanilla/mapas/ponte_terco_2.glb#Scene0"
    } else if pv > 0 {
        "modulos/insurgencia-vanilla/mapas/ponte_terco_1.glb#Scene0"
    } else {
        "modulos/insurgencia-vanilla/mapas/ponte_esqueleto.glb#Scene0"
    }
}

/// Modelo GLB do avatar para a função do jogador.
///
/// Os cinco GLB de `personagens/` compartilham o rig humanoide `RI-HUM-01`;
/// o sufixo `#Scene0` seleciona a cena única de cada arquivo.
#[must_use]
pub fn caminho_personagem(funcao: Funcao) -> &'static str {
    match funcao {
        Funcao::Artesao => "modulos/insurgencia-vanilla/personagens/artesao.glb#Scene0",
        Funcao::Guerreiro => "modulos/insurgencia-vanilla/personagens/guerreiro.glb#Scene0",
        Funcao::Intelectual => "modulos/insurgencia-vanilla/personagens/intelectual.glb#Scene0",
        Funcao::Campones => "modulos/insurgencia-vanilla/personagens/campones.glb#Scene0",
        Funcao::Agitador => "modulos/insurgencia-vanilla/personagens/agitador.glb#Scene0",
    }
}

/// Meia-altura da área jogável, em unidades de tela.
pub const LIMITE_Y: f32 = 310.0;

/// Posição inicial do avatar no plano `(x, y)`.
pub const POSICAO_INICIAL: (f32, f32) = (0.0, -236.0);

/// Deslocamento do avatar por segundo, em unidades de tela.
pub const VELOCIDADE: f32 = 260.0;

/// Fator de conversão entre pixels de tela e metros da simulação.
///
/// Constante `[HIPÓTESE]` do protótipo: um metro equivale a 100 pixels, de modo
/// que os 260 px/s do cliente correspondem a 2,6 m/s na simulação.
pub const PIXELS_POR_METRO: f64 = 100.0;

/// Silhueta 3D de uma ilha, derivada da forma 2D sem qualquer textura.
#[derive(Clone, Copy, Debug)]
pub enum Geometria3d {
    /// Prisma retangular, com extensao total nos eixos X e Z.
    Caixa {
        /// Extensao total no eixo X.
        largura: f32,
        /// Extensao total no eixo Z.
        profundidade: f32,
    },
    /// Prisma de poucos lados, com vertices a `raio` do centro.
    Prisma {
        /// Distancia do centro a cada vertice da base.
        raio: f32,
        /// Quantidade de lados da base (baixa poligonagem).
        lados: u32,
    },
}

/// Geometria usada para desenhar e testar uma ilha.
#[derive(Clone, Copy, Debug)]
pub enum Forma {
    /// Retângulo alinhado aos eixos.
    Retangulo {
        /// Largura total.
        largura: f32,
        /// Altura total.
        altura: f32,
    },
    /// Quadrado girado em 45 graus, com cada vértice a `raio` do centro.
    Losango {
        /// Distância do centro a cada vértice.
        raio: f32,
    },
}

impl Forma {
    /// Dimensões do sprite que representa a forma.
    #[must_use]
    pub fn tamanho(self) -> (f32, f32) {
        match self {
            Self::Retangulo { largura, altura } => (largura, altura),
            Self::Losango { raio } => (raio * SQRT_2, raio * SQRT_2),
        }
    }

    /// Rotação do sprite no eixo `z`, em radianos.
    #[must_use]
    pub fn rotacao(self) -> f32 {
        match self {
            Self::Retangulo { .. } => 0.0,
            Self::Losango { .. } => FRAC_PI_4,
        }
    }

    /// Converte a forma 2D na silhueta 3D correspondente.
    #[must_use]
    pub fn geometria_3d(self) -> Geometria3d {
        match self {
            Self::Retangulo { largura, altura } => Geometria3d::Caixa {
                largura,
                profundidade: altura,
            },
            Self::Losango { raio } => Geometria3d::Prisma { raio, lados: 4 },
        }
    }

    /// Testa se `ponto` está dentro da forma centrada em `centro`.
    #[must_use]
    pub fn contem(self, centro: (f32, f32), ponto: (f32, f32)) -> bool {
        let lateral = (ponto.0 - centro.0).abs();
        let vertical = (ponto.1 - centro.1).abs();
        match self {
            Self::Retangulo { largura, altura } => {
                lateral <= largura / 2.0 && vertical <= altura / 2.0
            }
            Self::Losango { raio } => lateral + vertical <= raio,
        }
    }
}

/// Uma ilha do mapa greybox.
#[derive(Clone, Copy, Debug)]
pub struct Ilha {
    /// Nome curto exibido no estado.
    pub nome: &'static str,
    /// Centro da ilha no plano `(x, y)`.
    pub centro: (f32, f32),
    /// Geometria da ilha.
    pub forma: Forma,
    /// Cor RGB com componentes entre zero e um.
    pub cor: (f32, f32, f32),
}

/// As quatro ilhas, na ordem `Topo`, `Meio`, `Inferior` e `Central`.
pub const ILHAS: [Ilha; 4] = [
    Ilha {
        nome: "Topo",
        centro: (0.0, 236.0),
        forma: Forma::Retangulo {
            largura: 360.0,
            altura: 96.0,
        },
        cor: (0.20, 0.62, 0.92),
    },
    Ilha {
        nome: "Meio",
        centro: (-320.0, 36.0),
        forma: Forma::Retangulo {
            largura: 112.0,
            altura: 248.0,
        },
        cor: (0.30, 0.82, 0.48),
    },
    Ilha {
        nome: "Inferior",
        centro: (322.0, -178.0),
        forma: Forma::Retangulo {
            largura: 196.0,
            altura: 196.0,
        },
        cor: (0.94, 0.42, 0.28),
    },
    Ilha {
        nome: "Central",
        centro: (0.0, -6.0),
        forma: Forma::Losango { raio: 104.0 },
        cor: (0.78, 0.56, 0.96),
    },
];

/// Estado puro do jogador controlado pelo cliente.
#[derive(Clone, Copy, Debug)]
pub struct EstadoJogador {
    /// Posição no plano `(x, y)`, em unidades de tela.
    pub posicao: (f32, f32),
}

/// Cria o estado inicial do jogador.
#[must_use]
pub fn estado_inicial() -> EstadoJogador {
    EstadoJogador {
        posicao: POSICAO_INICIAL,
    }
}

/// Limita uma posição à área retangular do mundo.
#[must_use]
pub fn limitar(posicao: (f32, f32)) -> (f32, f32) {
    (
        posicao.0.clamp(-LIMITE_X, LIMITE_X),
        posicao.1.clamp(-LIMITE_Y, LIMITE_Y),
    )
}

/// Aplica um deslocamento ao estado e devolve o estado já limitado.
#[must_use]
pub fn deslocar(estado: EstadoJogador, deslocamento: (f32, f32)) -> EstadoJogador {
    EstadoJogador {
        posicao: limitar((
            estado.posicao.0 + deslocamento.0,
            estado.posicao.1 + deslocamento.1,
        )),
    }
}

/// Devolve a ilha que contém `ponto`, se houver.
#[must_use]
pub fn ilha_em(ponto: (f32, f32)) -> Option<&'static Ilha> {
    ILHAS
        .iter()
        .find(|ilha| ilha.forma.contem(ilha.centro, ponto))
}

/// Converte uma posição em pixels de tela para metros da simulação.
///
/// A conversão é uma divisão por [`PIXELS_POR_METRO`], preservando a precisão
/// `f64` exigida pela comparação exata de posição dos Nós da simulação.
#[must_use]
pub fn pixels_para_metros(p: (f32, f32)) -> (f64, f64) {
    (
        f64::from(p.0) / PIXELS_POR_METRO,
        f64::from(p.1) / PIXELS_POR_METRO,
    )
}

/// Converte uma posição em metros da simulação para pixels de tela.
///
/// Inversa de [`pixels_para_metros`]: multiplica por [`PIXELS_POR_METRO`].
#[must_use]
pub fn metros_para_pixels(p: (f64, f64)) -> (f32, f32) {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "As coordenadas resultantes sao pixels de tela e cabem em f32 sem perda relevante"
    )]
    let (x, y) = (
        (p.0 * PIXELS_POR_METRO) as f32,
        (p.1 * PIXELS_POR_METRO) as f32,
    );
    (x, y)
}

/// Prefixo curto do hash canônico do espelho local, exibido na HUD.
///
/// O hash completo (`Mundo::hash_estado`) tem 64 caracteres hexadecimais; a HUD
/// mostra apenas os primeiros 12 para conferência visual de determinismo sem
/// poluir o painel. Recompor o hash inteiro continua possível pela CLI.
#[must_use]
pub fn hash_curto(hash: &str) -> String {
    hash.chars().take(12).collect()
}

/// Aproxima a posição local, em metros, de um destino da simulação quando dentro da tolerância.
///
/// Posição e destino já estão em metros (`f64`): a distância é a hipotenusa das
/// diferenças, sem conversões nem arredondamentos. O destino exato só é devolvido
/// quando a hipotenusa não excede `tolerancia_m`. Isso alinha o espelho local aos
/// Nós da simulação, cuja comparação de posição é exata (`total_cmp`, sem epsilon).
#[must_use]
pub fn aproximar_no(
    posicao_m: (f64, f64),
    destino: (f64, f64),
    tolerancia_m: f64,
) -> Option<(f64, f64)> {
    let dx = posicao_m.0 - destino.0;
    let dy = posicao_m.1 - destino.1;
    (dx.hypot(dy) <= tolerancia_m).then_some(destino)
}

/// Alcance (m) para o prompt de alavanca — espelha a validação existente (≤2 m).
pub const ALCANCE_PROMPT_ALAVANCA_M: f64 = 2.0;

/// Alcance (m) para o prompt do ponto de coleta — espelha `ALCANCE_PONTO_COLETA_M` do núcleo.
pub const ALCANCE_PROMPT_PONTO_M: f64 = 1.0;

/// Alcance (m) para o prompt de nó — espelha a ancoragem do cliente (`TOLERANCIA_NO_M`, 1 m).
pub const ALCANCE_PROMPT_NO_M: f64 = 1.0;

/// Escolhe o candidato mais próximo da origem (desempate determinístico pelo índice).
///
/// Retorna `(índice, distância_m, rumo_graus)` com rumo 0 = Norte (+y da simulação),
/// sentido horário até 360. A lista chega já ordenada pelo chamador (ordem de
/// apresentação); empates exatos de distância mantêm o primeiro índice.
#[must_use]
pub fn objetivo_mais_proximo(
    origem: (f64, f64),
    candidatos: &[(f64, f64)],
) -> Option<(usize, f64, f64)> {
    let mut melhor: Option<(usize, f64, f64)> = None;
    for (indice, &destino) in candidatos.iter().enumerate() {
        let dx = destino.0 - origem.0;
        let dy = destino.1 - origem.1;
        let distancia = dx.hypot(dy);
        let rumo = (dx.atan2(dy).to_degrees() + 360.0) % 360.0;
        let trocar = match melhor {
            None => true,
            Some((_, melhor_distancia, _)) => distancia < melhor_distancia,
        };
        if trocar {
            melhor = Some((indice, distancia, rumo));
        }
    }
    melhor
}

/// Rótulo cardeal de um deslocamento (8 setores de 45°, centrado em cada direção).
#[must_use]
pub fn direcao_caridal(dx: f64, dy: f64) -> &'static str {
    if !dx.is_finite() || !dy.is_finite() {
        return "local";
    }
    if dx == 0.0 && dy == 0.0 {
        return "local";
    }
    let rumo = (dx.atan2(dy).to_degrees() + 360.0) % 360.0;
    if rumo < 22.5 || rumo >= 337.5 {
        "N"
    } else if rumo < 67.5 {
        "NE"
    } else if rumo < 112.5 {
        "L"
    } else if rumo < 157.5 {
        "SE"
    } else if rumo < 202.5 {
        "S"
    } else if rumo < 247.5 {
        "SO"
    } else if rumo < 292.5 {
        "O"
    } else {
        "NO"
    }
}

/// Destino da Carga de Piquete: origem + direção normalizada × alcance.
///
/// Direção zero ou não finita devolve a origem (sem deslocamento), para
/// o chamador decidir não agendar o comando.
#[must_use]
pub fn destino_carga_piquete(origem: (f64, f64), direcao: (f64, f64), alcance: f64) -> (f64, f64) {
    let comprimento = direcao.0.hypot(direcao.1);
    if !comprimento.is_finite() || comprimento == 0.0 {
        return origem;
    }
    (
        origem.0 + direcao.0 / comprimento * alcance,
        origem.1 + direcao.1 / comprimento * alcance,
    )
}

/// Texto do prompt contextual dada a distância (m) ao interagível de cada tipo.
///
/// Prioridade: alavanca, depois ponto de coleta, depois nó. `None` fora de alcance.
#[must_use]
pub fn prompt_interacao(
    dist_alavanca: Option<f64>,
    dist_ponto: Option<f64>,
    dist_no: Option<f64>,
) -> Option<&'static str> {
    if dist_alavanca.is_some_and(|d| d <= ALCANCE_PROMPT_ALAVANCA_M) {
        return Some("L - acionar alavanca");
    }
    if dist_ponto.is_some_and(|d| d <= ALCANCE_PROMPT_PONTO_M) {
        return Some("J - coletar no ponto");
    }
    if dist_no.is_some_and(|d| d <= ALCANCE_PROMPT_NO_M) {
        return Some("R/F - no a frente");
    }
    None
}

/// Medidor textual ASCII de `numerador/maximo` (clamp 0..=1, arredondamento inteira).
#[must_use]
pub fn barra_texto(numerador: i64, maximo: i64, largura: usize) -> String {
    if largura == 0 {
        return String::new();
    }
    if maximo <= 0 || numerador <= 0 {
        return "-".repeat(largura);
    }
    let numerador = i128::from(numerador.min(maximo));
    let maximo = i128::from(maximo);
    let largura_i128 = i128::try_from(largura).unwrap_or(i128::MAX);
    let preenchido = ((2 * numerador * largura_i128 + maximo) / (2 * maximo)).min(largura_i128);
    let preenchido_usize = usize::try_from(preenchido).unwrap_or(largura);
    let mut barra = "#".repeat(preenchido_usize);
    barra.push_str(&"-".repeat(largura - preenchido_usize));
    barra
}

/// Fração clampada `0..=1` de `atual/total` para medidores gráficos (total ≤ 0 resolve 0).
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "valores de estado limitados a ticks/vida bem abaixo de 2^24, exatos em f32"
)]
pub fn fracao(atual: i64, total: i64) -> f32 {
    if total <= 0 || atual <= 0 {
        return 0.0;
    }
    if atual >= total {
        return 1.0;
    }
    atual as f32 / total as f32
}

/// Conta posições (pixels) que caem na ilha greybox dada.
#[must_use]
pub fn contar_presentes(posicoes_px: &[(f32, f32)], ilha: &Ilha) -> usize {
    posicoes_px
        .iter()
        .filter(|&&pos| ilha_em(pos).is_some_and(|atual| atual.nome == ilha.nome))
        .count()
}

/// Monta o painel em blocos ordenados (Estado, Progresso, Debug) a partir das seções.
#[must_use]
pub fn montar_blocos_hud(estado: &str, progresso: &str, debug: &str) -> String {
    let mut painel = String::new();
    if !estado.is_empty() {
        painel.push_str("[Estado]\n");
        painel.push_str(estado);
        painel.push('\n');
    }
    if !progresso.is_empty() {
        painel.push_str("[Progresso]\n");
        painel.push_str(progresso);
        painel.push('\n');
    }
    if !debug.is_empty() {
        painel.push_str("[Debug]\n");
        painel.push_str(debug);
        painel.push('\n');
    }
    painel.trim_end().to_owned()
}

/// Linha textual da sincronia, espelho do medidor gráfico nos quatro estados.
///
/// Precedência: entrada escalonada (falha iminente) > falha já aplicada
/// (latch) > sucesso recente (latch) > janela aberta > descanso. Assim o
/// texto nunca contradiz o medidor central no mesmo frame.
#[must_use]
pub fn linha_sincronia_hud(
    sincronia_ticks: i64,
    escalonada_ticks: i64,
    sinais: usize,
    sucesso_recente: bool,
    falha_recente: bool,
    janela: i64,
) -> String {
    if escalonada_ticks > 0 {
        format!(
            "Sincronia: FALHOU — entrada escalonada ({escalonada_ticks} ticks); sinalizar agora atrai gás"
        )
    } else if falha_recente {
        "Sincronia: FALHOU — gás aplicado na entrada escalonada".to_owned()
    } else if sucesso_recente {
        format!("Sincronia: concluida ({SINALIZADORES_SINCRONIA}/{SINALIZADORES_SINCRONIA})")
    } else if sincronia_ticks > 0 {
        let sinais_visiveis = sinais.min(SINALIZADORES_SINCRONIA);
        format!(
            "Sincronia: {} sinais {sinais_visiveis}/{SINALIZADORES_SINCRONIA} · {sincronia_ticks} ticks",
            barra_texto(sincronia_ticks, janela, 12)
        )
    } else {
        "Sincronia: —".to_owned()
    }
}

/// Escala do marcador de súdito: achatado quando convertido (forma, além da cor).
#[must_use]
pub fn escala_sudito_convertido(convertido: bool) -> [f32; 3] {
    if convertido {
        [1.3, 0.55, 1.3]
    } else {
        [1.0, 1.0, 1.0]
    }
}

/// Rotação em X do marcador de Nó (radianos): invertido quando convertido.
#[must_use]
pub fn rotacao_no_convertido(convertido: bool) -> f32 {
    if convertido {
        core::f32::consts::PI
    } else {
        0.0
    }
}

/// Deve o latch de falha armar na transição observada pelo cliente?
///
/// Verdadeiro quando a janela está fechada, a memória escalonada não está
/// ativa **e** a soma do gás dos jogadores aumentou — ou seja, o sim
/// aplicou o gás (nos escalonados, não só no jogador local). Não exige a
/// borda `escalonada_antes`: se criação e consumo da memória caem no
/// mesmo tick (batch de até 4 ticks/frame), nenhum frame observa
/// `escalonada=true`, mas a soma do gás ainda salta. A expiração natural
/// da memória apenas decrementa o gás e nunca arma o latch.
#[must_use]
pub fn deve_armar_latch_falha(
    aberta: bool,
    escalonada_agora: bool,
    soma_gas_antes: i64,
    soma_gas_agora: i64,
) -> bool {
    !aberta && !escalonada_agora && soma_gas_agora > soma_gas_antes
}

/// Posição percentual (0–100) de um ponto do mundo (metros) no minimapa schematic.
///
/// Espelha a projeção do mapa de rotas (`ILHAS` em % sobre os limites do
/// mundo) com clamp para dentro do painel, para qualquer entidade do
/// espelho (`jogadores`, `pnjs`, `nos`, alavancas, ponto de coleta).
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    reason = "coordenadas de mundo limitadas por LIMITE_X/Y, precisao de painel basta"
)]
pub fn posicao_minimapa(posicao_m: (f64, f64)) -> (f32, f32) {
    let xm = posicao_m.0 as f32;
    let ym = posicao_m.1 as f32;
    let x = ((xm + LIMITE_X) / (2.0 * LIMITE_X) * 100.0).clamp(3.0, 97.0);
    let y = ((LIMITE_Y - ym) / (2.0 * LIMITE_Y) * 100.0).clamp(6.0, 94.0);
    (x, y)
}

/// Rótulo legível (pt-BR) de uma string de evento de `Mundo.sinais`.
#[must_use]
pub fn rotulo_evento_sinal(sinal: &str) -> String {
    let tipo = sinal.split(':').next().unwrap_or(sinal);
    match tipo {
        "gas_lacrimogeneo" => "Gás lacrimogêneo aplicado".to_owned(),
        "expulsao" => "Jogador expulso da sincronia".to_owned(),
        "sincronia_iniciada" => "Sincronia iniciada".to_owned(),
        "ilha_convertida" => "Ilha convertida".to_owned(),
        "ilha_perdida" => "Ilha perdida para a Corporação".to_owned(),
        "alavanca_reiniciada" => "Alavanca reiniciada".to_owned(),
        "ponto_esgotado" => "Ponto de coleta esgotado".to_owned(),
        "penalidade_topo" => "Penalidade da Ilha do Topo: guardas dobrados".to_owned(),
        "greve_geral" => "Greve Geral: defesas inoperantes".to_owned(),
        "carga_piquete" => "Carga de Piquete: empurrão em linha".to_owned(),
        "ferramentas_agricolas" => {
            if sinal.ends_with(":familiaridade") {
                "Ferramentas Agrícolas: Familiaridade com o Terreno".to_owned()
            } else if sinal.ends_with(":enxada") {
                "Ferramentas Agrícolas: Enxada".to_owned()
            } else {
                "Ferramentas Agrícolas: postura trocada".to_owned()
            }
        }
        "sabotagem_estrutural" => "Sabotagem Estrutural: canalizando".to_owned(),
        "discurso_inspirador" => "Discurso Inspirador: moral concedida".to_owned(),
        "a_revolta" => "A Revolta: paramilitares convocados".to_owned(),
        "plano_mestre" => "Plano Mestre: defensores enfraquecidos".to_owned(),
        "linha_defesa" => "Linha de Defesa erguida".to_owned(),
        _ => format!("Evento: {sinal}"),
    }
}

/// Rótulo do slot da Sabotagem durante a canalização (`[HIPÓTESE]`/GDD §10.3,
/// ciclo 089): progresso em ticks sobre o total do `sim`.
#[must_use]
pub fn rotulo_canalizacao_sabotagem(ticks: i64) -> String {
    format!(
        "Sabotando: {}/{}",
        ticks.max(0),
        insurgencia_sim::TICKS_SABOTAGEM
    )
}

/// Nome curto da postura agrícola para o slot de ações; sem postura, o rótulo
/// genérico da ferramenta (`[HIPÓTESE]`/GDD §10.5, ciclo 088).
#[must_use]
pub fn nome_postura_agricola(postura: Option<PosturaAgricola>) -> &'static str {
    match postura {
        Some(PosturaAgricola::Enxada) => "Enxada",
        Some(PosturaAgricola::Familiaridade) => "Familiar.",
        None => "Ferram.",
    }
}

/// Remoto visível no minimapa: invisível some, salvo revelado pela Greve Geral.
///
/// O jogador local é sempre visível e não usa esta regra.
#[must_use]
pub fn jogador_visivel_no_minimapa(invisivel_ticks: i64, revelado_ticks: i64) -> bool {
    revelado_ticks > 0 || invisivel_ticks <= 0
}

/// Fração de prontidão de uma recarga: 1.0 = pronta, 0.0 = recém-disparada.
#[must_use]
pub fn fracao_recarga(restantes: i64, total: i64) -> f32 {
    if total <= 0 {
        return 1.0;
    }
    fracao(total - restantes, total)
}

/// Fator de escala da UI para janelas estreitas (abaixo de 900px: 0,78).
#[must_use]
pub fn fator_escala_responsiva(largura_janela: f32) -> f32 {
    if largura_janela < 900.0 {
        0.78
    } else {
        1.0
    }
}

/// Folga lateral (px físicos exibidos) entre o medidor e painel/molduras.
pub const FOLGA_LATERAL_MEDIDOR_PX: f32 = 6.0;

/// Teto de largura do painel principal no modo compacto (% da janela).
///
/// 43% (não os 55% do spawn) abre o vão do medidor a 640px: a 800px os
/// 430px de layout ainda vencem (`min(430·f, 43%·W)`), sem regressão.
pub const LARGURA_MAX_PAINEL_COMPACTO_PERCENT: f32 = 43.0;

/// Largura mínima do medidor (px de layout) para o conteúdo caber legível.
pub const LARGURA_MINIMA_MEDIDOR_PX: f32 = 180.0;

/// Geometria do medidor de sincronia em px de layout (pré-`UiScale`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeometriaMedidorSincronia {
    /// Largura da caixa do medidor.
    pub largura_px: f32,
    /// Translação X da raiz (a `left: 50%` soma metade da janela).
    pub translacao_x_px: f32,
}

/// Geometria do medidor para a largura dada, cabendo no vão painel→molduras.
///
/// Espelha as constantes dos spawns do cliente: painel principal em
/// `left 14px`, largura `430px` (no compacto, teto de
/// `LARGURA_MAX_PAINEL_COMPACTO_PERCENT`% da janela); molduras em
/// `right 14px`, largura `238px` com teto de 42%. Percentuais resolvem no
/// espaço de UI já escalado, logo a largura física é
/// `min(largura_layout·fator, percentual·W)` — multiplicar o percentual
/// pelo fator como se fosse px de layout subestima o painel (ACR 078).
/// Na faixa compacta o medidor parte do deslocamento atual
/// (`W/2 − 60` em layout) e encolhe até caber com
/// `FOLGA_LATERAL_MEDIDOR_PX` de cada lado, sem ficar abaixo de
/// `LARGURA_MINIMA_MEDIDOR_PX` (abaixo de ~640px o piso vence e a
/// sobreposição com as molduras é limitação documentada, não corrigida).
/// O retorno é em px de layout: nunca pré-multiplicar pelo fator, porque
/// `Val::Px` já é escalado pelo `UiScale` na resolução.
#[must_use]
pub fn geometria_medidor_sincronia(largura_janela: f32) -> GeometriaMedidorSincronia {
    let fator = fator_escala_responsiva(largura_janela);
    if fator >= 1.0 {
        return GeometriaMedidorSincronia {
            largura_px: 300.0,
            translacao_x_px: -150.0,
        };
    }
    let painel_direita = fator * 14.0
        + (430.0 * fator).min(LARGURA_MAX_PAINEL_COMPACTO_PERCENT / 100.0 * largura_janela);
    let molduras_esquerda =
        largura_janela - fator * 14.0 - (238.0 * fator).min(0.42 * largura_janela);
    let esquerda =
        (largura_janela / 2.0 - fator * 60.0).max(painel_direita + FOLGA_LATERAL_MEDIDOR_PX);
    let disponivel = molduras_esquerda - FOLGA_LATERAL_MEDIDOR_PX - esquerda;
    let largura_fisica = disponivel.clamp(LARGURA_MINIMA_MEDIDOR_PX * fator, 300.0 * fator);
    GeometriaMedidorSincronia {
        largura_px: largura_fisica / fator,
        translacao_x_px: (esquerda - largura_janela / 2.0) / fator,
    }
}

/// Altura do minimapa em px de layout em janelas altas (H ≥ 600).
pub const ALTURA_MINIMAPA_LAYOUT_PX: f32 = 188.0;

/// Altura do minimapa em px de layout em janelas baixas (H < 600).
pub const ALTURA_MINIMAPA_BAIXA_LAYOUT_PX: f32 = 132.0;

/// Altura ocupada da fileira de slots em px de layout (conteúdo + respiro).
///
/// Medida nas capturas do ciclo 079: ~75px físicos a fator 0,78
/// (≈96px de layout), com rótulos de duas linhas — não 56px (ACR 079).
pub const ALTURA_SLOTS_LAYOUT_PX: f32 = 96.0;

/// Largura de um slot de ação em px de layout (modo normal).
pub const LARGURA_SLOT_PX: f32 = 76.0;

/// Espaço entre slots em px de layout (modo normal).
pub const GAP_SLOTS_PX: f32 = 8.0;

/// Largura de um slot em janelas estreitas (<900px), onde a fileira de 15
/// slots a 76px não cabe nos 640px do piso de aceite (ciclos 091–094).
pub const LARGURA_SLOT_COMPACTO_PX: f32 = 48.0;

/// Espaço entre slots em janelas estreitas.
pub const GAP_SLOTS_COMPACTO_PX: f32 = 4.0;

/// Número de slots de ação da HUD (fonte única para geometria e testes).
pub const TOTAL_SLOTS_HUD: usize = 15;

/// Padding lateral da fileira de slots em px de layout.
pub const PADDING_SLOTS_PX: f32 = 8.0;

/// Dimensões da fileira de slots para uma janela: (largura do slot, gap,
/// largura total em px de layout).
///
/// Em janelas estreitas (<900px, fator 0,78) encolhe slot e gap para a
/// fileira caber na janela mínima de 640px: 15×48 + 14×4 + 16 = 792 px de
/// layout → 617,8 px físicos. Sem mudança acima de 900px (1268 px).
#[must_use]
pub fn dimensoes_fileira_slots(largura_janela: f32, total_slots: usize) -> (f32, f32, f32) {
    let compacto = fator_escala_responsiva(largura_janela) < 1.0;
    let (slot, gap) = if compacto {
        (LARGURA_SLOT_COMPACTO_PX, GAP_SLOTS_COMPACTO_PX)
    } else {
        (LARGURA_SLOT_PX, GAP_SLOTS_PX)
    };
    #[expect(
        clippy::cast_precision_loss,
        reason = "Contagem de slots cabe em f32 sem perda relevante"
    )]
    let n = total_slots.max(1) as f32;
    (
        slot,
        gap,
        n.mul_add(slot, (n - 1.0) * gap) + 2.0 * PADDING_SLOTS_PX,
    )
}

/// Fronteira de altura (px físicos) entre janela baixa e alta.
pub const ALTURA_CORTE_BAIXA_PX: f32 = 600.0;

/// Geometria vertical da janela em px de layout (exceto o percentual).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeometriaVerticalJanela {
    /// `bottom` da fileira de slots.
    pub bottom_slots_px: f32,
    /// Altura do painel do minimapa.
    pub altura_minimapa_px: f32,
    /// Teto de altura do painel principal (% da altura da janela).
    pub teto_altura_painel_percent: f32,
}

/// Geometria vertical para a janela dada, sem interseções a 480≤H<600.
///
/// Espelha os spawns: minimapa em `left/bottom 14px`, largura `264px`
/// (teto de 30% da largura), altura de `ALTURA_MINIMAPA_LAYOUT_PX` (ou a
/// reduzida em janelas baixas); slots centrados com a largura de `dimensoes_fileira_slots` (15 slots).
/// Para H≥600 devolve exatamente a geometria atual (minimapa cheio,
/// slots elevados só no compacto quando cruzam o minimapa, tetos de
/// 58%/92%). Para H<600 o teto do painel é o maior valor que deixa ≥8px
/// físicos de folga ao obstáculo mais alto que cruza horizontalmente o
/// painel (topo do minimapa ou dos slots), com clamp inferior de 28%.
#[must_use]
pub fn geometria_vertical_janela(
    largura_janela: f32,
    altura_janela: f32,
) -> GeometriaVerticalJanela {
    let fator = fator_escala_responsiva(largura_janela);
    let compacto = fator < 1.0;
    let altura_minimapa = if altura_janela < ALTURA_CORTE_BAIXA_PX {
        ALTURA_MINIMAPA_BAIXA_LAYOUT_PX
    } else {
        ALTURA_MINIMAPA_LAYOUT_PX
    };
    let slots_esquerda =
        (largura_janela - dimensoes_fileira_slots(largura_janela, TOTAL_SLOTS_HUD).2 * fator) / 2.0;
    let minimapa_direita = 14.0 * fator + (264.0 * fator).min(0.30 * largura_janela);
    // Elevar os slots fora do compacto só em janela baixa: a H≥600 e
    // W≥900 o teto cheio do painel cruzaria a fileira elevada.
    let eleva_slots =
        slots_esquerda < minimapa_direita && (compacto || altura_janela < ALTURA_CORTE_BAIXA_PX);
    let bottom_slots = if eleva_slots {
        14.0 + altura_minimapa + 8.0
    } else {
        14.0
    };
    let teto_atual = if compacto { 58.0 } else { 92.0 };
    let teto_altura_painel_percent = if altura_janela >= ALTURA_CORTE_BAIXA_PX {
        teto_atual
    } else {
        let painel_percentual = if compacto {
            LARGURA_MAX_PAINEL_COMPACTO_PERCENT
        } else {
            55.0
        };
        let painel_direita =
            14.0 * fator + (430.0 * fator).min(painel_percentual / 100.0 * largura_janela);
        let mut obstaculo = (14.0 + altura_minimapa) * fator;
        if slots_esquerda < painel_direita {
            obstaculo = obstaculo.max((bottom_slots + ALTURA_SLOTS_LAYOUT_PX) * fator);
        }
        let teto = (altura_janela - 14.0 * fator - 8.0 - obstaculo) / altura_janela * 100.0;
        teto.clamp(28.0, teto_atual)
    };
    GeometriaVerticalJanela {
        bottom_slots_px: bottom_slots,
        altura_minimapa_px: altura_minimapa,
        teto_altura_painel_percent,
    }
}

/// Posições fixas dos bots não-líderes (grade determinística fora dos Nós).
pub const POSICOES_BOTS_IDLE: [(f64, f64); 4] =
    [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)];

/// Próximo destino da patrulha: passo de 0,9m rumo ao canto corrente do ciclo.
///
/// Stateless: o canto vem de `(tick/300 + peer) mod 4` sobre
/// `(±120,±90)m` — longe o bastante para o deslocamento aparecer no
/// minimapa (o perímetro de ±1m colidia no centro, indistinguível).
/// O passo clampado a 0,9m respeita o limite de 1,0m do `mover` validado.
#[must_use]
pub fn destino_patrulha(posicao: (f64, f64), tick: i64, peer_id: u64) -> (f64, f64) {
    const CANTOS: [(f64, f64); 4] = [
        (120.0, 90.0),
        (-120.0, 90.0),
        (-120.0, -90.0),
        (120.0, -90.0),
    ];
    let fase = tick.div_euclid(300).rem_euclid(4);
    let deslocamento = i64::try_from(peer_id % 4).unwrap_or(0);
    let indice = usize::try_from((fase + deslocamento).rem_euclid(4)).unwrap_or(0);
    let alvo = CANTOS[indice];
    let (dx, dy) = (alvo.0 - posicao.0, alvo.1 - posicao.1);
    let distancia = dx.hypot(dy);
    if distancia <= 0.9 {
        alvo
    } else {
        (
            posicao.0 + dx / distancia * 0.9,
            posicao.1 + dy / distancia * 0.9,
        )
    }
}

/// Decisão pura dos bots locais: `propaganda_no` 1×/líder e patrulha dos demais.
///
/// Determinística e sem estado paralelo: só emite para peer presente em
/// `bots` (iterados em ordem ascendente, sem duplicatas, qualquer que seja
/// a ordem do chamador). Líderes (peer < 7): posicionados exatamente num Nó
/// de Controle, com nível ≥ 3 e ainda sem alvo (`no_alvo` é o registro de
/// "já agiu" — o `sim` o fixa ao aplicar a Propaganda); um disparo já
/// enfileirado cancela a reemissão (GUI pode decidir em frames sem tick).
/// Patrulha (peer ≥ 7, ramo estrito — `mover` zera os canais do próprio
/// peer no `sim` e nunca pode tocar um líder): um `mover` por chamada rumo
/// ao canto corrente do ciclo de patrulha, salvo imobilizado ou `mover` já
/// enfileirado. Cada comando é pré-validado com
/// `seq`/`request_id` = monotônicos do próprio `Jogador` + 1.
#[must_use]
pub fn comandos_bots(mundo: &Mundo, bots: &[u64]) -> Vec<Comando> {
    let mut ordenados: Vec<u64> = bots.to_vec();
    ordenados.sort_unstable();
    ordenados.dedup();
    let mut comandos = Vec::new();
    for &peer_id in &ordenados {
        let Some(jogador) = mundo.jogadores.get(&peer_id) else {
            continue;
        };
        if peer_id >= 7 {
            // Só os quatro slots de idle (7..=10) têm perímetro definido.
            let tem_idle = usize::try_from(peer_id - 7)
                .ok()
                .and_then(|indice| POSICOES_BOTS_IDLE.get(indice))
                .is_some();
            if !tem_idle {
                continue;
            }
            if jogador.imobilizado_ticks > 0 {
                continue;
            }
            let destino = destino_patrulha(jogador.posicao, mundo.tick, peer_id);
            if destino == jogador.posicao {
                continue;
            }
            let ja_enfileirado = mundo
                .comandos_pendentes
                .iter()
                .any(|comando| comando.peer_id == peer_id && comando.acao == "mover");
            if ja_enfileirado {
                continue;
            }
            let seq = jogador.seq.saturating_add(1);
            let request_id = jogador.request_id.saturating_add(1);
            if ValidacaoComandos::validar(mundo, peer_id, "mover", seq, request_id, Some(destino))
                .is_ok()
            {
                comandos.push(Comando {
                    peer_id,
                    acao: "mover".to_owned(),
                    seq,
                    request_id,
                    destino: Some(destino),
                });
            }
            continue;
        }
        if jogador.nivel < 3 || jogador.no_alvo.is_some() {
            continue;
        }
        let Some(&(_, posicao)) = POSICOES_NOS_LOCAIS
            .iter()
            .find(|&&(_, posicao_no)| posicao_no == jogador.posicao)
        else {
            continue;
        };
        let ja_enfileirado = mundo.comandos_pendentes.iter().any(|comando| {
            comando.peer_id == peer_id
                && comando.acao == "propaganda_no"
                && comando.destino == Some(posicao)
        });
        if ja_enfileirado {
            continue;
        }
        let seq = jogador.seq.saturating_add(1);
        let request_id = jogador.request_id.saturating_add(1);
        if ValidacaoComandos::validar(
            mundo,
            peer_id,
            "propaganda_no",
            seq,
            request_id,
            Some(posicao),
        )
        .is_ok()
        {
            comandos.push(Comando {
                peer_id,
                acao: "propaganda_no".to_owned(),
                seq,
                request_id,
                destino: Some(posicao),
            });
        }
    }
    comandos
}

/// Diferenças ordenadas entre malhas dinâmicas presentes e PNJs ativos.
///
/// Devolve `(a_spawn, a_remover)`: spawn = ativos − presentes (novos ou
/// reativados), remover = presentes − ativos (inativos ou ausentes).
/// Conjuntos de entrada já deduplicados por construção (`BTreeSet`).
#[must_use]
pub fn marcadores_pnj_a_sincronizar(
    presentes: &BTreeSet<u64>,
    ativos: &BTreeSet<u64>,
) -> (Vec<u64>, Vec<u64>) {
    let a_spawn: Vec<u64> = ativos.difference(presentes).copied().collect();
    let a_remover: Vec<u64> = presentes.difference(ativos).copied().collect();
    (a_spawn, a_remover)
}

/// Sufixo textual da canalização interrompida (além do vermelho/congelamento).
#[must_use]
pub fn rotulo_canal_interrompido(interrompida: bool) -> &'static str {
    if interrompida {
        " · INTERROMPIDA"
    } else {
        ""
    }
}

/// Destino de um passo de movimento enviado à rede: posição autoritativa em
/// metros mais `passo_m` na direção normalizada. `None` sem direção.
#[must_use]
pub fn destino_movimento_rede(
    base_m: (f64, f64),
    direcao: (f32, f32),
    passo_m: f64,
) -> Option<(f64, f64)> {
    let comprimento = f64::from(direcao.0).hypot(f64::from(direcao.1));
    if comprimento <= f64::EPSILON {
        return None;
    }
    let (dx, dy) = (
        f64::from(direcao.0) / comprimento,
        f64::from(direcao.1) / comprimento,
    );
    Some((base_m.0 + dx * passo_m, base_m.1 + dy * passo_m))
}

/// Transfere os comandos de `peer` pendentes do mundo local para a fila da
/// rede, preservando a ordem; os demais peers permanecem na fila local.
/// Devolve quantos foram encaminhados.
pub fn drenar_entrada(pendentes: &mut VecDeque<Comando>, fila: &FilaComandos, peer: u64) -> usize {
    let mut drenados = 0;
    let mut restantes = VecDeque::new();
    while let Some(comando) = pendentes.pop_front() {
        if comando.peer_id == peer {
            if !fila.enviar(&comando.acao, comando.destino) {
                // Lock envenenado: devolve e para, sem perder o comando.
                pendentes.push_front(comando);
                break;
            }
            drenados += 1;
        } else {
            restantes.push_back(comando);
        }
    }
    pendentes.append(&mut restantes);
    drenados
}

/// Guardas de boot do espelho local marcados como defensores de elite.
///
/// Composição autorizada pelo SWE em 2026-12-22 (`[HIPÓTESE]` de protótipo,
/// não cânone): exatamente um dos quatro guardas. O GDD afirma que defensores
/// de elite existem (resistem à metade da confusão de rumores, §10.4), sem
/// fixar quantidade.
pub const PNJS_ELITE_INICIAIS: [u64; 1] = [1];

/// `true` quando o guarda de boot `id` é um defensor de elite.
#[must_use]
pub fn elite_inicial(id: u64) -> bool {
    PNJS_ELITE_INICIAIS.contains(&id)
}

/// Dimensões do cone que marca um PNJ no espelho: `(raio, altura)`.
///
/// Defensores de elite são maiores **e** de outra cor (nunca só cor, para
/// acessibilidade): `[HIPÓTESE]` de protótipo da composição autorizada.
#[must_use]
pub fn dimensoes_marcador_pnj(elite: bool) -> (f32, f32) {
    if elite {
        (14.0, 48.0)
    } else {
        (9.0, 30.0)
    }
}

/// Posições de boot dos quatro guardas do espelho local, em metros
/// (`[HIPÓTESE]`/protótipo, não cânone). O guarda de elite nasce sobre a Ilha
/// Central (a 2,36 m do ponto de partida); os demais ficam junto ao jogador.
pub const PNJS_INICIAIS: [(u64, (f64, f64)); 4] = [
    (1, (0.0, 0.0)),
    (2, (-0.04, -2.36)),
    (3, (0.0, -2.32)),
    (4, (0.0, -2.40)),
];

/// Rótulo do objetivo de um PNJ na HUD: o defensor de elite é nomeado.
#[must_use]
pub fn rotulo_objetivo_pnj(elite: bool) -> &'static str {
    if elite {
        "PNJ elite"
    } else {
        "PNJ"
    }
}

/// Modo de abertura da janela, derivado somente dos argumentos.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConfiguracaoJanela {
    /// A janela nasce minimizada e não deve roubar foco.
    pub minimizada: bool,
    /// `true` somente com `--primeiro-plano` explícito e sem `--minimizado`.
    pub focada: bool,
}

/// Deriva o modo da janela: foco em primeiro plano SÓ com `--primeiro-plano`.
///
/// `--minimizado` sempre vence (é o padrão dos agentes); sem argumentos a
/// janela abre minimizada. Nenhum outro argumento habilita foco.
#[must_use]
pub fn configuracao_janela(args: &[String]) -> ConfiguracaoJanela {
    let primeiro_plano = args.iter().any(|arg| arg == "--primeiro-plano");
    let minimizado = args.iter().any(|arg| arg == "--minimizado");
    let focada = primeiro_plano && !minimizado;
    ConfiguracaoJanela {
        minimizada: !focada,
        focada,
    }
}

/// Quadro padrão em que a captura é disparada quando `--captura-quadro` falta.
pub const QUADRO_CAPTURA_PADRAO: u32 = 240;

/// Pedido de captura de tela do cliente: `--captura <arquivo> [--captura-quadro N]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturaQuadro {
    /// Caminho do arquivo de imagem a gravar.
    pub caminho: String,
    /// Quadro renderizado (1-based) em que a captura é disparada.
    pub quadro: u32,
}

/// Interpreta `--captura` e `--captura-quadro` na linha de comando.
///
/// A opção vale para qualquer execução (solo ou conectada): o quadro é lido do
/// render target da janela, não de uma captura externa do servidor gráfico.
///
/// # Errors
/// Devolve mensagem quando falta o valor de uma opção, quando o caminho é
/// vazio, quando o quadro não é um inteiro positivo ou quando
/// `--captura-quadro` aparece sem `--captura`.
pub fn parse_captura(args: &[String]) -> Result<Option<CapturaQuadro>, String> {
    let mut captura: Option<CapturaQuadro> = None;
    let mut quadro: Option<u32> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--captura" => {
                let caminho = args
                    .get(i + 1)
                    .filter(|valor| !valor.is_empty() && !valor.starts_with("--"))
                    .ok_or_else(|| "--captura exige um caminho de arquivo".to_string())?;
                captura = Some(CapturaQuadro {
                    caminho: caminho.clone(),
                    quadro: QUADRO_CAPTURA_PADRAO,
                });
                i += 2;
            }
            "--captura-quadro" => {
                let valor = args
                    .get(i + 1)
                    .ok_or_else(|| "--captura-quadro exige um número de quadro".to_string())?;
                let n: u32 = valor
                    .parse()
                    .map_err(|_| format!("--captura-quadro inválido: {valor}"))?;
                if n == 0 {
                    return Err("--captura-quadro deve ser positivo".to_string());
                }
                quadro = Some(n);
                i += 2;
            }
            _ => i += 1,
        }
    }
    if quadro.is_some() && captura.is_none() {
        return Err("--captura-quadro exige --captura".to_string());
    }
    if let (Some(c), Some(q)) = (&mut captura, quadro) {
        c.quadro = q;
    }
    Ok(captura)
}

/// Devolve o ponto de coleta mais próximo do jogador (id e posição), com
/// desempate pelo menor `id`. Usado como destino de `escambo_*` e
/// `monopolio_local`; a distância ao quadrado preserva a ordem e `total_cmp`
/// mantém o desempate determinístico.
#[must_use]
pub fn posicao_ponto_coleta_mais_proximo(
    mundo: &Mundo,
    jogador: (f64, f64),
) -> Option<(u64, (f64, f64))> {
    let (x, y) = jogador;
    mundo
        .pontos_coleta
        .values()
        .min_by(|a, b| {
            let da = (a.posicao.0 - x).mul_add(a.posicao.0 - x, (a.posicao.1 - y).powi(2));
            let db = (b.posicao.0 - x).mul_add(b.posicao.0 - x, (b.posicao.1 - y).powi(2));
            da.total_cmp(&db).then_with(|| a.id.cmp(&b.id))
        })
        .map(|ponto| (ponto.id, ponto.posicao))
}

/// Indica se o espelho local impede o escambo (nível/Fôlego/Ouro/recarga/vida).
#[must_use]
pub fn atualizado_invalido_escambo(jogador: &Jogador, mundo: &Mundo) -> bool {
    jogador.nivel < 1
        || jogador.folego < CUSTO_ESCAMBO_FOLEGO
        || jogador.escambo_recarga_ticks > 0
        || jogador.vida <= 0
        || mundo.ouro < CUSTO_ESCAMBO_OURO
}

/// Indica se o espelho local impede o monopólio (nível/Fôlego/Ouro/recarga/vida
/// e ponto de coleta livre).
#[must_use]
pub fn atualizado_invalido_monopolio(jogador: &Jogador, mundo: &Mundo) -> bool {
    if jogador.nivel < 3
        || jogador.folego < CUSTO_MONOPOLIO_FOLEGO
        || jogador.monopolio_recarga_ticks > 0
        || jogador.vida <= 0
        || mundo.ouro < CUSTO_MONOPOLIO_OURO
    {
        return true;
    }
    let origem = jogador.posicao;
    let alcance2 = ALCANCE_MONOPOLIO_M.powi(2);
    let ponto_livre = mundo.pontos_coleta.values().any(|ponto| {
        let dx = ponto.posicao.0 - origem.0;
        let dy = ponto.posicao.1 - origem.1;
        dx.mul_add(dx, dy * dy) <= alcance2 && ponto.monopolio_ticks == 0
    });
    !ponto_livre
}

#[cfg(test)]
mod testes {
    use insurgencia_sim::{
        CUSTO_ESCAMBO_FOLEGO, CUSTO_ESCAMBO_OURO, CUSTO_MONOPOLIO_FOLEGO, CUSTO_MONOPOLIO_OURO,
    };
    #[test]
    fn caminho_personagem_cobre_as_cinco_funcoes() {
        use insurgencia_sim::Funcao;
        let funcoes = [
            (Funcao::Artesao, "artesao.glb#Scene0"),
            (Funcao::Guerreiro, "guerreiro.glb#Scene0"),
            (Funcao::Intelectual, "intelectual.glb#Scene0"),
            (Funcao::Campones, "campones.glb#Scene0"),
            (Funcao::Agitador, "agitador.glb#Scene0"),
        ];
        for (funcao, esperado) in funcoes {
            let caminho = super::caminho_personagem(funcao);
            assert!(caminho.ends_with(esperado), "{caminho}");
            assert!(
                caminho.starts_with("modulos/insurgencia-vanilla/personagens/"),
                "{caminho}"
            );
        }
        assert!(super::MODELO_PNJ.ends_with("pnj_defensor_milicia.glb#Scene0"));
        assert!(super::MODELO_SUDITO.ends_with("sudito_trabalhador.glb#Scene0"));
    }

    #[test]
    fn modelo_mundo_aponta_para_os_props() {
        for (caminho, esperado) in [
            (super::MODELO_NO, "no_controle_central.glb#Scene0"),
            (super::MODELO_ALAVANCA, "alavanca_base.glb#Scene0"),
            (super::MODELO_PONTO, "ponto_coleta_caixote.glb#Scene0"),
        ] {
            assert!(
                caminho.starts_with("modulos/insurgencia-vanilla/mapas/"),
                "{caminho}"
            );
            assert!(caminho.ends_with(esperado), "{caminho}");
        }
    }

    #[test]
    fn modelo_estrutura_muda_com_o_pv() {
        use insurgencia_sim::{PV_BARREIRA, PV_PONTE};
        // Fronteiras de 2/3: com PV_BARREIRA=200, 134 fica intacta e 133 danificada.
        assert!(super::modelo_barreira(PV_BARREIRA).ends_with("barricada_intacta.glb#Scene0"));
        assert!(super::modelo_barreira(134).ends_with("barricada_intacta.glb#Scene0"));
        assert!(super::modelo_barreira(133).ends_with("barricada_danificada.glb#Scene0"));
        assert!(super::modelo_barreira(1).ends_with("barricada_danificada.glb#Scene0"));
        assert!(super::modelo_barreira(0).ends_with("barricada_destruida.glb#Scene0"));
        // Saturação fora do intervalo do sim: negativo destrói, acima do máximo intacta.
        assert!(super::modelo_barreira(-1).ends_with("barricada_destruida.glb#Scene0"));
        assert!(
            super::modelo_barreira(PV_BARREIRA + 1_000).ends_with("barricada_intacta.glb#Scene0")
        );
        // Com PV_PONTE=60: pronta em 40, terço 2 em 20-39, terço 1 em 1-19.
        assert!(super::modelo_ponte(PV_PONTE).ends_with("ponte_pronta.glb#Scene0"));
        assert!(super::modelo_ponte(40).ends_with("ponte_pronta.glb#Scene0"));
        assert!(super::modelo_ponte(39).ends_with("ponte_terco_2.glb#Scene0"));
        assert!(super::modelo_ponte(20).ends_with("ponte_terco_2.glb#Scene0"));
        assert!(super::modelo_ponte(19).ends_with("ponte_terco_1.glb#Scene0"));
        assert!(super::modelo_ponte(1).ends_with("ponte_terco_1.glb#Scene0"));
        assert!(super::modelo_ponte(0).ends_with("ponte_esqueleto.glb#Scene0"));
        assert!(super::modelo_ponte(-1).ends_with("ponte_esqueleto.glb#Scene0"));
        assert!(super::modelo_ponte(PV_PONTE + 100).ends_with("ponte_pronta.glb#Scene0"));
    }

    #[test]
    fn drenar_entrada_transfere_para_a_fila_em_ordem() {
        let mut pendentes = std::collections::VecDeque::new();
        pendentes.push_back(insurgencia_sim::Comando {
            peer_id: 1,
            acao: "mover".to_string(),
            seq: 1,
            request_id: 1,
            destino: Some((0.5, 0.0)),
        });
        pendentes.push_back(insurgencia_sim::Comando {
            peer_id: 1,
            acao: "escudo".to_string(),
            seq: 2,
            request_id: 2,
            destino: None,
        });
        let fila = super::FilaComandos::nova();
        assert_eq!(
            super::drenar_entrada(&mut std::collections::VecDeque::new(), &fila, 1),
            0
        );
        assert_eq!(super::drenar_entrada(&mut pendentes, &fila, 1), 2);
        assert!(pendentes.is_empty());
        assert_eq!(
            fila.proximo(),
            Some(("mover".to_string(), Some((0.5, 0.0))))
        );
        assert_eq!(fila.proximo(), Some(("escudo".to_string(), None)));
        assert_eq!(fila.proximo(), None);
        let mut alheio = std::collections::VecDeque::new();
        alheio.push_back(insurgencia_sim::Comando {
            peer_id: 7,
            acao: "mover".to_string(),
            seq: 1,
            request_id: 1,
            destino: None,
        });
        assert_eq!(super::drenar_entrada(&mut alheio, &fila, 1), 0);
        assert_eq!(alheio.len(), 1, "comando de outro peer fica na fila local");
    }

    #[test]
    fn destino_de_rede_normaliza_e_ignora_zero() {
        assert_eq!(
            super::destino_movimento_rede((1.0, 2.0), (0.0, 0.0), 0.4),
            None
        );
        let leste = super::destino_movimento_rede((1.0, 2.0), (2.0, 0.0), 0.4);
        assert_eq!(leste, Some((1.4, 2.0)));
        let diagonal = super::destino_movimento_rede((0.0, 0.0), (1.0, 1.0), 0.4);
        let (x, y) = diagonal.expect("diagonal");
        assert!((x - y).abs() < 1e-12 && (x.hypot(y) - 0.4).abs() < 1e-12);
    }

    use super::{
        aproximar_no, barra_texto, comandos_bots, contar_presentes, deslocar, destino_patrulha,
        deve_armar_latch_falha, direcao_caridal, escala_sudito_convertido, estado_inicial,
        fator_escala_responsiva, fracao, fracao_recarga, geometria_medidor_sincronia,
        geometria_vertical_janela, hash_curto, ilha_em, linha_sincronia_hud,
        marcadores_pnj_a_sincronizar, metros_para_pixels, montar_blocos_hud, objetivo_mais_proximo,
        pixels_para_metros, posicao_minimapa, prompt_interacao, rotacao_no_convertido,
        rotulo_canal_interrompido, rotulo_evento_sinal, Forma, ILHAS, LIMITE_X, LIMITE_Y,
        POSICAO_INICIAL,
    };
    use insurgencia_sim::{semear_espelho_local, Mundo, ResultadoPartida, ValidacaoComandos};

    #[test]
    fn estado_inicial_dentro_dos_limites() {
        let estado = estado_inicial();
        assert!((estado.posicao.0).abs() < 1e-6);
        assert!((estado.posicao.1 - POSICAO_INICIAL.1).abs() < 1e-6);
        assert!(estado.posicao.0 >= -LIMITE_X && estado.posicao.0 <= LIMITE_X);
        assert!(estado.posicao.1 >= -LIMITE_Y && estado.posicao.1 <= LIMITE_Y);
        assert_eq!(ILHAS.len(), 4);
    }

    #[test]
    fn deslocamento_respeita_os_limites() {
        let canto_superior = deslocar(estado_inicial(), (10_000.0, 10_000.0));
        assert!((canto_superior.posicao.0 - LIMITE_X).abs() < 1e-6);
        assert!((canto_superior.posicao.1 - LIMITE_Y).abs() < 1e-6);

        let canto_inferior = deslocar(estado_inicial(), (-10_000.0, -10_000.0));
        assert!((canto_inferior.posicao.0 + LIMITE_X).abs() < 1e-6);
        assert!((canto_inferior.posicao.1 + LIMITE_Y).abs() < 1e-6);
    }

    #[test]
    fn ilhas_tem_nomes_e_centros_validos() {
        assert_eq!(ILHAS[0].nome, "Topo");
        assert_eq!(ILHAS[1].nome, "Meio");
        assert_eq!(ILHAS[2].nome, "Inferior");
        assert_eq!(ILHAS[3].nome, "Central");
        assert_ne!(ILHAS[0].nome, ILHAS[3].nome);

        for ilha in &ILHAS {
            assert!(ilha.forma.contem(ilha.centro, ilha.centro));
            assert!(ilha.centro.0 >= -LIMITE_X && ilha.centro.0 <= LIMITE_X);
            assert!(ilha.centro.1 >= -LIMITE_Y && ilha.centro.1 <= LIMITE_Y);
        }
    }

    #[test]
    fn ilha_em_identifica_o_centro_e_o_vazio() {
        assert_eq!(
            ilha_em(ILHAS[3].centro).map(|ilha| ilha.nome),
            Some("Central")
        );
        assert!(ilha_em(POSICAO_INICIAL).is_none());
        assert!(ilha_em((0.0, -1000.0)).is_none());
    }

    #[test]
    fn formas_tem_tamanho_e_rotacao_coerentes() {
        let retangulo = Forma::Retangulo {
            largura: 40.0,
            altura: 20.0,
        };
        let (largura, altura) = retangulo.tamanho();
        assert!((largura - 40.0).abs() < 1e-6);
        assert!((altura - 20.0).abs() < 1e-6);
        assert_eq!(retangulo.rotacao(), 0.0);

        let losango = Forma::Losango { raio: 10.0 };
        let (lado_a, lado_b) = losango.tamanho();
        assert!((lado_a - lado_b).abs() < 1e-6);
        assert!(losango.rotacao() > 0.0);
    }

    #[test]
    fn aproximar_no_aceita_coincidencia_exata() {
        let destino: (f64, f64) = (1.5, -2.5);
        let posicao_m: (f64, f64) = (1.5, -2.5);
        assert_eq!(aproximar_no(posicao_m, destino, 2.0), Some(destino));
    }

    #[test]
    fn aproximar_no_aceita_posicao_dentro_da_tolerancia() {
        let destino: (f64, f64) = (1.5, -2.5);
        let posicao_m: (f64, f64) = (1.5, -1.0);
        assert_eq!(aproximar_no(posicao_m, destino, 2.0), Some(destino));
    }

    #[test]
    fn aproximar_no_recusa_posicao_fora_da_tolerancia() {
        let destino: (f64, f64) = (1.5, -2.5);
        let posicao_m: (f64, f64) = (10.0, -2.5);
        assert_eq!(aproximar_no(posicao_m, destino, 2.0), None);
    }

    #[test]
    fn pixels_para_metros_converte_velocidade_conhecida() {
        assert_eq!(pixels_para_metros((260.0, 0.0)), (2.6, 0.0));
    }

    #[test]
    fn hash_curto_limita_a_doze_caracteres() {
        assert_eq!(hash_curto("0123456789abcdef"), "0123456789ab");
        assert_eq!(hash_curto("abc"), "abc");
        assert_eq!(hash_curto(""), "");
    }

    #[test]
    fn montar_blocos_hud_ordena_estado_progresso_debug() {
        let painel = montar_blocos_hud("VIDA", "PROGRESSO", "DEBUG");
        let i_estado = painel.find("[Estado]").expect("bloco Estado");
        let i_progresso = painel.find("[Progresso]").expect("bloco Progresso");
        let i_debug = painel.find("[Debug]").expect("bloco Debug");
        assert!(i_estado < i_progresso && i_progresso < i_debug);
        assert!(
            painel.contains("VIDA") && painel.contains("PROGRESSO") && painel.contains("DEBUG")
        );
        let sem_debug = montar_blocos_hud("E", "P", "");
        assert!(!sem_debug.contains("[Debug]"));
        assert!(sem_debug.contains("[Estado]"));
    }

    #[test]
    fn fracao_clampa_nos_limites() {
        assert_eq!(fracao(0, 100), 0.0);
        assert_eq!(fracao(-5, 100), 0.0);
        assert_eq!(fracao(50, 100), 0.5);
        assert_eq!(fracao(100, 100), 1.0);
        assert_eq!(fracao(150, 100), 1.0);
        assert_eq!(fracao(10, 0), 0.0);
        assert_eq!(fracao(10, -3), 0.0);
    }

    #[test]
    fn contar_presentes_conta_apenas_na_ilha_dada() {
        let topo = &ILHAS[0];
        let central = &ILHAS[3];
        let posicoes = [
            topo.centro,
            topo.centro,
            central.centro,
            (10_000.0, 10_000.0),
        ];
        assert_eq!(contar_presentes(&posicoes, topo), 2);
        assert_eq!(contar_presentes(&posicoes, central), 1);
        assert_eq!(contar_presentes(&[], topo), 0);
        // Ponto interno junto a fronteira (quase no raio/largura) conta; além, não.
        let (bx, by) = match topo.forma {
            Forma::Losango { raio } => (topo.centro.0 + raio * 0.999, topo.centro.1),
            Forma::Retangulo { largura, .. } => (topo.centro.0 + largura * 0.4995, topo.centro.1),
        };
        assert_eq!(contar_presentes(&[(bx, by)], topo), 1);
        assert_eq!(contar_presentes(&[(bx + 1.0, by)], topo), 0);
    }

    #[test]
    fn metros_para_pixels_inverte_pixels_para_metros() {
        let p: (f32, f32) = (260.0, -236.0);
        let (x, y) = metros_para_pixels(pixels_para_metros(p));
        assert!((f64::from(x) - f64::from(p.0)).abs() < 1e-6);
        assert!((f64::from(y) - f64::from(p.1)).abs() < 1e-6);
    }

    #[test]
    fn objetivo_mais_proximo_escolhe_menor_distancia_com_desempate_pelo_indice() {
        assert_eq!(objetivo_mais_proximo((0.0, 0.0), &[]), None);
        let (indice, distancia, rumo) =
            objetivo_mais_proximo((0.0, 0.0), &[(3.0, 4.0), (1.0, 0.0), (0.0, -1.0)])
                .expect("com candidatos");
        assert_eq!(indice, 1, "empate a 1 m mantem o primeiro indice");
        assert!((distancia - 1.0).abs() < 1e-9);
        assert!((rumo - 90.0).abs() < 1e-9, "rumo Leste");
    }

    #[test]
    fn direcao_caridal_cobre_os_oito_setores_e_o_centro() {
        assert_eq!(direcao_caridal(0.0, 1.0), "N");
        assert_eq!(direcao_caridal(1.0, 1.0), "NE");
        assert_eq!(direcao_caridal(1.0, 0.0), "L");
        assert_eq!(direcao_caridal(1.0, -1.0), "SE");
        assert_eq!(direcao_caridal(0.0, -1.0), "S");
        assert_eq!(direcao_caridal(-1.0, -1.0), "SO");
        assert_eq!(direcao_caridal(-1.0, 0.0), "O");
        assert_eq!(direcao_caridal(-1.0, 1.0), "NO");
        assert_eq!(direcao_caridal(0.0, 0.0), "local");
        // Fronteiras de setor: 22,5° ja e NE; 337,5° volta a N; NaN e "local".
        assert_eq!(direcao_caridal(0.39, 0.92), "NE");
        assert_eq!(direcao_caridal(-0.38, 0.92), "N");
        assert_eq!(direcao_caridal(f64::NAN, 1.0), "local");
        assert_eq!(direcao_caridal(1.0, f64::INFINITY), "local");
    }

    #[test]
    fn prompt_interacao_respeita_prioridade_e_limiares() {
        assert_eq!(
            prompt_interacao(Some(2.0), Some(0.5), Some(0.5)),
            Some("L - acionar alavanca")
        );
        assert_eq!(
            prompt_interacao(Some(2.01), Some(1.0), Some(0.5)),
            Some("J - coletar no ponto")
        );
        assert_eq!(
            prompt_interacao(None, Some(1.01), Some(1.0)),
            Some("R/F - no a frente")
        );
        assert_eq!(prompt_interacao(None, None, Some(1.01)), None);
        assert_eq!(prompt_interacao(None, None, None), None);
    }

    #[test]
    fn barra_texto_clampa_e_arredonda() {
        assert_eq!(barra_texto(0, 100, 10), "----------");
        assert_eq!(barra_texto(50, 100, 10), "#####-----");
        assert_eq!(barra_texto(100, 100, 10), "##########");
        assert_eq!(barra_texto(150, 100, 4), "####");
        assert_eq!(barra_texto(-5, 100, 4), "----");
        assert_eq!(barra_texto(5, 0, 4), "----");
        assert_eq!(barra_texto(1, 3, 10), "###-------");
        assert_eq!(barra_texto(50, 100, 0), "");
        assert_eq!(barra_texto(i64::MAX, 100, 10), "##########");
        assert_eq!(barra_texto(i64::MAX, i64::MAX, 10), "##########");
    }

    #[test]
    fn linha_sincronia_hud_cobre_os_quatro_estados_sem_contradizer_o_medidor() {
        // Janela aberta: contagem e barra como antes.
        assert_eq!(
            linha_sincronia_hud(75, 0, 2, false, false, 150),
            "Sincronia: ######------ sinais 2/2 · 75 ticks"
        );
        assert_eq!(
            linha_sincronia_hud(75, 0, 5, false, false, 150),
            "Sincronia: ######------ sinais 2/2 · 75 ticks"
        );
        // Entrada escalonada precede qualquer latch: o texto grita FALHOU como o medidor.
        assert_eq!(
            linha_sincronia_hud(0, 42, 0, true, true, 150),
            "Sincronia: FALHOU — entrada escalonada (42 ticks); sinalizar agora atrai gás"
        );
        // Falha já aplicada (latch) precede o sucesso recente.
        assert_eq!(
            linha_sincronia_hud(0, 0, 0, true, true, 150),
            "Sincronia: FALHOU — gás aplicado na entrada escalonada"
        );
        // Sucesso recente espelha o latch verde "2/2" do medidor.
        assert_eq!(
            linha_sincronia_hud(0, 0, 0, true, false, 150),
            "Sincronia: concluida (2/2)"
        );
        // Descanso: nada aberto nem latcheado.
        assert_eq!(
            linha_sincronia_hud(0, 0, 0, false, false, 150),
            "Sincronia: —"
        );
    }

    #[test]
    fn forma_convertido_difere_alem_da_cor_e_rotulo_marca_interrupcao() {
        assert_eq!(escala_sudito_convertido(false), [1.0, 1.0, 1.0]);
        assert_eq!(escala_sudito_convertido(true), [1.3, 0.55, 1.3]);
        assert!((rotacao_no_convertido(false) - 0.0).abs() < f32::EPSILON);
        assert!((rotacao_no_convertido(true) - core::f32::consts::PI).abs() < 1e-6);
        assert_eq!(rotulo_canal_interrompido(true), " · INTERROMPIDA");
        assert_eq!(rotulo_canal_interrompido(false), "");
    }

    #[test]
    fn latch_falha_arma_no_gas_de_remotos_e_nao_na_expiracao_natural() {
        // Gatilho escalonado: soma do gás sobe (aplicou nos escalonados) com a janela fechada.
        assert!(deve_armar_latch_falha(false, false, 10, 180));
        // Same-tick: memória criada e consumida entre duas amostras — nenhum
        // frame viu escalonada=true, mas a soma saltou: arma do mesmo jeito.
        assert!(deve_armar_latch_falha(false, false, 0, 180));
        // Expiração natural da memória: gás só decresce, nunca arma.
        assert!(!deve_armar_latch_falha(false, false, 180, 179));
        // Ainda escalonado ou janela aberta: nada arma neste frame.
        assert!(!deve_armar_latch_falha(false, true, 0, 90));
        assert!(!deve_armar_latch_falha(true, false, 0, 90));
        // Sem salto de gás: nada arma.
        assert!(!deve_armar_latch_falha(false, false, 90, 90));
    }

    #[test]
    fn posicao_minimapa_projeta_e_clampa_nos_limites_do_mundo() {
        assert_eq!(posicao_minimapa((0.0, 0.0)), (50.0, 50.0));
        assert_eq!(posicao_minimapa((-580.0, 310.0)), (3.0, 6.0));
        assert_eq!(posicao_minimapa((580.0, -310.0)), (97.0, 94.0));
        assert_eq!(posicao_minimapa((10_000.0, -10_000.0)), (97.0, 94.0));
    }

    #[test]
    fn destino_carga_normaliza_e_respeita_origem() {
        assert_eq!(
            super::destino_carga_piquete((0.0, 0.0), (1.0, 0.0), 6.0),
            (6.0, 0.0)
        );
        assert_eq!(
            super::destino_carga_piquete((1.0, 2.0), (0.0, -2.0), 6.0),
            (1.0, -4.0)
        );
        assert_eq!(
            super::destino_carga_piquete((1.0, 2.0), (0.0, 0.0), 6.0),
            (1.0, 2.0)
        );
        assert_eq!(
            super::destino_carga_piquete((1.0, 2.0), (f64::NAN, 0.0), 6.0),
            (1.0, 2.0)
        );
    }

    #[test]
    fn rotulo_evento_sinal_cobre_os_tipos_do_sim_e_desconhecidos() {
        assert_eq!(
            rotulo_evento_sinal("gas_lacrimogeneo:123"),
            "Gás lacrimogêneo aplicado"
        );
        assert_eq!(
            rotulo_evento_sinal("expulsao:2:123"),
            "Jogador expulso da sincronia"
        );
        assert_eq!(
            rotulo_evento_sinal("sincronia_iniciada:9"),
            "Sincronia iniciada"
        );
        assert_eq!(rotulo_evento_sinal("ilha_convertida:3"), "Ilha convertida");
        assert_eq!(
            rotulo_evento_sinal("ilha_perdida:3"),
            "Ilha perdida para a Corporação"
        );
        assert_eq!(
            rotulo_evento_sinal("alavanca_reiniciada:7"),
            "Alavanca reiniciada"
        );
        assert_eq!(
            rotulo_evento_sinal("ponto_esgotado:1"),
            "Ponto de coleta esgotado"
        );
        assert_eq!(
            rotulo_evento_sinal("penalidade_topo:1"),
            "Penalidade da Ilha do Topo: guardas dobrados"
        );
        assert_eq!(
            rotulo_evento_sinal("greve_geral:3"),
            "Greve Geral: defesas inoperantes"
        );
        assert_eq!(
            rotulo_evento_sinal("carga_piquete:1"),
            "Carga de Piquete: empurrão em linha"
        );
        assert_eq!(
            rotulo_evento_sinal("ferramentas_agricolas:1:enxada"),
            "Ferramentas Agrícolas: Enxada"
        );
        assert_eq!(
            rotulo_evento_sinal("ferramentas_agricolas:1:familiaridade"),
            "Ferramentas Agrícolas: Familiaridade com o Terreno"
        );
        assert_eq!(
            rotulo_evento_sinal("sabotagem_estrutural:1:1"),
            "Sabotagem Estrutural: canalizando"
        );
        assert_eq!(
            rotulo_evento_sinal("linha_defesa:1:3"),
            "Linha de Defesa erguida"
        );
        assert_eq!(rotulo_evento_sinal("outro:1"), "Evento: outro:1");
    }

    #[test]
    fn rotulo_canalizacao_sabotagem_mostra_progresso_e_clampa() {
        assert_eq!(
            super::rotulo_canalizacao_sabotagem(0),
            format!("Sabotando: 0/{}", insurgencia_sim::TICKS_SABOTAGEM)
        );
        assert_eq!(
            super::rotulo_canalizacao_sabotagem(-5),
            format!("Sabotando: 0/{}", insurgencia_sim::TICKS_SABOTAGEM)
        );
    }

    #[test]
    fn fileira_de_slots_cabe_na_janela_minima() {
        // 640px é o piso de aceite: a fileira compacta precisa caber.
        // Âncora exata do modo compacto (ACR 091: o teste não pode só
        // replicar a fórmula do helper).
        let (slot_compacto, gap_compacto, total_compacto) =
            super::dimensoes_fileira_slots(640.0, super::TOTAL_SLOTS_HUD);
        assert_eq!(
            (slot_compacto, gap_compacto, total_compacto),
            (48.0, 4.0, 792.0)
        );
        assert!(
            total_compacto * 0.78 <= 640.0,
            "fileira compacta {total_compacto} não cabe em 640px"
        );
        // n = 0 não gera gap negativo.
        assert_eq!(super::dimensoes_fileira_slots(640.0, 0).2, 64.0);
        // Sem regressão a 1280px: âncora do modo normal.
        let (slot, gap, total) = super::dimensoes_fileira_slots(1280.0, super::TOTAL_SLOTS_HUD);
        assert_eq!((slot, gap, total), (76.0, 8.0, 1268.0));
    }

    #[test]
    fn nome_postura_agricola_nomeia_as_tres_condicoes() {
        assert_eq!(super::nome_postura_agricola(None), "Ferram.");
        assert_eq!(
            super::nome_postura_agricola(Some(insurgencia_sim::PosturaAgricola::Enxada)),
            "Enxada"
        );
        assert_eq!(
            super::nome_postura_agricola(Some(insurgencia_sim::PosturaAgricola::Familiaridade)),
            "Familiar."
        );
    }

    #[test]
    fn minimapa_esconde_invisivel_mas_revelado_aparece() {
        assert!(super::jogador_visivel_no_minimapa(0, 0));
        assert!(!super::jogador_visivel_no_minimapa(90, 0));
        assert!(super::jogador_visivel_no_minimapa(90, 240));
        assert!(super::jogador_visivel_no_minimapa(0, 240));
    }

    #[test]
    fn fracao_recarga_cheia_quando_pronta_e_vazia_quando_dispara() {
        assert!((fracao_recarga(0, 300) - 1.0).abs() < f32::EPSILON);
        assert!((fracao_recarga(300, 300) - 0.0).abs() < f32::EPSILON);
        assert!((fracao_recarga(150, 300) - 0.5).abs() < 1e-6);
        assert!((fracao_recarga(10, 0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn fator_escala_responsiva_reduz_abaixo_de_900px() {
        assert_eq!(fator_escala_responsiva(1280.0), 1.0);
        assert_eq!(fator_escala_responsiva(900.0), 1.0);
        assert_eq!(fator_escala_responsiva(899.0), 0.78);
        assert_eq!(fator_escala_responsiva(800.0), 0.78);
        assert_eq!(fator_escala_responsiva(360.0), 0.78);
    }

    #[test]
    fn geometria_medidor_preserva_800_e_porcentagens_acima_de_900() {
        let larga = geometria_medidor_sincronia(1280.0);
        assert!((larga.largura_px - 300.0).abs() < 0.6);
        assert!((larga.translacao_x_px + 150.0).abs() < 0.6);
        let novecentos = geometria_medidor_sincronia(900.0);
        assert!((novecentos.largura_px - 300.0).abs() < 0.6);
        assert!((novecentos.translacao_x_px + 150.0).abs() < 0.6);
        // Regressão exata do ciclo 075: caixa física ≈353–587 a 800px.
        let oitocentos = geometria_medidor_sincronia(800.0);
        assert!((oitocentos.largura_px - 300.0).abs() < 0.6);
        assert!((oitocentos.translacao_x_px + 60.0).abs() < 0.6);
    }

    #[test]
    fn geometria_medidor_cabe_no_vao_painel_molduras_ate_640() {
        for largura in [640.0, 720.0, 786.0, 800.0, 899.0] {
            let fator = fator_escala_responsiva(largura);
            let geometria = geometria_medidor_sincronia(largura);
            let esquerda = largura / 2.0 + geometria.translacao_x_px * fator;
            let direita = esquerda + geometria.largura_px * fator;
            // Modelo físico correto (percentual resolve no espaço já escalado):
            // painel compacto com teto de 43%, molduras com teto de 42%.
            let painel_direita = fator * 14.0 + (430.0 * fator).min(0.43 * largura);
            let molduras_esquerda = largura - fator * 14.0 - (238.0 * fator).min(0.42 * largura);
            assert!(
                esquerda >= painel_direita + 6.0 - 0.6,
                "W={largura}: esquerda {esquerda} toca o painel ({painel_direita})"
            );
            assert!(
                direita <= molduras_esquerda - 6.0 + 0.6,
                "W={largura}: direita {direita} toca as molduras ({molduras_esquerda})"
            );
            assert!(geometria.largura_px >= super::LARGURA_MINIMA_MEDIDOR_PX - 0.6);
        }
        // Abaixo do piso declarado, quem vence é a largura mínima (180px).
        let seiscentos = geometria_medidor_sincronia(600.0);
        assert!((seiscentos.largura_px - super::LARGURA_MINIMA_MEDIDOR_PX).abs() < 0.6);

        // Âncoras numéricas independentes (medidas nas capturas do ciclo):
        // 720px → caixa ≈326–517 (painel termina ≈320, molduras em ≈523);
        // 640px → caixa ≈292–437 (painel termina ≈286, molduras em ≈443).
        for (largura, caixa_esperada) in [(720.0, (326.5, 517.4)), (640.0, (292.1, 437.4))] {
            let fator = fator_escala_responsiva(largura);
            let geometria = geometria_medidor_sincronia(largura);
            let esquerda = largura / 2.0 + geometria.translacao_x_px * fator;
            let direita = esquerda + geometria.largura_px * fator;
            assert!(
                (esquerda - caixa_esperada.0).abs() < 1.0,
                "W={largura}: esquerda {esquerda}, esperada {}",
                caixa_esperada.0
            );
            assert!(
                (direita - caixa_esperada.1).abs() < 1.0,
                "W={largura}: direita {direita}, esperada {}",
                caixa_esperada.1
            );
        }
    }

    #[test]
    fn geometria_vertical_preserva_janelas_altas() {
        // Regressões exatas do comportamento atual (075–078).
        let grande = geometria_vertical_janela(1280.0, 720.0);
        assert_eq!(grande.bottom_slots_px, 14.0);
        assert_eq!(grande.altura_minimapa_px, 188.0);
        assert_eq!(grande.teto_altura_painel_percent, 92.0);
        let oitocentos = geometria_vertical_janela(800.0, 600.0);
        assert_eq!(oitocentos.bottom_slots_px, 210.0);
        assert_eq!(oitocentos.altura_minimapa_px, 188.0);
        assert_eq!(oitocentos.teto_altura_painel_percent, 58.0);
        // 900×720 (fator 1): slots NÃO elevam (teto cheio cruzaria a fileira).
        let novecentos = geometria_vertical_janela(900.0, 720.0);
        assert_eq!(novecentos.bottom_slots_px, 14.0);
        assert_eq!(novecentos.altura_minimapa_px, 188.0);
        assert_eq!(novecentos.teto_altura_painel_percent, 92.0);
    }

    #[test]
    fn geometria_vertical_separa_painel_minimapa_e_slots_em_janelas_baixas() {
        for (largura, altura) in [
            (640.0, 480.0),
            (640.0, 540.0),
            (640.0, 599.0),
            (720.0, 480.0),
            (720.0, 540.0),
            (720.0, 599.0),
            (900.0, 480.0),
            (900.0, 540.0),
            (1280.0, 480.0),
            (1280.0, 540.0),
            (1280.0, 599.0),
        ] {
            let fator = fator_escala_responsiva(largura);
            let geometria = geometria_vertical_janela(largura, altura);
            // Caixas físicas em y a partir do topo: minimapa/slots sobem da
            // base; o painel desce do topo (14px) até o seu teto.
            let minimapa_topo = (14.0 + geometria.altura_minimapa_px) * fator;
            let slots_topo = (geometria.bottom_slots_px + super::ALTURA_SLOTS_LAYOUT_PX) * fator;
            let painel_base = 14.0 * fator + geometria.teto_altura_painel_percent / 100.0 * altura;
            let slots_esquerda = (largura
                - super::dimensoes_fileira_slots(largura, super::TOTAL_SLOTS_HUD).2 * fator)
                / 2.0;
            let minimapa_direita = 14.0 * fator + (264.0 * fator).min(0.30 * largura);
            let painel_percentual = if fator < 1.0 {
                super::LARGURA_MAX_PAINEL_COMPACTO_PERCENT
            } else {
                55.0
            };
            let painel_direita =
                14.0 * fator + (430.0 * fator).min(painel_percentual / 100.0 * largura);
            if slots_esquerda < minimapa_direita {
                // Slots elevados: a base da fileira fica acima do topo do minimapa.
                let slots_fundo = geometria.bottom_slots_px * fator;
                assert!(
                    slots_fundo >= minimapa_topo - 0.6,
                    "{largura}x{altura}: slots (base {slots_fundo}) cruzam minimapa {minimapa_topo}"
                );
            }
            if slots_esquerda < painel_direita {
                assert!(
                    painel_base <= altura - slots_topo - 8.0 + 0.6,
                    "{largura}x{altura}: painel (base {painel_base}) cruza slots (topo {})",
                    altura - slots_topo
                );
            }
            assert!(
                painel_base <= altura - minimapa_topo - 8.0 + 0.6,
                "{largura}x{altura}: painel (base {painel_base}) cruza minimapa (topo {})",
                altura - minimapa_topo
            );
        }
        // Âncoras numéricas do desenho.
        let baixa720 = geometria_vertical_janela(720.0, 540.0);
        assert_eq!(baixa720.bottom_slots_px, 154.0);
        assert_eq!(baixa720.altura_minimapa_px, 132.0);
        assert_eq!(baixa720.teto_altura_painel_percent, 58.0);
        let larga540 = geometria_vertical_janela(1280.0, 540.0);
        // 12 slots (ciclo 090): fileira de 1016px cruza o minimapa em 1280px
        // (esquerda 132 < 278) e eleva; teto = (540−22−250)/540 ≈ 49,6%.
        assert_eq!(larga540.bottom_slots_px, 154.0);
        assert!((larga540.teto_altura_painel_percent - 49.6).abs() < 0.6);
        // Com a altura real dos slots (96px), o teto cai abaixo de 58%
        // no piso do aceite e em 900px baixos — sem isso o painel cruza
        // a fileira (medido nas capturas da rodada 1 da ACR).
        // Âncora independente da largura da fileira (12 slots × 76px + 11 gaps + padding).
        assert_eq!(
            super::dimensoes_fileira_slots(1280.0, 13).2,
            13.0 * 76.0 + 12.0 * 8.0 + 16.0
        );
        let baixa640 = geometria_vertical_janela(640.0, 480.0);
        assert!((baixa640.teto_altura_painel_percent - 55.43).abs() < 0.6);
        let novecentos480 = geometria_vertical_janela(900.0, 480.0);
        assert!((novecentos480.teto_altura_painel_percent - 43.3).abs() < 0.6);
    }

    #[test]
    fn marcadores_pnj_decidem_spawn_e_despawn() {
        use std::collections::BTreeSet;
        let presentes: BTreeSet<u64> = [101, 102].into_iter().collect();
        let ativos: BTreeSet<u64> = [102, 103, 104].into_iter().collect();
        let (spawn, remover) = marcadores_pnj_a_sincronizar(&presentes, &ativos);
        assert_eq!(spawn, vec![103, 104]);
        assert_eq!(remover, vec![101]);

        let vazio: BTreeSet<u64> = BTreeSet::new();
        let (spawn, remover) = marcadores_pnj_a_sincronizar(&vazio, &vazio);
        assert!(spawn.is_empty() && remover.is_empty());

        let (spawn, remover) = marcadores_pnj_a_sincronizar(&ativos, &ativos);
        assert!(spawn.is_empty() && remover.is_empty());
    }

    /// Mundo semeado com um bot-líder (peer 4) no Nó 1, em nível dado.
    fn mundo_com_lider(nivel: u8) -> Mundo {
        let mut mundo = Mundo::new();
        semear_espelho_local(&mut mundo);
        mundo.adicionar_jogador(4);
        if let Some(lider) = mundo.jogadores.get_mut(&4) {
            lider.posicao = insurgencia_sim::POSICOES_NOS_LOCAIS[0].1;
            lider.nivel = nivel;
        }
        mundo
    }

    #[test]
    fn comandos_bots_so_age_no_no_com_nivel_e_uma_unica_vez() {
        // Antes do nível 3 e fora do Nó: silêncio.
        assert!(comandos_bots(&mundo_com_lider(2), &[4]).is_empty());
        let mut fora_do_no = mundo_com_lider(3);
        if let Some(lider) = fora_do_no.jogadores.get_mut(&4) {
            lider.posicao = (0.0, 0.0);
        }
        assert!(comandos_bots(&fora_do_no, &[4]).is_empty());
        assert!(comandos_bots(&mundo_com_lider(3), &[999]).is_empty());

        // No Nó, nível 3, sem alvo: exatamente um comando válido.
        let mundo = mundo_com_lider(3);
        let comandos = comandos_bots(&mundo, &[4]);
        assert_eq!(comandos.len(), 1);
        let comando = &comandos[0];
        assert_eq!(comando.peer_id, 4);
        assert_eq!(comando.acao, "propaganda_no");
        assert_eq!(comando.seq, 1);
        assert_eq!(comando.request_id, 1);
        assert_eq!(
            comando.destino,
            Some(insurgencia_sim::POSICOES_NOS_LOCAIS[0].1)
        );
        assert!(ValidacaoComandos::validar(
            &mundo,
            comando.peer_id,
            &comando.acao,
            comando.seq,
            comando.request_id,
            comando.destino,
        )
        .is_ok());

        // Já agiu (`no_alvo` fixado pelo sim): nunca repete.
        let mut ja_ageu = mundo_com_lider(3);
        if let Some(lider) = ja_ageu.jogadores.get_mut(&4) {
            lider.no_alvo = Some(1);
        }
        assert!(comandos_bots(&ja_ageu, &[4]).is_empty());

        // Ordem/duplicata do chamador não mudam a decisão.
        assert_eq!(comandos_bots(&mundo, &[4, 4]).len(), 1);
        let mut dois_lideres = mundo_com_lider(3);
        dois_lideres.adicionar_jogador(5);
        if let Some(lider) = dois_lideres.jogadores.get_mut(&5) {
            lider.posicao = insurgencia_sim::POSICOES_NOS_LOCAIS[1].1;
            lider.nivel = 3;
        }
        let invertidos = comandos_bots(&dois_lideres, &[5, 4]);
        assert_eq!(
            invertidos
                .iter()
                .map(|comando| comando.peer_id)
                .collect::<Vec<_>>(),
            vec![4, 5]
        );

        // Disparo já enfileirado (frame de GUI sem tick): não reemite.
        let mut enfileirado = mundo_com_lider(3);
        enfileirado.agendar_comando(insurgencia_sim::Comando {
            peer_id: 4,
            acao: "propaganda_no".to_owned(),
            seq: 1,
            request_id: 1,
            destino: Some(insurgencia_sim::POSICOES_NOS_LOCAIS[0].1),
        });
        assert!(comandos_bots(&enfileirado, &[4]).is_empty());
    }

    #[test]
    fn patrulha_emite_mover_de_1m_e_respeita_guardas() {
        // Destino puro: passo clampado de 0,9m rumo ao canto do ciclo;
        // já sobre o canto corrente, o destino é o próprio canto.
        let destino = destino_patrulha((1.0, 1.0), 0, 7);
        let passo = (destino.0 - 1.0).hypot(destino.1 - 1.0);
        assert!(passo > 0.8 && passo <= 0.91, "passo {passo}");
        assert_eq!(destino_patrulha((120.0, 90.0), 0, 8), (120.0, 90.0));
        // A troca de fase (300 ticks) muda o canto corrente.
        assert_ne!(
            destino_patrulha((0.0, 0.0), 299, 8),
            destino_patrulha((0.0, 0.0), 300, 8)
        );

        let mut mundo = Mundo::new();
        semear_espelho_local(&mut mundo);
        mundo.adicionar_jogador(7);
        if let Some(bot) = mundo.jogadores.get_mut(&7) {
            bot.posicao = (1.0, 1.0);
        }
        let comandos = comandos_bots(&mundo, &[7]);
        assert_eq!(comandos.len(), 1);
        assert_eq!(comandos[0].acao, "mover");
        assert_eq!(
            comandos[0].destino,
            Some(destino_patrulha((1.0, 1.0), 0, 7))
        );
        assert!(ValidacaoComandos::validar(
            &mundo,
            7,
            "mover",
            comandos[0].seq,
            comandos[0].request_id,
            comandos[0].destino,
        )
        .is_ok());

        // Imobilizado: silêncio.
        let mut imobilizado = Mundo::new();
        imobilizado.adicionar_jogador(7);
        if let Some(bot) = imobilizado.jogadores.get_mut(&7) {
            bot.posicao = (1.0, 1.0);
            bot.imobilizado_ticks = 5;
        }
        assert!(comandos_bots(&imobilizado, &[7]).is_empty());

        // Mover já enfileirado: não duplica.
        let mut enfileirado = Mundo::new();
        enfileirado.adicionar_jogador(7);
        if let Some(bot) = enfileirado.jogadores.get_mut(&7) {
            bot.posicao = (1.0, 1.0);
        }
        enfileirado.agendar_comando(insurgencia_sim::Comando {
            peer_id: 7,
            acao: "mover".to_owned(),
            seq: 1,
            request_id: 1,
            destino: Some((0.0, 1.0)),
        });
        assert!(comandos_bots(&enfileirado, &[7]).is_empty());

        // Qualquer posição válida emite rumo ao canto corrente.
        let mut fora = Mundo::new();
        fora.adicionar_jogador(7);
        if let Some(bot) = fora.jogadores.get_mut(&7) {
            bot.posicao = (0.5, 0.5);
        }
        assert_eq!(comandos_bots(&fora, &[7]).len(), 1);

        // Já sobre o canto corrente: a guarda destino==posição silencia via policy.
        let mut no_canto = Mundo::new();
        no_canto.adicionar_jogador(8);
        if let Some(bot) = no_canto.jogadores.get_mut(&8) {
            bot.posicao = (120.0, 90.0);
        }
        assert!(comandos_bots(&no_canto, &[8]).is_empty());
    }

    #[test]
    fn patrulha_fica_no_quadrado_e_nao_vaza_para_lideres() {
        let mut mundo = Mundo::new();
        semear_espelho_local(&mut mundo);
        for peer_id in 1..=10 {
            mundo.adicionar_jogador(peer_id);
        }
        for (peer_id, posicao) in [
            (7_u64, (1.0, 1.0)),
            (8, (-1.0, 1.0)),
            (9, (1.0, -1.0)),
            (10, (-1.0, -1.0)),
        ] {
            if let Some(bot) = mundo.jogadores.get_mut(&peer_id) {
                bot.posicao = posicao;
            }
        }
        for (indice, &(_, posicao)) in insurgencia_sim::POSICOES_NOS_LOCAIS.iter().enumerate() {
            let lider = u64::try_from(indice + 4).unwrap_or(4);
            if let Some(jogador) = mundo.jogadores.get_mut(&lider) {
                jogador.posicao = posicao;
            }
        }
        let bots: Vec<u64> = (4..=10).collect();
        let inicial = mundo.jogadores.get(&7).map(|j| j.posicao);
        for _ in 0..20 {
            for comando in comandos_bots(&mundo, &bots) {
                assert!(
                    !(4..=6).contains(&comando.peer_id) || comando.acao != "mover",
                    "patrulha vazou para o líder {}",
                    comando.peer_id
                );
                assert!(
                    comando.peer_id < 7 || comando.acao == "mover",
                    "patrulha emitiu {}",
                    comando.acao
                );
                mundo.agendar_comando(comando);
            }
            mundo.avancar_tick();
            for peer_id in 7..=10 {
                let posicao = mundo
                    .jogadores
                    .get(&peer_id)
                    .map_or((999.0, 999.0), |j| j.posicao);
                assert!(
                    posicao.0.abs() <= 120.1 && posicao.1.abs() <= 90.1,
                    "peer {peer_id} fora dos cantos de patrulha: {posicao:?}"
                );
            }
        }
        let final7 = mundo.jogadores.get(&7).map(|j| j.posicao);
        assert_ne!(final7, inicial);
    }

    /// Roda a partida de bots tick-a-tick (1 decisão/tick) até o desfecho.
    fn executar_partida_bots() -> (Option<ResultadoPartida>, String, i64) {
        let mut mundo = Mundo::new();
        semear_espelho_local(&mut mundo);
        for peer_id in 1..=10 {
            mundo.adicionar_jogador(peer_id);
        }
        for (indice, &(_, posicao)) in insurgencia_sim::POSICOES_NOS_LOCAIS.iter().enumerate() {
            let lider = u64::try_from(indice + 4).unwrap_or(4);
            if let Some(jogador) = mundo.jogadores.get_mut(&lider) {
                jogador.posicao = posicao;
            }
        }
        // Idles na mesma grade fixa da GUI (constante única da lib).
        for (peer_id, posicao) in (7..=10).zip(super::POSICOES_BOTS_IDLE) {
            if let Some(jogador) = mundo.jogadores.get_mut(&peer_id) {
                jogador.posicao = posicao;
            }
        }
        let bots: Vec<u64> = (4..=10).collect();
        while mundo.resultado.is_none() && mundo.tick < 4000 {
            for comando in comandos_bots(&mundo, &bots) {
                mundo.agendar_comando(comando);
            }
            mundo.avancar_tick();
        }
        (mundo.resultado, mundo.hash_estado(), mundo.tick)
    }

    #[test]
    fn bots_vencem_a_partida_local_com_hash_reproduzivel() {
        let (resultado, hash, ticks) = executar_partida_bots();
        assert_eq!(resultado, Some(ResultadoPartida::Vitoria));
        assert!(ticks < 4000);
        let (resultado2, hash2, ticks2) = executar_partida_bots();
        assert_eq!(resultado2, Some(ResultadoPartida::Vitoria));
        assert_eq!(hash2, hash);
        assert_eq!(ticks2, ticks);
    }

    #[test]
    fn janela_so_abre_focada_com_primeiro_plano_explicito() {
        use super::{configuracao_janela, ConfiguracaoJanela};
        let sem_foco = ConfiguracaoJanela {
            minimizada: true,
            focada: false,
        };
        assert_eq!(configuracao_janela(&argumentos(&[])), sem_foco);
        assert_eq!(
            configuracao_janela(&argumentos(&["--minimizado"])),
            sem_foco
        );
        assert_eq!(
            configuracao_janela(&argumentos(&["--primeiro-plano", "--minimizado"])),
            sem_foco
        );
        assert_eq!(configuracao_janela(&argumentos(&["--bots"])), sem_foco);
        assert_eq!(
            configuracao_janela(&argumentos(&["--primeiro-plano"])),
            ConfiguracaoJanela {
                minimizada: false,
                focada: true,
            }
        );
    }

    fn argumentos(valores: &[&str]) -> Vec<String> {
        valores.iter().map(|valor| (*valor).to_string()).collect()
    }

    #[test]
    fn sem_captura_na_linha_de_comando() {
        assert_eq!(
            super::parse_captura(&argumentos(&["--minimizado"])),
            Ok(None)
        );
        assert_eq!(super::parse_captura(&[]), Ok(None));
    }

    #[test]
    fn captura_usa_o_quadro_padrao() {
        let pedido = super::parse_captura(&argumentos(&["--captura", "tela.png", "--minimizado"]));
        assert_eq!(
            pedido,
            Ok(Some(super::CapturaQuadro {
                caminho: "tela.png".to_string(),
                quadro: super::QUADRO_CAPTURA_PADRAO,
            }))
        );
    }

    #[test]
    fn captura_aceita_quadro_explicito_em_qualquer_ordem() {
        let esperado = Ok(Some(super::CapturaQuadro {
            caminho: "tela.png".to_string(),
            quadro: 90,
        }));
        assert_eq!(
            super::parse_captura(&argumentos(&[
                "--captura",
                "tela.png",
                "--captura-quadro",
                "90"
            ])),
            esperado
        );
        assert_eq!(
            super::parse_captura(&argumentos(&[
                "--captura-quadro",
                "90",
                "--captura",
                "tela.png"
            ])),
            esperado
        );
    }

    #[test]
    fn captura_multipla_vence_a_ultima() {
        let pedido =
            super::parse_captura(&argumentos(&["--captura", "a.png", "--captura", "b.png"]));
        assert_eq!(
            pedido,
            Ok(Some(super::CapturaQuadro {
                caminho: "b.png".to_string(),
                quadro: super::QUADRO_CAPTURA_PADRAO,
            }))
        );
    }

    #[test]
    fn elite_inicial_marca_exatamente_um_guarda() {
        assert!(super::elite_inicial(1));
        for id in 2..=4 {
            assert!(!super::elite_inicial(id));
        }
        assert!(!super::elite_inicial(99));
        assert_eq!(super::PNJS_ELITE_INICIAIS.len(), 1);
    }

    #[test]
    fn dimensoes_marcador_pnj_destacam_a_elite() {
        let (raio_comum, altura_comum) = super::dimensoes_marcador_pnj(false);
        let (raio_elite, altura_elite) = super::dimensoes_marcador_pnj(true);
        assert!(raio_elite > raio_comum);
        assert!(altura_elite > altura_comum);
    }

    #[test]
    fn guarda_elite_nasce_longe_do_spawn_e_comuns_junto() {
        let (x, y) = super::POSICAO_INICIAL;
        let spawn_m = super::pixels_para_metros((x, y));
        let distancia = |pos: (f64, f64)| (pos.0 - spawn_m.0).hypot(pos.1 - spawn_m.1);
        let mut elites = 0;
        for (id, pos) in super::PNJS_INICIAIS {
            if super::elite_inicial(id) {
                elites += 1;
                assert!(distancia(pos) >= 2.0, "elite deve guardar a Ilha Central");
            } else {
                assert!(distancia(pos) < 0.2, "comum deve ficar junto ao spawn");
            }
        }
        assert_eq!(elites, 1, "exatamente um guarda de boot e elite");
    }

    #[test]
    fn rotulo_objetivo_pnj_nomeia_a_elite() {
        assert_eq!(super::rotulo_objetivo_pnj(true), "PNJ elite");
        assert_eq!(super::rotulo_objetivo_pnj(false), "PNJ");
    }

    #[test]
    fn captura_rejeita_argumentos_invalidos() {
        assert!(super::parse_captura(&argumentos(&["--captura"])).is_err());
        assert!(super::parse_captura(&argumentos(&["--captura", "--minimizado"])).is_err());
        assert!(super::parse_captura(&argumentos(&["--captura", ""])).is_err());
        assert!(
            super::parse_captura(&argumentos(&["--captura", "a.png", "--captura-quadro"])).is_err()
        );
        assert!(super::parse_captura(&argumentos(&[
            "--captura",
            "a.png",
            "--captura-quadro",
            "abc"
        ]))
        .is_err());
        assert!(super::parse_captura(&argumentos(&[
            "--captura",
            "a.png",
            "--captura-quadro",
            "0"
        ]))
        .is_err());
        assert!(super::parse_captura(&argumentos(&["--captura-quadro", "10"])).is_err());
    }

    #[test]
    fn posicao_ponto_coleta_mais_proximo_retorna_none_sem_pontos() {
        let mundo = Mundo::new();
        assert!(super::posicao_ponto_coleta_mais_proximo(&mundo, (0.0, 0.0)).is_none());
    }

    #[test]
    fn posicao_ponto_coleta_mais_proximo_retorna_mais_proximo() {
        let mut mundo = Mundo::new();
        mundo.adicionar_ponto_coleta(2, (10.0, 0.0));
        mundo.adicionar_ponto_coleta(1, (1.0, 0.0));
        let (id, posicao) = super::posicao_ponto_coleta_mais_proximo(&mundo, (0.0, 0.0))
            .expect("deve haver um ponto de coleta");
        assert_eq!(id, 1);
        assert_eq!(posicao, (1.0, 0.0));
    }

    #[test]
    fn atualizado_invalido_escambo_recusa_sem_folego() {
        let mut mundo = Mundo::new();
        mundo.adicionar_jogador(1);
        {
            let jogador = mundo.jogadores.get_mut(&1).expect("jogador");
            jogador.folego = CUSTO_ESCAMBO_FOLEGO - 1;
        }
        mundo.ouro = CUSTO_ESCAMBO_OURO;
        let jogador = mundo.jogadores.get(&1).expect("jogador");
        assert!(super::atualizado_invalido_escambo(jogador, &mundo));
    }

    #[test]
    fn atualizado_invalido_escambo_recusa_sem_ouro() {
        let mut mundo = Mundo::new();
        mundo.adicionar_jogador(1);
        {
            let jogador = mundo.jogadores.get_mut(&1).expect("jogador");
            jogador.folego = CUSTO_ESCAMBO_FOLEGO;
        }
        mundo.ouro = CUSTO_ESCAMBO_OURO - 1;
        let jogador = mundo.jogadores.get(&1).expect("jogador");
        assert!(super::atualizado_invalido_escambo(jogador, &mundo));
    }

    #[test]
    fn atualizado_invalido_escambo_recusa_em_recarga() {
        let mut mundo = Mundo::new();
        mundo.adicionar_jogador(1);
        {
            let jogador = mundo.jogadores.get_mut(&1).expect("jogador");
            jogador.folego = CUSTO_ESCAMBO_FOLEGO;
            jogador.escambo_recarga_ticks = 1;
        }
        mundo.ouro = CUSTO_ESCAMBO_OURO;
        let jogador = mundo.jogadores.get(&1).expect("jogador");
        assert!(super::atualizado_invalido_escambo(jogador, &mundo));
    }

    #[test]
    fn atualizado_invalido_escambo_aceita_com_recursos() {
        let mut mundo = Mundo::new();
        mundo.adicionar_jogador(1);
        {
            let jogador = mundo.jogadores.get_mut(&1).expect("jogador");
            jogador.folego = CUSTO_ESCAMBO_FOLEGO;
        }
        mundo.ouro = CUSTO_ESCAMBO_OURO;
        let jogador = mundo.jogadores.get(&1).expect("jogador");
        assert!(!super::atualizado_invalido_escambo(jogador, &mundo));
    }

    #[test]
    fn atualizado_invalido_monopolio_recusa_nivel_baixo() {
        let mut mundo = Mundo::new();
        mundo.adicionar_jogador(1);
        mundo.adicionar_ponto_coleta(1, (0.0, 0.0));
        {
            let jogador = mundo.jogadores.get_mut(&1).expect("jogador");
            jogador.nivel = 2;
            jogador.folego = CUSTO_MONOPOLIO_FOLEGO;
        }
        mundo.ouro = CUSTO_MONOPOLIO_OURO;
        let jogador = mundo.jogadores.get(&1).expect("jogador");
        assert!(super::atualizado_invalido_monopolio(jogador, &mundo));
    }

    #[test]
    fn atualizado_invalido_monopolio_recusa_sem_ponto_livre() {
        let mut mundo = Mundo::new();
        mundo.adicionar_jogador(1);
        mundo.adicionar_ponto_coleta(1, (0.0, 0.0));
        if let Some(ponto) = mundo.pontos_coleta.get_mut(&1) {
            ponto.monopolio_ticks = 1;
        }
        {
            let jogador = mundo.jogadores.get_mut(&1).expect("jogador");
            jogador.nivel = 3;
            jogador.folego = CUSTO_MONOPOLIO_FOLEGO;
        }
        mundo.ouro = CUSTO_MONOPOLIO_OURO;
        let jogador = mundo.jogadores.get(&1).expect("jogador");
        assert!(super::atualizado_invalido_monopolio(jogador, &mundo));
    }

    #[test]
    fn atualizado_invalido_monopolio_aceita_com_ponto_livre() {
        let mut mundo = Mundo::new();
        mundo.adicionar_jogador(1);
        mundo.adicionar_ponto_coleta(1, (0.0, 0.0));
        {
            let jogador = mundo.jogadores.get_mut(&1).expect("jogador");
            jogador.nivel = 3;
            jogador.folego = CUSTO_MONOPOLIO_FOLEGO;
        }
        mundo.ouro = CUSTO_MONOPOLIO_OURO;
        let jogador = mundo.jogadores.get(&1).expect("jogador");
        assert!(!super::atualizado_invalido_monopolio(jogador, &mundo));
    }
}
