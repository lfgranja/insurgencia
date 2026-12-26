#![forbid(unsafe_code)]
#![deny(clippy::pedantic)]

//! Cliente low-poly jogável: terreno irregular, ilhas em talude e avatar facetado.
//!
//! Toda a geometria é procedural e gerada em tempo de execução, sem texturas; a
//! fonte TrueType da HUD é o único asset externo. As malhas não usam índices
//! compartilhados, de modo que cada triângulo recebe sua própria normal e as
//! facetas ficam visíveis.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::TAU;
use std::path::Path;

use bevy::asset::{AssetPlugin, RenderAssetUsages};
use bevy::math::Rot2;
use bevy::mesh::{
    ConeMeshBuilder, CuboidMeshBuilder, CylinderMeshBuilder, Mesh, PrimitiveTopology,
};
use bevy::prelude::*;
use bevy::render::view::window::screenshot::{save_to_disk, Screenshot, ScreenshotCaptured};
use bevy::text::FontSize;
use bevy::ui::{BorderColor, UiTransform, Val2};
use bevy::window::{PrimaryWindow, WindowLevel, WindowPlugin};
use insurgencia_cliente::{
    aproximar_no, barra_texto, caminho_personagem, comandos_bots, configuracao_janela,
    contar_presentes, deslocar, destino_carga_piquete, destino_movimento_rede,
    deve_armar_latch_falha, dimensoes_fileira_slots, direcao_caridal, drenar_entrada,
    elite_inicial, estado_inicial, fator_escala_responsiva, fracao, fracao_recarga,
    geometria_medidor_sincronia, geometria_vertical_janela, hash_curto, ilha_em,
    jogador_visivel_no_minimapa, linha_sincronia_hud, marcadores_pnj_a_sincronizar,
    metros_para_pixels, modelo_barreira, modelo_ponte, montar_blocos_hud, nome_postura_agricola,
    objetivo_mais_proximo, parse_captura, pixels_para_metros, posicao_minimapa,
    posicao_ponto_coleta_mais_proximo, prompt_interacao, rotacao_no_convertido,
    rotulo_canal_interrompido, rotulo_canalizacao_sabotagem, rotulo_evento_sinal,
    rotulo_objetivo_pnj, CapturaQuadro, ConfiguracaoJanela, EstadoJogador, Geometria3d, Ilha,
    ILHAS, LARGURA_MAX_PAINEL_COMPACTO_PERCENT, LIMITE_X, LIMITE_Y, MODELO_ALAVANCA, MODELO_NO,
    MODELO_PNJ, MODELO_PONTO, MODELO_SUDITO, PNJS_INICIAIS, POSICOES_BOTS_IDLE, TOTAL_SLOTS_HUD,
    VELOCIDADE,
};
use insurgencia_cliente::{atualizado_invalido_escambo, atualizado_invalido_monopolio};
use insurgencia_rede::espectador::EspectadorCompartilhado;
use insurgencia_rede::rede::FilaComandos;
use insurgencia_sim::{
    Comando, Funcao, Mundo, ResultadoPartida, ValidacaoComandos, ALCANCE_ANALISE_MATERIALISTA_M,
    ALCANCE_CARGA_M, ALCANCE_ESCAMBO_M, ALCANCE_ESCUDO_M, ALCANCE_GREVE_M, ALCANCE_LINHA_DEFESA_M,
    ALCANCE_MONOPOLIO_M, ALCANCE_PLANO_M, ALCANCE_RUMORES_M, ALCANCE_SABOTAGEM_M,
    CICLOS_ESTOQUE_PONTO, CUSTO_CARGA, CUSTO_DISCURSO_FOLEGO, CUSTO_FERRAMENTAS_FOLEGO,
    CUSTO_LINHA_DEFESA_FOLEGO, CUSTO_LINHA_DEFESA_MATERIAIS, CUSTO_PLANO_FOLEGO,
    CUSTO_REVOLTA_FOLEGO, CUSTO_REVOLTA_SUPRIMENTOS, CUSTO_SABOTAGEM_FOLEGO,
    CUSTO_SABOTAGEM_MATERIAIS, FOLEGO_MAXIMO, MAX_RECONQUISTAS, NIVEL_MAXIMO, PASSO_SEGUNDOS,
    POSICAO_PONTO_COLETA, POSICOES_NOS_LOCAIS, RECARGA_ANALISE_MATERIALISTA_TICKS,
    RECARGA_ARMADILHA_TICKS, RECARGA_CARGA_TICKS, RECARGA_COLETA_EFICIENTE_TICKS,
    RECARGA_DISCURSO_TICKS, RECARGA_ESCUDO_TICKS, RECARGA_FERRAMENTAS_TICKS, RECARGA_FUGA_TICKS,
    RECARGA_GREVE_TICKS, RECARGA_LINHA_DEFESA_TICKS, RECARGA_PLANO_TICKS, RECARGA_REVOLTA_TICKS,
    RECARGA_RUMORES_TICKS, RECARGA_SABOTAGEM_TICKS, RECARGA_VANDALISMO_TICKS,
    SINALIZADORES_SINCRONIA, TICKS_CICLO_PONTO_COLETA, TICKS_COLETA, TICKS_CONSTRUCAO_BARREIRA,
    TICKS_CONSTRUCAO_PONTE, TICKS_JANELA_SINCRONIA, TICKS_PROPAGANDA, TICKS_PROPAGANDA_NO,
    VIDA_MAXIMA,
};

/// Identificador padrão do jogador local no espelho solo.
const PEER_ID_PADRAO: u64 = 1;

/// Identificador do alvo de treino no espelho da simulação (scaffolding não-canônico).
const PEER_ALVO_TREINO: u64 = 2;

/// Posição fixa do alvo de treino no plano do mapa (scaffolding não-canônico).
const ALVO_TREINO_POSICAO: (f64, f64) = (2.0, 0.0);

/// Peers dos bots locais (opt-in `--bots`): 4,5,6 são os líderes nos Nós; 7..=10 ficam em patrulha determinística.
const BOTS_PEERS: [u64; 7] = [4, 5, 6, 7, 8, 9, 10];

/// Tolerância máxima, em metros, para alinhar o avatar à posição exata de um Nó.
const TOLERANCIA_NO_M: f64 = 1.0;

/// Quantidade de vértices no contorno irregular de cada ilha.
const LADOS_ILHA: u16 = 8;

/// Divisões do terreno nos eixos X e Z.
const COLUNAS_TERRENO: u16 = 16;
const LINHAS_TERRENO: u16 = 10;

/// Altura média do topo das ilhas, onde o avatar apoia os pés.
const ALTURA_ILHA: f32 = 18.0;

/// Raio da base do avatar, em unidades do mundo.
const RAIO_AVATAR: f32 = 16.0;

/// Altura do modelo do avatar em px de tela.
const ALTURA_AVATAR_PX: f32 = 70.0;

/// Altura do modelo do PNJ comum em px de tela.
const ALTURA_PNJ_PX: f32 = 45.0;

/// Altura do modelo do PNJ de elite em px de tela (distingue sem depender só da cor).
const ALTURA_PNJ_ELITE_PX: f32 = 60.0;

/// Altura do modelo do súdito em px de tela.
const ALTURA_SUDITO_PX: f32 = 22.0;

/// Altura do rig humanoide `RI-HUM-01` em metros (bbox dos GLB de `personagens/`).
const ALTURA_MODELO_M: f32 = 1.9;

/// Altura real dos props em metros (bbox dos GLB de `mapas/`).
const ALTURA_MODELO_NO_M: f32 = 2.66;
const ALTURA_MODELO_ALAVANCA_M: f32 = 0.86;
const ALTURA_MODELO_PONTO_M: f32 = 0.74;

/// Altura real e alvo dos modelos de estrutura (bbox de `mapas/`).
/// Ponte: `ponte_pronta` tem Y=1,77; terços/esqueleto têm 1,55 e renderizam
/// proporcionalmente mais baixos com a escala da pronta.
const ALTURA_MODELO_BARRICADA_M: f32 = 2.03;
const ALTURA_MODELO_PONTE_M: f32 = 1.77;
const ALTURA_BARRICADA_PX: f32 = 45.0;
const ALTURA_PONTE_PX: f32 = 20.0;

/// Altura visual alvo dos props em px de tela.
const ALTURA_NO_PX: f32 = 45.0;
const ALTURA_ALAVANCA_PX: f32 = 26.0;
const ALTURA_PONTO_PX: f32 = 18.0;

/// Escala do GLB para a altura desejada em px (modelo em metros, mundo em px).
#[expect(
    clippy::cast_possible_truncation,
    reason = "PIXELS_POR_METRO é 100.0, exato em f32"
)]
fn escala_modelo(altura_px: f32, altura_modelo_m: f32) -> f32 {
    altura_px / (altura_modelo_m * insurgencia_cliente::PIXELS_POR_METRO as f32)
}

/// Escala de props estáticos: 1 unidade do GLB = 1 unidade do mundo = 1 px.
///
/// A cena do prop não passa por skinning, então não há fator oculto: para
/// `altura_px` de altura visual, a escala é `altura_px / altura_modelo`.
fn escala_prop(altura_px: f32, altura_modelo: f32) -> f32 {
    altura_px / altura_modelo
}

/// Tons de verde-oliva usados pelas manchas do terreno.
const CORES_TERRENO: [[f32; 3]; 3] = [[0.29, 0.33, 0.18], [0.36, 0.39, 0.22], [0.24, 0.29, 0.16]];

/// Estado do jogador controlado nesta instância.
#[derive(Resource)]
struct JogadorLocal(EstadoJogador);

/// Espelho autoritativo mantido pela crate de simulação.
#[derive(Resource)]
struct Simulacao(Mundo);

/// Sequências locais usadas nos comandos enviados à simulação.
#[derive(Resource)]
struct ComandoLocal {
    seq: i64,
    request_id: i64,
    /// Destino pendente em pixels, acumulado até o próximo tick da simulação.
    intencao: (f32, f32),
    /// Próximo par a emitir `sinalizar_sincronia`, rotacionado a cada aceite.
    proximo_peer_sinal: u64,
}

/// Tempo acumulado para avançar a simulação em passos fixos.
#[derive(Resource)]
struct AccumuladorTick(f64);

/// Modo de abertura da janela (padrão: minimizada, sem foco).
#[derive(Resource)]
struct ModoJanela(ConfiguracaoJanela);

/// Quando verdadeiro, bots locais determinísticos dirigem os peers extras (opção `--bots`).
#[derive(Resource)]
struct ModoBots(bool);

/// Pedido de captura de tela (`--captura`), quando presente.
#[derive(Resource, Default)]
struct CapturaJanela(Option<CapturaQuadro>);

/// Quadros de tolerância entre o disparo da captura e a gravação do arquivo
/// antes de abortar com erro (a janela pode nunca renderizar, ex.: minimizada).
const LIMITE_ESPERA_CAPTURA: u32 = 600;

/// Endereço do servidor quando o cliente roda conectado (opção `--servidor`).
#[derive(Resource, Default)]
struct ModoRede(Option<std::net::SocketAddr>);

/// Identidade local do peer no espelho: 1 no modo solo; conectado, o `peer_id`
/// atribuído pelo servidor ao link (nunca escolhido pelo payload).
#[derive(Resource, Clone, Copy, Debug, Eq, PartialEq)]
struct PeerLocal(u64);

impl Default for PeerLocal {
    fn default() -> Self {
        Self(PEER_ID_PADRAO)
    }
}

/// Espelho da rede publicado por thread, quando conectado.
#[derive(Resource)]
struct EspectadorRede(EspectadorCompartilhado);

/// Fila de comandos da entrada do jogador, quando conectado.
#[derive(Resource, Default)]
struct FilaJogador(Option<FilaComandos>);

/// Último tick de espelho em que um movimento foi enviado à rede.
#[derive(Resource, Default)]
struct UltimoEnvioMovimento(i64);

/// O espelho já entregou ao menos um tick e assumiu o mundo renderizado.
#[derive(Resource, Default)]
struct RedeAtiva(bool);

/// Marca a entidade raiz do avatar.
#[derive(Component)]
struct Avatar;

/// Marca o marcador estático do alvo de treino.
#[derive(Component)]
struct AlvoTreino;

/// Marca o texto de estado exibido na tela (corpo principal da HUD).
#[derive(Component)]
struct TextoEstado;

/// Raiz (contêiner) do painel principal, com teto de altura e clip do texto filho.
#[derive(Component)]
struct RaizPainelEstado;

/// Marca o texto de debug recolhível (hash/contadores crus), alternável com F1.
#[derive(Component)]
struct TextoDebug;

/// Marca a entidade visual de um PNJ do espelho (id do núcleo).
#[derive(Component)]
struct MarcadorPnj(u64);

/// Marca a entidade visual de um súdito do espelho.
#[derive(Component)]
struct MarcadorSudito(u64);

/// Marca a entidade visual de um Nó de Controle do espelho.
#[derive(Component)]
struct MarcadorNo(u64);

/// Marca a entidade visual de uma alavanca do espelho.
#[derive(Component)]
struct MarcadorAlavanca(u64);

/// Marca a entidade visual do ponto de coleta do espelho.
#[derive(Component)]
struct MarcadorPonto(u64);

/// Caminho do GLB de personagem na raiz do marcador, para tocar a animação idle.
#[derive(Component)]
struct ModeloAnimado(&'static str);

/// Modelo GLB atual de uma estrutura dinâmica (troca quando o estado muda).
#[derive(Component)]
struct EstadoModelo(&'static str);

/// Preenchimento gráfico da barra de vida (painel de recursos).
#[derive(Component)]
struct BarraVidaFill;

/// Preenchimento gráfico da barra de fôlego (painel de recursos).
#[derive(Component)]
struct BarraFolegoFill;

/// Rótulo numérico da vida (painel de recursos).
#[derive(Component)]
struct RotuloVida;

/// Rótulo numérico do fôlego (painel de recursos).
#[derive(Component)]
struct RotuloFolego;

/// Linha de materiais (fundo pisca ao gastar).
#[derive(Component)]
struct LinhaMateriais;

/// Rótulo de materiais (painel de recursos).
#[derive(Component)]
struct RotuloMateriais;

/// Linha de suprimentos (fundo pisca ao gastar).
#[derive(Component)]
struct LinhaSuprimentos;

/// Rótulo de suprimentos (painel de recursos).
#[derive(Component)]
struct RotuloSuprimentos;

/// Texto de presença na ilha (painel de recursos).
#[derive(Component)]
struct RotuloPresenca;

/// Raiz do medidor central de sincronia.
#[derive(Component)]
struct MedidorSincroniaRaiz;

/// Pip do contador de sincronia (índice `0..SINALIZADORES_SINCRONIA`).
#[derive(Component)]
struct PipSincronia(usize);

/// Preenchimento da barra de tempo da janela de sincronia.
#[derive(Component)]
struct BarraSincroniaFill;

/// Rótulo do contador de sincronia.
#[derive(Component)]
struct RotuloSincronia;

/// Raiz do mapa de rotas (tecla M).
#[derive(Component)]
struct PainelMapaRaiz;

/// Nó de ilha no mapa de rotas (id do sim + cor base).
#[derive(Component)]
struct NoMapa(u64, Color);

/// Segmento da borda tracejada de uma ilha não capturada no mapa.
#[derive(Component)]
struct SegmentoBordaMapa(u64);

/// Aresta do mapa de rotas entre duas ilhas (ids do sim).
#[derive(Component)]
struct ArestaMapa(u64, u64);

/// Anel dourado interno do nó da Ilha Central no mapa de rotas.
#[derive(Component)]
struct AnelCentralMapa;

/// Preenchimento da barra de canalização sobre o avatar.
#[derive(Component)]
struct BarraCanalFill;

/// Fundo da barra de canalização sobre o avatar.
#[derive(Component)]
struct BarraCanalFundo;

/// Estado do mapa de rotas (tecla M).
#[derive(Resource)]
struct MapaAberto(bool);

/// Estado do painel de debug recolhível (tecla F1).
#[derive(Resource)]
struct DebugAberto(bool);

/// Estado compartilhado da sincronia entre medidor e texto (latches de sucesso/falha).
#[derive(Resource, Default)]
struct EstadoHudSincronia {
    iniciadas_prev: u64,
    sucesso_expira_tick: i64,
    falha_expira_tick: i64,
    soma_gas_prev: i64,
}

/// Canalização interrompida no frame (rótulo textual além do vermelho).
#[derive(Resource)]
struct CanalInterrompido {
    ativo: bool,
    tipo: u8,
}

/// Cursor de leitura (sem drenar) sobre os eventos já emitidos pelo sim.
#[derive(Resource, Default)]
struct CursorSinais {
    vistos: usize,
    ultimo: String,
    ultimo_tick: i64,
}

/// Ilha do minimapa persistente (índice em `ILHAS`).
#[derive(Component)]
struct IlhaMinimap(usize);

/// Marcador do minimapa persistente (0=self, 1/2=peers, 3=objetivo, 4=ponto, 100+id=nó).
#[derive(Component)]
struct PontoMinimap(u64);

/// Rótulo do feed de eventos recentes.
#[derive(Component)]
struct RotuloFeed;

/// Raiz do feed de eventos (ocultável no modo compacto <900px).
#[derive(Component)]
struct RaizFeed;

/// Raiz da fileira de slots de ação (reposicionável no modo compacto).
#[derive(Component)]
struct RaizSlots;

/// Contêiner de um slot de ação; a largura encolhe no modo compacto
/// para a fileira caber na janela mínima (ciclo 091).
#[derive(Component)]
struct SlotLargura;

/// Raiz do painel do minimapa (altura ajustável em janelas baixas).
#[derive(Component)]
struct RaizMinimapa;

/// Slot de ação do jogador local (índice em `SLOTS_ACAO`).
#[derive(Component)]
struct SlotAcao(u8);

/// Preenchimento da barra de recarga de um slot.
#[derive(Component)]
struct BarraSlotFill;

/// Rótulo textual de um slot (tecla + nome + estado/recarga).
#[derive(Component)]
struct RotuloSlot;

/// Preenchimento de Vida na moldura de um peer do espelho.
#[derive(Component)]
struct BarraVidaMoldura(u64);

/// Preenchimento de Fôlego na moldura de um peer do espelho.
#[derive(Component)]
struct BarraFolegoMoldura(u64);

/// Rótulo numérico de Vida na moldura de um peer.
#[derive(Component)]
struct RotuloVidaMoldura(u64);

/// Rótulo de estado (Fôlego/gás/imobilizado/silêncio) na moldura de um peer.
#[derive(Component)]
struct RotuloStatusMoldura(u64);

/// Rótulo do cabeçalho (`P1 · você (espelho)`) de uma moldura de peer.
#[derive(Component)]
struct RotuloPeerMoldura(u64);

/// Entidades dinâmicas reconciliadas por id contra o espelho a cada frame.
#[derive(Resource, Default)]
struct MarcadoresDinamicos {
    barreiras: BTreeMap<u64, Entity>,
    pontes: BTreeMap<u64, Entity>,
    armadilhas: BTreeMap<u64, Entity>,
    pnjs: BTreeMap<u64, Entity>,
    linhas_defesa: BTreeMap<u64, Entity>,
}

/// Configura a janela primária: foco só quando o modo pede.
fn plugin_janela(janela: ConfiguracaoJanela) -> WindowPlugin {
    WindowPlugin {
        primary_window: Some(Window {
            focused: janela.focada,
            window_level: if janela.focada {
                WindowLevel::Normal
            } else {
                WindowLevel::AlwaysOnBottom
            },
            ..default()
        }),
        ..default()
    }
}

/// Lê a captura dos argumentos ou encerra com código 2.
fn captura_dos_argumentos(args: &[String]) -> Option<CapturaQuadro> {
    match parse_captura(args) {
        Ok(captura) => captura,
        Err(erro) => {
            eprintln!("{erro}");
            std::process::exit(2);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let janela = configuracao_janela(&args);
    let bots = args.iter().any(|arg| arg == "--bots");
    let servidor = argumento_servidor();
    let hash_modulo = argumento_hash_modulo();
    let captura = captura_dos_argumentos(&args);
    let mut app = App::new();
    app.insert_resource(ModoJanela(janela))
        .insert_resource(PeerLocal::default())
        .insert_resource(ModoBots(bots))
        .insert_resource(ModoRede(servidor))
        .insert_resource(CapturaJanela(captura))
        .init_resource::<RedeAtiva>()
        .init_resource::<FilaJogador>()
        .init_resource::<UltimoEnvioMovimento>()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: caminho_assets(),
                    ..default()
                })
                .set(plugin_janela(janela)),
        )
        .add_systems(Startup, configurar)
        .add_systems(
            Update,
            (
                (
                    mover_jogador,
                    solicitar_barreira,
                    solicitar_coleta,
                    solicitar_coleta_ponto,
                    solicitar_coleta_eficiente,
                    solicitar_ponte,
                    solicitar_propaganda,
                    solicitar_ataque,
                    solicitar_vandalismo,
                    solicitar_propaganda_no,
                    solicitar_atacar_no,
                    solicitar_atacar_pnj,
                    solicitar_armadilha,
                    solicitar_sinalizar_alavanca,
                    solicitar_analise_materialista,
                    solicitar_espalhar_rumores,
                    solicitar_escudo,
                    solicitar_sincronia,
                    solicitar_critico,
                    solicitar_fuga,
                )
                    .chain(),
                (
                    responsivo_escala,
                    executar_bots,
                    tocar_idle,
                    avancar_simulacao,
                    sincronizar_sim,
                    sincronizar_avatar,
                    sincronizar_marcadores_estaticos,
                    sincronizar_marcadores_dinamicos,
                    sincronizar_barras_hud,
                    sincronizar_rotulos_hud,
                    sincronizar_medidor_sincronia,
                    alternar_paineis,
                    sincronizar_mapa,
                    sincronizar_canalizacao,
                    sincronizar_minimapa,
                    sincronizar_feed,
                    sincronizar_slots_acao,
                    sincronizar_molduras,
                    atualizar_texto,
                )
                    .chain(),
            )
                .chain(),
        )
        // A tupla encadeada acima atingiu a aridade máxima do Bevy (20);
        // a greve, a carga e as ferramentas rodam como sistemas separados,
        // sem ordem encadeada vs. as demais solicitações (o executor resolve).
        .add_systems(Update, solicitar_greve_geral)
        .add_systems(Update, solicitar_carga_piquete)
        .add_systems(Update, solicitar_ferramentas_agricolas)
        .add_systems(Update, solicitar_sabotagem_estrutural)
        .add_systems(Update, solicitar_linha_defesa)
        .add_systems(Update, fonte_slots_responsiva)
        .add_systems(Update, solicitar_discurso_inspirador)
        .add_systems(Update, solicitar_a_revolta)
        .add_systems(Update, solicitar_plano_mestre)
        .add_systems(Update, solicitar_escambo_materiais)
        .add_systems(Update, solicitar_escambo_suprimentos)
        .add_systems(Update, solicitar_monopolio_local)
        .add_systems(PreUpdate, sincronizar_rede)
        .add_systems(PostUpdate, encaminhar_entrada)
        .add_systems(Update, capturar_quadro);
    if !conectar_servidor(&mut app, servidor, hash_modulo) {
        return;
    }
    app.run();
}

/// Conecta ao servidor autoritativo, quando pedido, e registra o espectador no
/// app; devolve `false` em falha de conexão (quando `main` deve encerrar).
fn conectar_servidor(
    app: &mut App,
    servidor: Option<std::net::SocketAddr>,
    hash_modulo: Option<String>,
) -> bool {
    let Some(endereco) = servidor else {
        return true;
    };
    let fila = FilaComandos::nova();
    match EspectadorCompartilhado::novo_com_fila_hash(endereco, i64::MAX, fila.clone(), hash_modulo)
    {
        Ok(espectador) => {
            app.insert_resource(EspectadorRede(espectador));
            app.insert_resource(FilaJogador(Some(fila)));
            true
        }
        Err(erro) => {
            eprintln!("servidor {endereco}: {erro}");
            false
        }
    }
}

/// Dispara a captura do quadro da janela quando `--captura` foi pedido e
/// encerra o app depois de gravar o arquivo.
///
/// A imagem vem do render target da janela (readback do renderizador), não de
/// uma captura externa do servidor gráfico: funciona sob Wayland/XWayland, onde
/// `import`/`x11grab` só enxergam preto sobre conteúdo Vulkan.
#[expect(
    clippy::needless_pass_by_value,
    reason = "SystemParam Bevy 0.20 exige Res<T> por valor"
)]
fn capturar_quadro(
    mut commands: Commands,
    captura: Res<CapturaJanela>,
    mut quadro: Local<u32>,
    mut saida: MessageWriter<AppExit>,
) {
    let Some(pedido) = &captura.0 else {
        return;
    };
    *quadro = quadro.saturating_add(1);
    if *quadro == pedido.quadro {
        println!("CAPTURA {} quadro={}", pedido.caminho, pedido.quadro);
        let caminho = pedido.caminho.clone();
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(caminho))
            .observe(
                |_: On<ScreenshotCaptured>, mut saida: MessageWriter<AppExit>| {
                    saida.write(AppExit::Success);
                },
            );
    } else if *quadro > pedido.quadro.saturating_add(LIMITE_ESPERA_CAPTURA) {
        eprintln!(
            "CAPTURA FALHOU: sem gravação {} quadros após o alvo {}",
            LIMITE_ESPERA_CAPTURA, pedido.quadro
        );
        saida.write(AppExit::error());
    }
}

/// Caminho absoluto da pasta `assets`, sem depender de `BEVY_ASSET_ROOT`.
///
/// O Bevy 0.20 usa o diretório do executável como base quando não há variável
/// de ambiente, o que aponta para `target/debug` e não encontra a fonte da HUD.
/// Procuramos a pasta ao lado do executável, na raiz do workspace
/// (`target/debug/../..`) e, por fim, no caminho derivado do manifesto da crate
/// cliente em tempo de compilação.
#[must_use]
fn caminho_assets() -> String {
    let raiz_exe = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf));
    let raiz_manifesto = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent);

    [
        raiz_exe.as_deref().map(|raiz| raiz.join("assets")),
        raiz_exe.as_deref().map(|raiz| raiz.join("../../assets")),
        raiz_manifesto.map(|raiz| raiz.join("assets")),
    ]
    .into_iter()
    .flatten()
    .find_map(|caminho| caminho.canonicalize().ok().filter(|real| real.is_dir()))
    .map_or_else(
        || format!("{}/../../assets", env!("CARGO_MANIFEST_DIR")),
        |caminho| caminho.to_string_lossy().into_owned(),
    )
}

/// Monta a câmera 3D inclinada sobre o mapa, apontando para a origem.
#[must_use]
fn transformar_camera() -> Transform {
    let mut transform = Transform::from_xyz(0.0, 760.0, 540.0);
    transform.look_at(Vec3::ZERO, Dir3::NEG_Z);
    transform
}

/// Número determinístico entre zero e um, derivado de índices inteiros.
#[must_use]
fn fator(x: u16, z: u16, sal: u16) -> f32 {
    let valor = f32::from(x) * 12.9898 + f32::from(z) * 78.233 + f32::from(sal) * 37.719;
    (valor.sin() * 43_758.547).fract().abs()
}

/// Malha não indexada: `compute_normals` gera uma normal por triângulo.
#[must_use]
fn malha(posicoes: Vec<[f32; 3]>) -> Mesh {
    let mut resultado = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    resultado.insert_attribute(Mesh::ATTRIBUTE_POSITION, posicoes);
    resultado.compute_normals();
    resultado
}

/// Converte uma malha de primitiva em facetas com normais próprias.
#[must_use]
fn achatar(builder: impl Into<Mesh>) -> Mesh {
    let mut resultado: Mesh = builder.into();
    resultado.duplicate_vertices();
    resultado.compute_normals();
    resultado
}

/// Altura de um vértice do terreno, variando de forma determinística.
#[must_use]
fn altura_terreno(coluna: u16, linha: u16) -> f32 {
    -28.0 + fator(coluna, linha, 3) * 12.0
}

/// Posição de um vértice da malha do terreno no espaço do mundo.
#[must_use]
fn ponto_terreno(coluna: u16, linha: u16) -> [f32; 3] {
    let x = -LIMITE_X + 2.0 * LIMITE_X * f32::from(coluna) / f32::from(COLUNAS_TERRENO);
    let z = -LIMITE_Y + 2.0 * LIMITE_Y * f32::from(linha) / f32::from(LINHAS_TERRENO);
    [x, altura_terreno(coluna, linha), z]
}

/// Distância do centro de uma ilha até a borda da sua forma, num dado ângulo.
#[must_use]
fn borda_ilha(geometria: Geometria3d, angulo: f32) -> f32 {
    let cosseno = angulo.cos().abs().max(0.001);
    let seno = angulo.sin().abs().max(0.001);
    match geometria {
        Geometria3d::Caixa {
            largura,
            profundidade,
        } => (largura / 2.0 / cosseno).min(profundidade / 2.0 / seno),
        Geometria3d::Prisma { raio, .. } => raio / (cosseno + seno),
    }
}

/// Cria o terreno irregular em três manchas de verde-oliva.
fn criar_terreno(
    comandos: &mut Commands,
    malhas: &mut Assets<Mesh>,
    materiais: &mut Assets<StandardMaterial>,
) {
    let mut partes: [Vec<[f32; 3]>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for coluna in 0..COLUNAS_TERRENO {
        for linha in 0..LINHAS_TERRENO {
            let p00 = ponto_terreno(coluna, linha);
            let p01 = ponto_terreno(coluna, linha + 1);
            let p10 = ponto_terreno(coluna + 1, linha);
            let p11 = ponto_terreno(coluna + 1, linha + 1);
            let tom = fator(coluna, linha, 7);
            let indice = if tom < 0.34 {
                0
            } else if tom < 0.67 {
                1
            } else {
                2
            };
            let alvo = &mut partes[indice];
            if fator(coluna, linha, 11) < 0.5 {
                alvo.extend_from_slice(&[p00, p01, p10, p10, p01, p11]);
            } else {
                alvo.extend_from_slice(&[p00, p01, p11, p00, p11, p10]);
            }
        }
    }

    for (posicoes, cor) in partes.iter().zip(CORES_TERRENO.iter()) {
        let [vermelho, verde, azul] = *cor;
        let material = materiais.add(StandardMaterial {
            base_color: Color::srgb(vermelho, verde, azul),
            perceptual_roughness: 1.0,
            ..default()
        });
        comandos.spawn((
            Mesh3d(malhas.add(malha(posicoes.clone()))),
            MeshMaterial3d(material),
            Transform::IDENTITY,
        ));
    }
}

/// Cria uma árvore de tronco pentagonal e copa hexagonal.
fn criar_arvore(
    comandos: &mut Commands,
    malhas: &mut Assets<Mesh>,
    tronco: Handle<StandardMaterial>,
    copa: Handle<StandardMaterial>,
    ponto: [f32; 3],
) {
    let madeira = achatar(CylinderMeshBuilder::new(3.2, 14.0, 5));
    let folhagem = achatar(ConeMeshBuilder::new(11.0, 26.0, 6));
    comandos.spawn((
        Mesh3d(malhas.add(madeira)),
        MeshMaterial3d(tronco),
        Transform::from_xyz(ponto[0], ponto[1] + 7.0, ponto[2]),
    ));
    comandos.spawn((
        Mesh3d(malhas.add(folhagem)),
        MeshMaterial3d(copa),
        Transform::from_xyz(ponto[0], ponto[1] + 27.0, ponto[2]),
    ));
}

/// Cria uma rocha baixa de cinco lados.
fn criar_rocha(
    comandos: &mut Commands,
    malhas: &mut Assets<Mesh>,
    material: Handle<StandardMaterial>,
    ponto: [f32; 3],
    giracao: f32,
) {
    let pedra = achatar(ConeMeshBuilder::new(8.0, 7.0, 5));
    comandos.spawn((
        Mesh3d(malhas.add(pedra)),
        MeshMaterial3d(material),
        Transform::from_xyz(ponto[0], ponto[1] + 3.5, ponto[2])
            .with_rotation(Quat::from_rotation_y(giracao)),
    ));
}

/// Distribui árvores e rochas sobre o topo da ilha a partir dos vértices do contorno.
fn decorar_ilha(
    comandos: &mut Commands,
    malhas: &mut Assets<Mesh>,
    materiais: &mut Assets<StandardMaterial>,
    indice: u16,
    contorno: &[[f32; 3]],
    centro_topo: [f32; 3],
) {
    let tronco = materiais.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.23, 0.13),
        perceptual_roughness: 1.0,
        ..default()
    });
    let copa = materiais.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.32, 0.16),
        perceptual_roughness: 0.9,
        ..default()
    });
    let pedra = materiais.add(StandardMaterial {
        base_color: Color::srgb(0.44, 0.46, 0.47),
        perceptual_roughness: 1.0,
        ..default()
    });

    for ordem in [0_u16, 1, 2] {
        let vertice = match ordem {
            0 => 1_u16,
            1 => 3_u16,
            _ => 6_u16,
        };
        let alvo = contorno[usize::from(vertice)];
        let proximidade = 0.45 + 0.3 * fator(ordem, indice, 23);
        let ponto = [
            centro_topo[0] + (alvo[0] - centro_topo[0]) * proximidade,
            centro_topo[1] + (alvo[1] - centro_topo[1]) * proximidade,
            centro_topo[2] + (alvo[2] - centro_topo[2]) * proximidade,
        ];
        criar_arvore(comandos, malhas, tronco.clone(), copa.clone(), ponto);
    }

    for ordem in [0_u16, 1] {
        let vertice = if ordem == 0 { 0_u16 } else { 5_u16 };
        let alvo = contorno[usize::from(vertice)];
        let proximidade = 0.5 + 0.25 * fator(ordem, indice, 29);
        let ponto = [
            centro_topo[0] + (alvo[0] - centro_topo[0]) * proximidade,
            centro_topo[1] + (alvo[1] - centro_topo[1]) * proximidade,
            centro_topo[2] + (alvo[2] - centro_topo[2]) * proximidade,
        ];
        let giracao = TAU * fator(ordem, indice, 31);
        criar_rocha(comandos, malhas, pedra.clone(), ponto, giracao);
    }
}

/// Cria uma ilha irregular com topo triangulado, bordas em talude e vegetação.
fn criar_ilha(
    comandos: &mut Commands,
    malhas: &mut Assets<Mesh>,
    materiais: &mut Assets<StandardMaterial>,
    ilha: &Ilha,
    indice: u16,
) {
    let geometria = ilha.forma.geometria_3d();
    let (centro_x, centro_y) = ilha.centro;
    let mut contorno_base: Vec<[f32; 3]> = Vec::new();
    let mut contorno_topo: Vec<[f32; 3]> = Vec::new();

    for lado in 0..LADOS_ILHA {
        let angulo = TAU * f32::from(lado) / f32::from(LADOS_ILHA);
        let perturbacao = 0.88 + 0.24 * fator(lado, indice, 5);
        let raio = borda_ilha(geometria, angulo) * perturbacao;
        let deslocamento_x = angulo.cos() * raio;
        let deslocamento_z = -angulo.sin() * raio;
        contorno_base.push([
            centro_x + deslocamento_x,
            -14.0 + fator(lado, indice, 13) * 6.0,
            -centro_y + deslocamento_z,
        ]);
        contorno_topo.push([
            centro_x + deslocamento_x * 0.76,
            ALTURA_ILHA - 3.0 + fator(lado, indice, 17) * 7.0,
            -centro_y + deslocamento_z * 0.76,
        ]);
    }

    let centro_topo = [centro_x, ALTURA_ILHA + 3.0, -centro_y];
    let centro_base = [centro_x, -20.0, -centro_y];
    let mut topo = Vec::new();
    let mut talude = Vec::new();
    for atual in 0..usize::from(LADOS_ILHA) {
        let proximo = (atual + 1) % contorno_topo.len();
        let t0 = contorno_topo[atual];
        let t1 = contorno_topo[proximo];
        let b0 = contorno_base[atual];
        let b1 = contorno_base[proximo];
        topo.extend_from_slice(&[centro_topo, t0, t1]);
        talude.extend_from_slice(&[b0, b1, t1, b0, t1, t0, centro_base, b1, b0]);
    }

    let (vermelho, verde, azul) = ilha.cor;
    let material_topo = materiais.add(StandardMaterial {
        base_color: Color::srgb(vermelho, verde, azul),
        perceptual_roughness: 0.85,
        ..default()
    });
    let material_talude = materiais.add(StandardMaterial {
        base_color: Color::srgb(vermelho * 0.55, verde * 0.55, azul * 0.55),
        perceptual_roughness: 1.0,
        ..default()
    });
    comandos.spawn((
        Mesh3d(malhas.add(malha(topo))),
        MeshMaterial3d(material_topo),
        Transform::IDENTITY,
    ));
    comandos.spawn((
        Mesh3d(malhas.add(malha(talude))),
        MeshMaterial3d(material_talude),
        Transform::IDENTITY,
    ));
    decorar_ilha(
        comandos,
        malhas,
        materiais,
        indice,
        &contorno_topo,
        centro_topo,
    );
}

/// Cria o avatar a partir do modelo GLB da função, mantendo as barras de canalização.
fn criar_avatar(
    comandos: &mut Commands,
    malhas: &mut Assets<Mesh>,
    materiais: &mut Assets<StandardMaterial>,
    fontes: &AssetServer,
    funcao: Funcao,
    posicao: (f32, f32),
) {
    let caminho = caminho_personagem(funcao);
    comandos
        .spawn((
            Transform::from_xyz(posicao.0, ALTURA_ILHA + 3.0, -posicao.1),
            Avatar,
            ModeloAnimado(caminho),
            Visibility::default(),
        ))
        .with_children(|filho| {
            filho.spawn((
                WorldAssetRoot(fontes.load(caminho)),
                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(escala_modelo(
                    ALTURA_AVATAR_PX,
                    ALTURA_MODELO_M,
                ))),
            ));
            let material_fundo = materiais.add(StandardMaterial {
                base_color: Color::srgb(0.12, 0.12, 0.14),
                perceptual_roughness: 0.9,
                ..default()
            });
            filho.spawn((
                Mesh3d(malhas.add(achatar(CylinderMeshBuilder::new(2.6, 46.0, 4)))),
                MeshMaterial3d(material_fundo),
                Transform::from_xyz(0.0, 62.0, 0.0).with_rotation(Quat::from_euler(
                    EulerRot::XYZ,
                    0.0,
                    0.0,
                    std::f32::consts::FRAC_PI_2,
                )),
                BarraCanalFundo,
                Visibility::Hidden,
            ));
            let material_canal = materiais.add(StandardMaterial {
                base_color: Color::srgb(0.35, 0.85, 0.40),
                perceptual_roughness: 0.6,
                ..default()
            });
            filho.spawn((
                Mesh3d(malhas.add(achatar(CylinderMeshBuilder::new(2.0, 44.0, 4)))),
                MeshMaterial3d(material_canal),
                Transform::from_xyz(-23.0, 62.0, 0.8)
                    .with_rotation(Quat::from_euler(
                        EulerRot::XYZ,
                        0.0,
                        0.0,
                        std::f32::consts::FRAC_PI_2,
                    ))
                    .with_scale(Vec3::new(1.0, 0.001, 1.0)),
                BarraCanalFill,
                Visibility::Hidden,
            ));
        });
}

/// Cria o painel de recursos (widgets) no canto inferior esquerdo.
#[expect(
    clippy::too_many_lines,
    reason = "spawn declarativo repetitivo de linhas do painel de recursos"
)]
fn criar_painel_recursos(comandos: &mut Commands, fonte: &Handle<Font>) {
    comandos
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(14.0),
                bottom: px(14.0),
                flex_direction: FlexDirection::Column,
                row_gap: px(4.0),
                padding: UiRect::all(px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.82)),
        ))
        .with_children(|painel| {
            painel.spawn((
                Text::new("Vida".to_owned()),
                TextFont {
                    font: fonte.clone().into(),
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.94, 1.0)),
                RotuloVida,
            ));
            painel
                .spawn((
                    Node {
                        width: px(210.0),
                        height: px(16.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.13, 0.13, 0.16)),
                ))
                .with_children(|trilho| {
                    trilho.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.35, 0.85, 0.40)),
                        BarraVidaFill,
                    ));
                });
            painel.spawn((
                Text::new("Fôlego".to_owned()),
                TextFont {
                    font: fonte.clone().into(),
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.94, 1.0)),
                RotuloFolego,
            ));
            painel
                .spawn((
                    Node {
                        width: px(210.0),
                        height: px(16.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.13, 0.13, 0.16)),
                ))
                .with_children(|trilho| {
                    trilho.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.35, 0.60, 0.95)),
                        BarraFolegoFill,
                    ));
                });
            for (rotulo, cor, marcador_linha) in [
                ("Materiais 0", Color::srgb(0.95, 0.75, 0.20), 0),
                ("Suprimentos 0", Color::srgb(0.30, 0.85, 0.75), 1),
            ] {
                let mut linha = painel.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(6.0),
                        padding: UiRect::all(px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                ));
                if marcador_linha == 0 {
                    linha.insert(LinhaMateriais);
                } else {
                    linha.insert(LinhaSuprimentos);
                }
                linha.with_children(|filho| {
                    filho.spawn((
                        Node {
                            width: px(14.0),
                            height: px(14.0),
                            ..default()
                        },
                        BackgroundColor(cor),
                    ));
                    if marcador_linha == 0 {
                        filho.spawn((
                            Text::new(rotulo.to_owned()),
                            TextFont {
                                font: fonte.clone().into(),
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.92, 0.94, 1.0)),
                            RotuloMateriais,
                        ));
                    } else {
                        filho.spawn((
                            Text::new(rotulo.to_owned()),
                            TextFont {
                                font: fonte.clone().into(),
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.92, 0.94, 1.0)),
                            RotuloSuprimentos,
                        ));
                    }
                });
            }
            painel.spawn((
                Text::new("Ilha: —".to_owned()),
                TextFont {
                    font: fonte.clone().into(),
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.94, 1.0)),
                RotuloPresenca,
            ));
        });
}

/// Cria o medidor central de sincronia (pips + barra + contador), oculto até abrir a janela.
fn criar_medidor_sincronia(comandos: &mut Commands, fonte: &Handle<Font>) {
    comandos
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(14.0),
                left: Val::Percent(50.0),
                width: px(300.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(4.0),
                padding: UiRect::all(px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.85)),
            UiTransform {
                translation: Val2::new(Val::Px(-150.0), Val::Px(0.0)),
                ..default()
            },
            MedidorSincroniaRaiz,
            Visibility::Hidden,
        ))
        .with_children(|medidor| {
            medidor.spawn((
                Text::new(format!("SINCRONIA 0/{SINALIZADORES_SINCRONIA}")),
                TextFont {
                    font: fonte.clone().into(),
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.94, 1.0)),
                RotuloSincronia,
            ));
            medidor
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(6.0),
                    ..default()
                })
                .with_children(|pips| {
                    for indice in 0..SINALIZADORES_SINCRONIA {
                        pips.spawn((
                            Node {
                                width: px(18.0),
                                height: px(18.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.30, 0.30, 0.34)),
                            PipSincronia(indice),
                        ));
                    }
                });
            medidor
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: px(14.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.13, 0.13, 0.16)),
                ))
                .with_children(|trilho| {
                    trilho.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.35, 0.85, 0.40)),
                        BarraSincroniaFill,
                    ));
                });
        });
}

/// Cria o mapa de rotas schematic (tecla M): nós das ilhas e arestas das rotas.
#[expect(
    clippy::too_many_lines,
    reason = "spawn declarativo das arestas e nos do mapa de rotas"
)]
fn criar_mapa_rotas(comandos: &mut Commands, fonte: &Handle<Font>) {
    let percentual = |ilha: &Ilha| {
        (
            (ilha.centro.0 + 580.0) / 1160.0 * 100.0,
            (310.0 - ilha.centro.1) / 620.0 * 100.0,
        )
    };
    comandos
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: px(110.0),
                width: px(560.0),
                height: px(400.0),
                border: UiRect::all(px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.07, 0.10, 0.92)),
            BorderColor::all(Color::srgb(0.70, 0.72, 0.80)),
            UiTransform {
                translation: Val2::new(Val::Px(-280.0), Val::Px(0.0)),
                ..default()
            },
            PainelMapaRaiz,
            Visibility::Hidden,
        ))
        .with_children(|mapa| {
            for (a, b) in [(0_usize, 3_usize), (1, 3), (2, 3), (1, 2)] {
                let (ax, ay) = percentual(&ILHAS[a]);
                let (bx, by) = percentual(&ILHAS[b]);
                let dx = (bx - ax) / 100.0 * 560.0;
                let dy = (by - ay) / 100.0 * 400.0;
                let comprimento = dx.hypot(dy);
                let angulo = dy.atan2(dx);
                mapa.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(f32::midpoint(ax, bx)),
                        top: Val::Percent(f32::midpoint(ay, by)),
                        width: px(comprimento),
                        height: px(4.0),
                        ..default()
                    },
                    UiTransform {
                        translation: Val2::new(Val::Px(-comprimento / 2.0), Val::Px(-2.0)),
                        rotation: Rot2::radians(angulo),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.80, 0.80, 0.85, 0.35)),
                    ArestaMapa(
                        u64::try_from(a).unwrap_or(0) + 1,
                        u64::try_from(b).unwrap_or(0) + 1,
                    ),
                ));
            }
            for (indice, ilha) in ILHAS.iter().enumerate() {
                let (x_pct, y_pct) = percentual(ilha);
                let cor_base = Color::srgb(ilha.cor.0, ilha.cor.1, ilha.cor.2);
                let borda = if indice == 3 { 5.0 } else { 2.0 };
                mapa.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(x_pct),
                        top: Val::Percent(y_pct),
                        width: px(88.0),
                        height: px(88.0),
                        border: UiRect::all(px(borda)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(cor_base),
                    BorderColor::all(if indice == 3 {
                        Color::srgb(0.95, 0.80, 0.25)
                    } else {
                        Color::srgb(0.70, 0.72, 0.80)
                    }),
                    UiTransform {
                        translation: Val2::new(Val::Px(-44.0), Val::Px(-44.0)),
                        ..default()
                    },
                    NoMapa(u64::try_from(indice).unwrap_or(0) + 1, cor_base),
                ))
                .with_children(|no| {
                    no.spawn((
                        Text::new(ilha.nome.to_owned()),
                        TextFont {
                            font: fonte.clone().into(),
                            font_size: FontSize::Px(18.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.10, 0.10, 0.12)),
                    ));
                    let id_ilha = u64::try_from(indice).unwrap_or(0) + 1;
                    for (left, top, width, height) in [
                        (px(6.0), px(0.0), px(76.0), px(4.0)),
                        (px(6.0), px(84.0), px(76.0), px(4.0)),
                        (px(0.0), px(6.0), px(4.0), px(76.0)),
                        (px(84.0), px(6.0), px(4.0), px(76.0)),
                    ] {
                        no.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left,
                                top,
                                width,
                                height,
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.92, 0.94, 1.0, 0.90)),
                            SegmentoBordaMapa(id_ilha),
                            Visibility::Hidden,
                        ));
                    }
                    if indice == 3 {
                        no.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(6.0),
                                right: px(6.0),
                                top: px(6.0),
                                bottom: px(6.0),
                                border: UiRect::all(px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                            BorderColor::all(Color::srgb(0.95, 0.80, 0.25)),
                            AnelCentralMapa,
                        ));
                    }
                });
            }
        });
}

/// Cria todos os widgets da HUD gráfica (recursos, sincronia, mapa).
fn criar_widgets_hud(comandos: &mut Commands, fonte: &Handle<Font>, peer_id: u64) {
    criar_painel_recursos(comandos, fonte);
    criar_medidor_sincronia(comandos, fonte);
    criar_mapa_rotas(comandos, fonte);
    criar_minimapa(comandos, fonte);
    criar_feed_eventos(comandos, fonte);
    criar_slots_acao(comandos, fonte);
    criar_molduras_peers(comandos, fonte, peer_id);
}

/// Painel persistente do minimapa schematic (inferior esquerdo), sempre visível.
fn criar_minimapa(comandos: &mut Commands, fonte: &Handle<Font>) {
    comandos
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(14.0),
                bottom: px(14.0),
                width: px(264.0),
                max_width: Val::Percent(30.0),
                height: px(188.0),
                border: UiRect::all(px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.07, 0.10, 0.92)),
            BorderColor::all(Color::srgb(0.70, 0.72, 0.80)),
            RaizMinimapa,
        ))
        .with_children(|mini| {
            for (indice, ilha) in ILHAS.iter().enumerate() {
                let x_pct = (ilha.centro.0 + 580.0) / 1160.0 * 100.0;
                let y_pct = (310.0 - ilha.centro.1) / 620.0 * 100.0;
                let cor_base = Color::srgb(ilha.cor.0, ilha.cor.1, ilha.cor.2);
                mini.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(x_pct),
                        top: Val::Percent(y_pct),
                        width: px(56.0),
                        height: px(38.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(cor_base),
                    UiTransform {
                        translation: Val2::new(Val::Px(-28.0), Val::Px(-19.0)),
                        ..default()
                    },
                    IlhaMinimap(indice),
                ))
                .with_children(|no| {
                    let abrev: String = ilha.nome.chars().take(2).collect();
                    no.spawn((
                        Text::new(abrev),
                        TextFont {
                            font: fonte.clone().into(),
                            font_size: FontSize::Px(18.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.92, 0.94, 1.0)),
                        BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.72)),
                    ));
                });
            }
            // Marcadores: 0=self, 1/2=peers do espelho, 3=objetivo próximo, 4=ponto,
            // 7..=10=bots locais em patrulha (ocultos sem --bots), 100+id=nós.
            for id in [0_u64, 1, 2, 3, 4, 7, 8, 9, 10, 101, 102, 103] {
                let (tamanho, cor, borda) = match id {
                    0 => (14.0, Color::srgb(0.95, 0.95, 0.95), 3.0),
                    1 => (10.0, Color::srgb(0.35, 0.85, 0.95), 1.0),
                    2 => (10.0, Color::srgb(0.95, 0.35, 0.75), 1.0),
                    3 => (16.0, Color::srgb(0.95, 0.75, 0.20), 2.0),
                    4 => (12.0, Color::srgba(0.0, 0.0, 0.0, 0.0), 3.0),
                    7 => (10.0, Color::srgb(0.95, 0.85, 0.35), 1.0),
                    8 => (10.0, Color::srgb(0.35, 0.95, 0.85), 1.0),
                    9 => (10.0, Color::srgb(0.95, 0.55, 0.35), 1.0),
                    10 => (10.0, Color::srgb(0.65, 0.95, 0.35), 1.0),
                    _ => (10.0, Color::srgb(0.55, 0.35, 0.85), 1.0),
                };
                mini.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(50.0),
                        top: Val::Percent(50.0),
                        width: px(tamanho),
                        height: px(tamanho),
                        border: UiRect::all(px(borda)),
                        ..default()
                    },
                    BackgroundColor(cor),
                    BorderColor::all(Color::srgb(0.10, 0.10, 0.12)),
                    // Nascem ocultos: a sincronização decide a visibilidade
                    // antes do primeiro render (sem --bots, 7–10 somem).
                    Visibility::Hidden,
                    UiTransform {
                        translation: Val2::new(Val::Px(-tamanho / 2.0), Val::Px(-tamanho / 2.0)),
                        rotation: if id == 3 {
                            Rot2::radians(core::f32::consts::FRAC_PI_4)
                        } else {
                            Rot2::default()
                        },
                        ..default()
                    },
                    PontoMinimap(id),
                ));
            }
        });
}

/// Feed transitório dos eventos recentes do sim, sobre o minimapa.
fn criar_feed_eventos(comandos: &mut Commands, fonte: &Handle<Font>) {
    comandos
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                bottom: px(100.0),
                width: px(420.0),
                max_width: Val::Percent(60.0),
                padding: UiRect::all(px(8.0)),
                ..default()
            },
            UiTransform {
                translation: Val2::new(Val::Percent(-50.0), Val::Px(0.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.82)),
            RaizFeed,
        ))
        .with_children(|feed| {
            feed.spawn((
                Text::new("Evento: —".to_owned()),
                TextFont {
                    font: fonte.clone().into(),
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.94, 1.0)),
                RotuloFeed,
            ));
        });
}

/// Ações do jogador local com recarga no sim: (tecla, nome curto).
const SLOTS_ACAO: [(&str, &str); TOTAL_SLOTS_HUD] = [
    ("V", "Escudo"),
    ("Y", "Análise"),
    ("H", "Vandal."),
    ("E", "Armad."),
    ("K", "Col. ef."),
    ("I", "Fuga"),
    ("Z", "Rumores"),
    ("U", "Greve"),
    ("X", "Carga"),
    ("O", "Ferram."),
    ("1", "Sabot."),
    ("2", "Linha"),
    ("3", "Discurso"),
    ("4", "Revolta"),
    ("5", "Plano"),
];

/// Fileira de slots de ação com barra de recarga, centrada na base.
fn criar_slots_acao(comandos: &mut Commands, fonte: &Handle<Font>) {
    comandos
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                bottom: px(14.0),
                max_width: Val::Percent(90.0),
                flex_direction: FlexDirection::Row,
                column_gap: px(dimensoes_fileira_slots(1280.0, TOTAL_SLOTS_HUD).1),
                padding: UiRect::all(px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.82)),
            UiTransform {
                translation: Val2::new(Val::Percent(-50.0), Val::Px(0.0)),
                ..default()
            },
            RaizSlots,
        ))
        .with_children(|fileira| {
            for (indice, (tecla, nome)) in SLOTS_ACAO.iter().enumerate() {
                let idx = u8::try_from(indice).unwrap_or(0);
                fileira
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            width: px(dimensoes_fileira_slots(1280.0, TOTAL_SLOTS_HUD).0),
                            row_gap: px(4.0),
                            ..default()
                        },
                        SlotLargura,
                    ))
                    .with_children(|slot| {
                        slot.spawn((
                            Text::new(format!("{tecla} {nome}")),
                            TextFont {
                                font: fonte.clone().into(),
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.92, 0.94, 1.0)),
                            SlotAcao(idx),
                            RotuloSlot,
                        ));
                        slot.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: px(10.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.13, 0.13, 0.16)),
                        ))
                        .with_children(|trilho| {
                            trilho.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.35, 0.85, 0.40)),
                                SlotAcao(idx),
                                BarraSlotFill,
                            ));
                        });
                    });
            }
        });
}

/// Molduras dos peers do espelho local (rotuladas como espelho/scaffold).
fn criar_molduras_peers(comandos: &mut Commands, fonte: &Handle<Font>, peer_id: u64) {
    let peers: [(u64, &str); 2] = [
        (peer_id, "P1 · você (espelho)"),
        (PEER_ALVO_TREINO, "P2 · alvo (espelho)"),
    ];
    comandos
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(14.0),
                top: px(14.0),
                width: px(238.0),
                max_width: Val::Percent(42.0),
                flex_direction: FlexDirection::Column,
                row_gap: px(8.0),
                padding: UiRect::all(px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.82)),
        ))
        .with_children(|painel| {
            for (peer, nome) in peers {
                painel
                    .spawn((Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(3.0),
                        ..default()
                    },))
                    .with_children(|moldura| {
                        moldura.spawn((
                            Text::new(nome.to_owned()),
                            TextFont {
                                font: fonte.clone().into(),
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.92, 0.94, 1.0)),
                            RotuloPeerMoldura(peer),
                        ));
                        moldura.spawn((
                            Text::new("Vida —".to_owned()),
                            TextFont {
                                font: fonte.clone().into(),
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.92, 0.94, 1.0)),
                            RotuloVidaMoldura(peer),
                        ));
                        for (altura, cor, is_vida) in [
                            (8.0, Color::srgb(0.35, 0.85, 0.40), true),
                            (6.0, Color::srgb(0.35, 0.55, 0.95), false),
                        ] {
                            moldura
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: px(altura),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.13, 0.13, 0.16)),
                                ))
                                .with_children(|trilho| {
                                    if is_vida {
                                        trilho.spawn((
                                            Node {
                                                width: Val::Percent(100.0),
                                                height: Val::Percent(100.0),
                                                ..default()
                                            },
                                            BackgroundColor(cor),
                                            BarraVidaMoldura(peer),
                                        ));
                                    } else {
                                        trilho.spawn((
                                            Node {
                                                width: Val::Percent(100.0),
                                                height: Val::Percent(100.0),
                                                ..default()
                                            },
                                            BackgroundColor(cor),
                                            BarraFolegoMoldura(peer),
                                        ));
                                    }
                                });
                        }
                        moldura.spawn((
                            Text::new("Fôlego — · gás 0".to_owned()),
                            TextFont {
                                font: fonte.clone().into(),
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.92, 0.94, 1.0)),
                            RotuloStatusMoldura(peer),
                        ));
                    });
            }
        });
}

/// Converte a posição (metros) de uma entidade do espelho ao plano 3D dos marcadores.
///
/// Mesma conversão do avatar: metros → pixels via lib, `x` direto e `-y` em Z.
fn posicao_marcador(posicao_m: (f64, f64), altura: f32) -> Transform {
    let (x, y) = metros_para_pixels(posicao_m);
    Transform::from_xyz(x, ALTURA_ILHA + altura, -y)
}

/// Spawna um modelo GLB de personagem no ponto do espelho, com base colorida.
///
/// A raiz carrega o marcador e o `Transform` sincronizado; a cena e a base são
/// filhas, com escala própria para não herdarem a escala do modelo.
#[expect(
    clippy::too_many_arguments,
    reason = "helper interno de spawn com modelo/base/posicao explicitos"
)]
fn spawnear_modelo<M: Component>(
    comandos: &mut Commands,
    malhas: &mut Assets<Mesh>,
    materiais: &mut Assets<StandardMaterial>,
    fontes: &AssetServer,
    marcador: M,
    caminho: &'static str,
    cor: Color,
    posicao_m: (f64, f64),
    altura: f32,
    escala: f32,
) -> Entity {
    let material = materiais.add(StandardMaterial {
        base_color: cor,
        perceptual_roughness: 0.85,
        ..default()
    });
    comandos
        .spawn((
            posicao_marcador(posicao_m, altura),
            marcador,
            ModeloAnimado(caminho),
            // Handle semântico (cor de time/convertido/elite) compartilhado com a
            // base; sem `Mesh3d` na raiz, nada é renderizado por ele.
            MeshMaterial3d(material.clone()),
            Visibility::default(),
        ))
        .with_children(|filho| {
            filho.spawn((
                WorldAssetRoot(fontes.load(caminho)),
                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(escala)),
            ));
            filho.spawn((
                Mesh3d(malhas.add(achatar(CylinderMeshBuilder::new(9.0, 2.0, 8)))),
                MeshMaterial3d(material),
                Transform::from_xyz(0.0, 1.0, 0.0),
            ));
        })
        .id()
}

/// Cria os marcadores estáticos do espelho já semeado (PNJs, súditos, nós, alavancas, ponto).
#[expect(
    clippy::too_many_lines,
    reason = "spawn declarativo repetitivo dos marcadores do mundo"
)]
fn criar_marcadores_estaticos(
    comandos: &mut Commands,
    malhas: &mut Assets<Mesh>,
    materiais: &mut Assets<StandardMaterial>,
    fontes: &AssetServer,
    mundo: &Mundo,
) {
    for pnj in mundo.pnjs.values() {
        let cor = if pnj.elite {
            Color::srgb(0.95, 0.72, 0.16)
        } else {
            Color::srgb(0.80, 0.30, 0.22)
        };
        spawnear_modelo(
            comandos,
            malhas,
            materiais,
            fontes,
            MarcadorPnj(pnj.id),
            MODELO_PNJ,
            cor,
            pnj.posicao,
            12.0,
            escala_modelo(
                if pnj.elite {
                    ALTURA_PNJ_ELITE_PX
                } else {
                    ALTURA_PNJ_PX
                },
                ALTURA_MODELO_M,
            ),
        );
    }
    for sudito in mundo.suditos.values() {
        let cor = if sudito.convertido {
            Color::srgb(0.35, 0.75, 0.40)
        } else {
            Color::srgb(0.85, 0.70, 0.45)
        };
        spawnear_modelo(
            comandos,
            malhas,
            materiais,
            fontes,
            MarcadorSudito(sudito.id),
            MODELO_SUDITO,
            cor,
            sudito.posicao,
            6.0,
            escala_modelo(ALTURA_SUDITO_PX, ALTURA_MODELO_M),
        );
    }
    for no in mundo.nos.values() {
        let cor = if no.convertido {
            Color::srgb(0.95, 0.80, 0.25)
        } else {
            Color::srgb(0.55, 0.35, 0.85)
        };
        spawnear_modelo(
            comandos,
            malhas,
            materiais,
            fontes,
            MarcadorNo(no.id),
            MODELO_NO,
            cor,
            no.posicao,
            14.0,
            escala_prop(ALTURA_NO_PX, ALTURA_MODELO_NO_M),
        );
    }
    for alavanca in mundo.alavancas.values() {
        let material = materiais.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.60, 0.15),
            perceptual_roughness: 0.7,
            ..default()
        });
        comandos
            .spawn((
                posicao_marcador(alavanca.posicao, 0.0),
                MarcadorAlavanca(alavanca.id),
                Visibility::default(),
            ))
            .with_children(|filho| {
                filho.spawn((
                    WorldAssetRoot(fontes.load(MODELO_ALAVANCA)),
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(escala_prop(
                        ALTURA_ALAVANCA_PX,
                        ALTURA_MODELO_ALAVANCA_M,
                    ))),
                ));
                filho.spawn((
                    Mesh3d(malhas.add(achatar(CylinderMeshBuilder::new(9.0, 2.0, 8)))),
                    MeshMaterial3d(material),
                    Transform::from_xyz(0.0, 1.0, 0.0),
                ));
            });
    }
    for ponto in mundo.pontos_coleta.values() {
        spawnear_modelo(
            comandos,
            malhas,
            materiais,
            fontes,
            MarcadorPonto(ponto.id),
            MODELO_PONTO,
            Color::srgb(0.95, 0.75, 0.20),
            ponto.posicao,
            8.0,
            escala_prop(ALTURA_PONTO_PX, ALTURA_MODELO_PONTO_M),
        );
    }
}

/// Cria o marcador cônico do alvo de treino, estático sobre a ilha.
#[expect(
    clippy::cast_possible_truncation,
    reason = "As coordenadas do alvo sao literais exatos e cabem em f32"
)]
fn criar_alvo_treino(
    comandos: &mut Commands,
    malhas: &mut Assets<Mesh>,
    materiais: &mut Assets<StandardMaterial>,
) {
    let material = materiais.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.24, 0.18),
        perceptual_roughness: 0.8,
        ..default()
    });
    let malha = achatar(ConeMeshBuilder::new(RAIO_AVATAR * 0.6, 18.0, 4));
    let (x, y) = ALVO_TREINO_POSICAO;

    comandos
        .spawn((
            Transform::from_xyz(x as f32, ALTURA_ILHA + 3.0, -(y as f32)),
            AlvoTreino,
            Visibility::default(),
        ))
        .with_children(|filho| {
            filho.spawn((
                Mesh3d(malhas.add(malha)),
                MeshMaterial3d(material),
                Transform::from_xyz(0.0, 9.0, 0.0),
            ));
        });
}

/// Insere os recursos de estado inicial da HUD (mapa/debug fechados, sincronia zerada).
fn inserir_estado_hud(comandos: &mut Commands) {
    comandos.insert_resource(MapaAberto(false));
    comandos.insert_resource(DebugAberto(false));
    comandos.insert_resource(EstadoHudSincronia::default());
    comandos.insert_resource(CanalInterrompido {
        ativo: false,
        tipo: 0,
    });
    comandos.insert_resource(CursorSinais::default());
}

#[expect(
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "SystemParam Bevy 0.20 exige Res<T> por valor; startup declarativo: cena + HUD completa"
)]
fn configurar(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materiais: ResMut<Assets<StandardMaterial>>,
    mut janelas: Query<&mut Window, With<PrimaryWindow>>,
    modo: Res<ModoJanela>,
    modo_bots: Res<ModoBots>,
    fontes: Res<AssetServer>,
    peer: Res<PeerLocal>,
) {
    if modo.0.minimizada {
        if let Some(mut janela) = janelas.iter_mut().next() {
            janela.set_minimized(true);
        }
    }
    println!(
        "JANELA minimizada={} focada={}",
        modo.0.minimizada, modo.0.focada
    );

    let fonte: Handle<Font> = fontes.load("fonts/NotoSans-Regular.ttf");

    commands.spawn((
        Camera3d::default(),
        transformar_camera(),
        AmbientLight {
            color: Color::srgb(0.68, 0.74, 0.86),
            brightness: 55.0,
            ..default()
        },
    ));

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.96, 0.86),
            illuminance: 9_500.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-360.0, 820.0, 280.0).looking_at(Vec3::ZERO, Dir3::Y),
    ));

    let jogador = estado_inicial();
    criar_terreno(&mut commands, &mut meshes, &mut materiais);
    for (indice, ilha) in ILHAS.iter().enumerate() {
        let indice_u16 = u16::try_from(indice).unwrap_or(0);
        criar_ilha(&mut commands, &mut meshes, &mut materiais, ilha, indice_u16);
    }
    criar_alvo_treino(&mut commands, &mut meshes, &mut materiais);

    criar_widgets_hud(&mut commands, &fonte, peer.0);
    // Container com teto de altura + overflow hidden: clipa o texto filho
    // (Overflow na própria entidade de texto não clipa os próprios glifos).
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(14.0),
                left: px(14.0),
                width: px(430.0),
                max_width: Val::Percent(55.0),
                max_height: Val::Percent(92.0),
                overflow: Overflow::hidden(),
                padding: UiRect::all(px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.78)),
            RaizPainelEstado,
        ))
        .with_child((
            Text::new("INSURGÊNCIA — low-poly"),
            TextFont {
                font: fonte.clone().into(),
                font_size: FontSize::Px(20.0),
                ..default()
            },
            TextColor(Color::srgb(0.92, 0.94, 1.0)),
            Node {
                width: Val::Percent(100.0),
                ..default()
            },
            TextoEstado,
        ));

    commands.spawn((
        Text::new(String::new()),
        TextFont {
            font: fonte.clone().into(),
            font_size: FontSize::Px(18.0),
            ..default()
        },
        TextColor(Color::srgb(0.92, 0.94, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            top: px(14.0),
            right: px(14.0),
            width: px(340.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.78)),
        Visibility::Hidden,
        TextoDebug,
    ));

    let mut sim = Mundo::new();
    sim.adicionar_jogador(peer.0);
    if let Some(local) = sim.jogadores.get_mut(&peer.0) {
        local.posicao = pixels_para_metros(jogador.posicao);
    }
    sim.adicionar_jogador(PEER_ALVO_TREINO);
    for (id, posicao) in PNJS_INICIAIS {
        if elite_inicial(id) {
            sim.adicionar_pnj_elite(id, posicao);
        } else {
            sim.adicionar_pnj(id, posicao);
        }
    }
    // Semente estática prototípica: ilhas, súditos e nós tornam a vitória observável no cliente.
    insurgencia_sim::semear_espelho_local(&mut sim);
    if modo_bots.0 {
        for &peer_id in &BOTS_PEERS {
            sim.adicionar_jogador(peer_id);
        }
        for (indice, &(_, posicao_no)) in POSICOES_NOS_LOCAIS.iter().enumerate() {
            let lider = u64::try_from(indice)
                .unwrap_or(0)
                .saturating_add(BOTS_PEERS[0]);
            if let Some(jogador) = sim.jogadores.get_mut(&lider) {
                jogador.posicao = posicao_no;
            }
        }
        for (&peer_id, &posicao) in BOTS_PEERS[3..].iter().zip(POSICOES_BOTS_IDLE.iter()) {
            if let Some(jogador) = sim.jogadores.get_mut(&peer_id) {
                jogador.posicao = posicao;
            }
        }
    }
    if let Some(alvo) = sim.jogadores.get_mut(&PEER_ALVO_TREINO) {
        alvo.posicao = ALVO_TREINO_POSICAO;
    }
    let funcao_avatar = sim
        .jogadores
        .get(&peer.0)
        .map_or(Funcao::Guerreiro, |jogador| jogador.funcao);
    criar_avatar(
        &mut commands,
        &mut meshes,
        &mut materiais,
        &fontes,
        funcao_avatar,
        jogador.posicao,
    );
    criar_marcadores_estaticos(&mut commands, &mut meshes, &mut materiais, &fontes, &sim);
    commands.insert_resource(MarcadoresDinamicos::default());
    inserir_estado_hud(&mut commands);
    commands.insert_resource(JogadorLocal(jogador));
    commands.insert_resource(ComandoLocal {
        seq: 0,
        request_id: 0,
        intencao: jogador.posicao,
        proximo_peer_sinal: peer.0,
    });
    commands.insert_resource(Simulacao(sim));
    commands.insert_resource(AccumuladorTick(0.0));
}

/// Lê `WASD` ou as setas e desloca o avatar com passo dependente do tempo.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn mover_jogador(
    teclado: Res<ButtonInput<KeyCode>>,
    tempo: Res<Time>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    fila: Res<FilaJogador>,
    mut ultimo_envio: ResMut<UltimoEnvioMovimento>,
    peer: Res<PeerLocal>,
) {
    if simulacao
        .0
        .jogadores
        .get(&peer.0)
        .is_some_and(|remoto| remoto.imobilizado_ticks > 0)
    {
        return;
    }
    let mut horizontal = 0.0_f32;
    let mut vertical = 0.0_f32;

    if teclado.pressed(KeyCode::KeyW) || teclado.pressed(KeyCode::ArrowUp) {
        vertical += 1.0;
    }
    if teclado.pressed(KeyCode::KeyS) || teclado.pressed(KeyCode::ArrowDown) {
        vertical -= 1.0;
    }
    if teclado.pressed(KeyCode::KeyA) || teclado.pressed(KeyCode::ArrowLeft) {
        horizontal -= 1.0;
    }
    if teclado.pressed(KeyCode::KeyD) || teclado.pressed(KeyCode::ArrowRight) {
        horizontal += 1.0;
    }

    let direcao = Vec2::new(horizontal, vertical);
    if direcao.length_squared() <= f32::EPSILON {
        return;
    }

    if let Some(fila) = fila.0.as_ref() {
        // Conectado: passo curto a cada 6 ticks, com base no espelho
        // autoritativo; validação e seq são do servidor (nada local).
        let tick = simulacao.0.tick;
        if tick % 6 != 0 || tick == ultimo_envio.0 {
            return;
        }
        ultimo_envio.0 = tick;
        let base = simulacao
            .0
            .jogadores
            .get(&peer.0)
            .map_or((0.0, 0.0), |jogador| jogador.posicao);
        if let Some(destino) = destino_movimento_rede(base, (direcao.x, direcao.y), 0.4) {
            let _ = fila.enviar("mover", Some(destino));
        }
        return;
    }
    let passo = direcao.normalize() * VELOCIDADE * tempo.delta_secs();
    let deslocado = deslocar(
        EstadoJogador {
            posicao: local.intencao,
        },
        (passo.x, passo.y),
    );
    let destino_m = pixels_para_metros(deslocado.posicao);
    if ValidacaoComandos::validar(
        &simulacao.0,
        peer.0,
        "mover",
        local.seq + 1,
        local.request_id + 1,
        Some(destino_m),
    )
    .is_err()
    {
        return;
    }
    local.intencao = deslocado.posicao;
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "mover".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino_m),
    });
}

/// Agenda a construção de uma barreira no ponto atual ao pressionar `B`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_barreira(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyB) {
        return;
    }

    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "construir_barreira".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(pixels_para_metros(jogador.0.posicao)),
    });
}

/// Agenda a coleta de materiais no ponto atual ao pressionar `C`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_coleta(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyC) {
        return;
    }

    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "coletar_materiais".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(pixels_para_metros(jogador.0.posicao)),
    });
}

/// Agenda a coleta no ponto da Ilha Inferior ao pressionar `J`.
///
/// O comando só é agendado quando o espelho local aceita `coletar_ponto` no
/// ponto fixo, o que exige presença a até `ALCANCE_PONTO_COLETA_M`. Fora do
/// alcance ou com o ponto em recarga, nenhum comando é enfileirado.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_coleta_ponto(
    teclado: Res<ButtonInput<KeyCode>>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyJ) {
        return;
    }

    if ValidacaoComandos::validar(
        &simulacao.0,
        peer.0,
        "coletar_ponto",
        local.seq + 1,
        local.request_id + 1,
        Some(POSICAO_PONTO_COLETA),
    )
    .is_err()
    {
        return;
    }

    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "coletar_ponto".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(POSICAO_PONTO_COLETA),
    });
}

/// Agenda a coleta eficiente no ponto atual ao pressionar `K`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_coleta_eficiente(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyK) {
        return;
    }

    let destino = pixels_para_metros(jogador.0.posicao);
    if ValidacaoComandos::validar(
        &simulacao.0,
        peer.0,
        "coleta_eficiente",
        local.seq + 1,
        local.request_id + 1,
        Some(destino),
    )
    .is_err()
    {
        return;
    }

    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "coleta_eficiente".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Agenda a construção de uma ponte provisória no ponto atual ao pressionar `P`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_ponte(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyP) {
        return;
    }

    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "construir_ponte".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(pixels_para_metros(jogador.0.posicao)),
    });
}

/// Agenda a propaganda no súdito no ponto atual ao pressionar `G`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_propaganda(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyG) {
        return;
    }

    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "propaganda".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(pixels_para_metros(jogador.0.posicao)),
    });
}

/// Agenda um ataque forte ao alvo de treino ao pressionar `Q`.
///
/// O alvo é scaffolding não-canônico em `ALVO_TREINO_POSICAO`; o núcleo recusa o
/// ataque quando o jogador está fora do alcance de contato de 2 m.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_ataque(
    teclado: Res<ButtonInput<KeyCode>>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyQ) {
        return;
    }

    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "atacar_forte".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(ALVO_TREINO_POSICAO),
    });
}

/// Agenda vandalismo ao alvo de treino ao pressionar `H`.
///
/// Ação de protótipo `[HIPÓTESE]` do Agitador; o alvo é o mesmo scaffolding
/// não-canônico de `ALVO_TREINO_POSICAO`, dentro do alcance de contato de 2 m.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_vandalismo(
    teclado: Res<ButtonInput<KeyCode>>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyH) {
        return;
    }

    if ValidacaoComandos::validar(
        &simulacao.0,
        peer.0,
        "vandalismo",
        local.seq + 1,
        local.request_id + 1,
        Some(ALVO_TREINO_POSICAO),
    )
    .is_err()
    {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "vandalismo".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(ALVO_TREINO_POSICAO),
    });
}

/// Devolve a posição do Nó mais próximo do jogador, com desempate pelo menor `id`.
///
/// A distância euclidiana ao quadrado preserva a ordem da distância e `total_cmp`
/// mantém a comparação determinística sem raiz quadrada. As posições dos Nós são
/// simplificação de protótipo `[HIPÓTESE]` da simulação.
#[must_use]
fn posicao_no_mais_proximo(mundo: &Mundo, jogador: (f64, f64)) -> Option<(f64, f64)> {
    let (x, y) = jogador;
    mundo
        .nos
        .values()
        .min_by(|a, b| {
            let da = (a.posicao.0 - x).mul_add(a.posicao.0 - x, (a.posicao.1 - y).powi(2));
            let db = (b.posicao.0 - x).mul_add(b.posicao.0 - x, (b.posicao.1 - y).powi(2));
            da.total_cmp(&db).then_with(|| a.id.cmp(&b.id))
        })
        .map(|no| no.posicao)
}

/// Agenda Propaganda no Nó mais próximo ao pressionar `R`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_propaganda_no(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyR) {
        return;
    }
    let Some(destino) =
        posicao_no_mais_proximo(&simulacao.0, pixels_para_metros(jogador.0.posicao))
    else {
        return;
    };
    let Some(ancorado) = aproximar_no(
        pixels_para_metros(jogador.0.posicao),
        destino,
        TOLERANCIA_NO_M,
    ) else {
        return;
    };
    local.intencao = metros_para_pixels(ancorado);
    if ValidacaoComandos::validar(
        &simulacao.0,
        peer.0,
        "mover",
        local.seq + 1,
        local.request_id + 1,
        Some(ancorado),
    )
    .is_err()
    {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "mover".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(ancorado),
    });
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "propaganda_no".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Agenda dano no Nó mais próximo ao pressionar `F`; o dano nunca converte o Nó.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_atacar_no(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyF) {
        return;
    }
    let Some(destino) =
        posicao_no_mais_proximo(&simulacao.0, pixels_para_metros(jogador.0.posicao))
    else {
        return;
    };
    let Some(ancorado) = aproximar_no(
        pixels_para_metros(jogador.0.posicao),
        destino,
        TOLERANCIA_NO_M,
    ) else {
        return;
    };
    local.intencao = metros_para_pixels(ancorado);
    if ValidacaoComandos::validar(
        &simulacao.0,
        peer.0,
        "mover",
        local.seq + 1,
        local.request_id + 1,
        Some(ancorado),
    )
    .is_err()
    {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "mover".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(ancorado),
    });
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "atacar_no".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Devolve a posição do PNJ ativo mais próximo, com desempate pelo menor `id`.
///
/// A comparação usa distância ao quadrado e `total_cmp` para permanecer determinística.
#[must_use]
fn posicao_pnj_mais_proximo(mundo: &Mundo, jogador: (f64, f64)) -> Option<(f64, f64)> {
    let (x, y) = jogador;
    mundo
        .pnjs
        .values()
        .filter(|pnj| pnj.ativo)
        .min_by(|a, b| {
            let da = (a.posicao.0 - x).mul_add(a.posicao.0 - x, (a.posicao.1 - y).powi(2));
            let db = (b.posicao.0 - x).mul_add(b.posicao.0 - x, (b.posicao.1 - y).powi(2));
            da.total_cmp(&db).then_with(|| a.id.cmp(&b.id))
        })
        .map(|pnj| pnj.posicao)
}

/// Devolve a posição do PNJ ativo mais próximo dentro do alcance dado.
///
/// A distância ao quadrado preserva a ordem sem raiz e `total_cmp` mantém o
/// desempate determinístico pelo menor `id`.
#[must_use]
fn posicao_pnj_proximo_ate(
    mundo: &Mundo,
    jogador: (f64, f64),
    alcance_m: f64,
) -> Option<(f64, f64)> {
    let (x, y) = jogador;
    let alcance2 = alcance_m.powi(2);
    mundo
        .pnjs
        .values()
        .filter(|pnj| {
            let dx = pnj.posicao.0 - x;
            let dy = pnj.posicao.1 - y;
            pnj.ativo && dx.mul_add(dx, dy * dy) <= alcance2
        })
        .min_by(|a, b| {
            let da = (a.posicao.0 - x).mul_add(a.posicao.0 - x, (a.posicao.1 - y).powi(2));
            let db = (b.posicao.0 - x).mul_add(b.posicao.0 - x, (b.posicao.1 - y).powi(2));
            da.total_cmp(&db).then_with(|| a.id.cmp(&b.id))
        })
        .map(|pnj| pnj.posicao)
}

/// PNJ ativo mais próximo dentro do alcance da Análise Materialista.
#[must_use]
fn posicao_analise_materialista(mundo: &Mundo, jogador: (f64, f64)) -> Option<(f64, f64)> {
    posicao_pnj_proximo_ate(mundo, jogador, ALCANCE_ANALISE_MATERIALISTA_M)
}

/// PNJ ativo mais próximo dentro do alcance de Espalhar Rumores (10 m).
#[must_use]
fn posicao_espalhar_rumores(mundo: &Mundo, jogador: (f64, f64)) -> Option<(f64, f64)> {
    posicao_pnj_proximo_ate(mundo, jogador, ALCANCE_RUMORES_M)
}

/// Agenda `atacar_pnj` no guarda ativo mais próximo ao pressionar `T`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_atacar_pnj(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyT) {
        return;
    }
    let Some(destino) =
        posicao_pnj_mais_proximo(&simulacao.0, pixels_para_metros(jogador.0.posicao))
    else {
        return;
    };
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "atacar_pnj".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Informa se o papel do jogador local é Artesão no espelho autoritativo.
#[must_use]
fn jogador_e_artesao(mundo: &Mundo, peer_id: u64) -> bool {
    mundo
        .jogadores
        .get(&peer_id)
        .is_none_or(|jogador| jogador.funcao == Funcao::Artesao)
}

/// Agenda `armadilha` na própria posição ao pressionar `E` sendo Artesão.
///
/// O núcleo valida nível, alcance, Fôlego, Materiais e recarga; aqui apenas
/// montamos o comando com `seq` e `request_id` monotônicos locais.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_armadilha(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyE) || !jogador_e_artesao(&simulacao.0, peer.0) {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "armadilha".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(pixels_para_metros(jogador.0.posicao)),
    });
}

/// Agenda `sinalizar_alavanca` ao pressionar `L`.
///
/// O comando não leva destino: o núcleo resolve a alavanca mais próxima dentro
/// de 2 m e valida alcance, janela e ordem (GDD:917; GDD §16:1502). A HUD
/// mostra o progresso do desafio semeado em `semear_espelho_local`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_sinalizar_alavanca(
    teclado: Res<ButtonInput<KeyCode>>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyL) {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "sinalizar_alavanca".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: None,
    });
}

/// Agenda `analise_materialista` no PNJ ativo mais próximo ao pressionar `Y`,
/// ou `E` quando o jogador não é Artesão.
///
/// `E` permanece contextual — Artesão arma armadilha — enquanto `Y` força a
/// análise em qualquer papel, inclusive no simulador, onde todos começam como
/// Artesão. Sem alvo dentro de 12 m, nenhum comando é agendado e os contadores
/// locais permanecem intactos; o núcleo valida Fôlego, nível e recarga.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_analise_materialista(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    let contextual =
        teclado.just_pressed(KeyCode::KeyE) && !jogador_e_artesao(&simulacao.0, peer.0);
    if !contextual && !teclado.just_pressed(KeyCode::KeyY) {
        return;
    }
    let Some(destino) =
        posicao_analise_materialista(&simulacao.0, pixels_para_metros(jogador.0.posicao))
    else {
        return;
    };
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "analise_materialista".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Agenda `espalhar_rumores` no PNJ ativo mais próximo ao pressionar `Z`.
///
/// O núcleo valida alcance, Fôlego, nível e recarga; sem PNJ em 10 m, nada
/// é agendado. A tecla `E` permanece ocupada (armadilha/análise contextual).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_espalhar_rumores(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyZ) {
        return;
    }
    let Some(destino) =
        posicao_espalhar_rumores(&simulacao.0, pixels_para_metros(jogador.0.posicao))
    else {
        return;
    };
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "espalhar_rumores".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Agenda `greve_geral` no PNJ ativo mais próximo ao pressionar `U`.
///
/// O núcleo valida alcance, Fôlego, nível, silêncio e recarga; sem PNJ a
/// até 25 m, nada é agendado. A tecla `R` permanece ocupada (propaganda).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_greve_geral(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyU) {
        return;
    }
    let origem = pixels_para_metros(jogador.0.posicao);
    let Some(destino) = posicao_pnj_proximo_ate(&simulacao.0, origem, ALCANCE_GREVE_M) else {
        return;
    };
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "greve_geral".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Agenda a Carga de Piquete na direção de movimento pressionada ao tocar `X`.
///
/// Destino = posição local (m) + direção normalizada × `ALCANCE_CARGA_M`
/// (helper puro na lib). Sem direção pressionada ou sem espelho válido
/// (nível, Fôlego, recarga), nada agenda — o `sim` recusa o restante.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_carga_piquete(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyX) {
        return;
    }
    let Some(atual) = simulacao.0.jogadores.get(&peer.0) else {
        return;
    };
    if atualizado_invalido_carga(atual) {
        return;
    }
    let mut horizontal = 0.0_f64;
    let mut vertical = 0.0_f64;
    if teclado.pressed(KeyCode::KeyW) || teclado.pressed(KeyCode::ArrowUp) {
        vertical += 1.0;
    }
    if teclado.pressed(KeyCode::KeyS) || teclado.pressed(KeyCode::ArrowDown) {
        vertical -= 1.0;
    }
    if teclado.pressed(KeyCode::KeyA) || teclado.pressed(KeyCode::ArrowLeft) {
        horizontal -= 1.0;
    }
    if teclado.pressed(KeyCode::KeyD) || teclado.pressed(KeyCode::ArrowRight) {
        horizontal += 1.0;
    }
    let origem = pixels_para_metros(jogador.0.posicao);
    let destino = destino_carga_piquete(origem, (horizontal, vertical), ALCANCE_CARGA_M);
    if destino == origem {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "carga_piquete".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Indica se o espelho local impede agendar a Carga (nível/Fôlego/recarga/vida).
fn atualizado_invalido_carga(jogador: &insurgencia_sim::Jogador) -> bool {
    jogador.nivel < 3
        || jogador.folego < CUSTO_CARGA
        || jogador.carga_recarga_ticks > 0
        || jogador.vida <= 0
}

/// Solicita a troca de Ferramentas Agrícolas (tecla `O`) no espelho local.
///
/// Sem destino (ação pessoal): o espelho confere nível ≥2, Fôlego ≥10,
/// recarga zerada e vida antes de agendar (`[HIPÓTESE]`/GDD §10.5, ciclo 088).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_ferramentas_agricolas(
    teclado: Res<ButtonInput<KeyCode>>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyO) {
        return;
    }
    let Some(atual) = simulacao.0.jogadores.get(&peer.0) else {
        return;
    };
    if atualizado_invalido_ferramentas(atual) {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "ferramentas_agricolas".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: None,
    });
}

/// Indica se o espelho local impede agendar a troca de ferramentas (nível/Fôlego/recarga/vida).
fn atualizado_invalido_ferramentas(jogador: &insurgencia_sim::Jogador) -> bool {
    jogador.nivel < 2
        || jogador.folego < CUSTO_FERRAMENTAS_FOLEGO
        || jogador.ferramentas_recarga_ticks > 0
        || jogador.vida <= 0
}

/// Solicita a Sabotagem Estrutural (tecla `1`) no Nó mais próximo em alcance.
///
/// `Digit1` é a tecla livre disponível (todas as letras têm sistema; `R` já é
/// Propaganda no Nó). Sem Nó a ≤5 m, o comando não é agendado
/// (`[HIPÓTESE]`/GDD §10.3, ciclo 089).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_sabotagem_estrutural(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::Digit1) {
        return;
    }
    let Some(atual) = simulacao.0.jogadores.get(&peer.0) else {
        return;
    };
    if atualizado_invalido_sabotagem(atual) {
        return;
    }
    let origem = pixels_para_metros(jogador.0.posicao);
    let Some(destino) = posicao_no_mais_proximo(&simulacao.0, origem) else {
        return;
    };
    if (destino.0 - origem.0).hypot(destino.1 - origem.1) > ALCANCE_SABOTAGEM_M {
        return;
    }
    // Nó convertido ou inoperante não é alvo válido (o sim também o recusa).
    let alvo_valido = simulacao
        .0
        .nos
        .values()
        .any(|no| no.posicao == destino && !no.convertido && no.inativo_ticks == 0);
    if !alvo_valido {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "sabotagem_estrutural".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Indica se o espelho local impede agendar a Sabotagem (nível/Fôlego/Materiais/recarga/vida).
fn atualizado_invalido_sabotagem(jogador: &insurgencia_sim::Jogador) -> bool {
    jogador.nivel < 6
        || jogador.folego < CUSTO_SABOTAGEM_FOLEGO
        || jogador.materiais < CUSTO_SABOTAGEM_MATERIAIS
        || jogador.sabotagem_recarga_ticks > 0
        || jogador.vida <= 0
}

/// Solicita a Linha de Defesa (tecla `2`) na direção pressionada.
///
/// Sem destino fixo: o extremo é posição + direção de movimento ×8 m
/// (reusa `destino_carga_piquete`, genérico no alcance). O espelho confere
/// nível ≥6, Fôlego ≥45, Materiais ≥15 e recarga antes de agendar
/// (`[HIPÓTESE]`/GDD §10.6, ciclo 090).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_linha_defesa(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::Digit2) {
        return;
    }
    let Some(atual) = simulacao.0.jogadores.get(&peer.0) else {
        return;
    };
    if atualizado_invalido_linha(atual) {
        return;
    }
    let mut horizontal = 0.0_f64;
    let mut vertical = 0.0_f64;
    if teclado.pressed(KeyCode::KeyW) || teclado.pressed(KeyCode::ArrowUp) {
        vertical += 1.0;
    }
    if teclado.pressed(KeyCode::KeyS) || teclado.pressed(KeyCode::ArrowDown) {
        vertical -= 1.0;
    }
    if teclado.pressed(KeyCode::KeyA) || teclado.pressed(KeyCode::ArrowLeft) {
        horizontal -= 1.0;
    }
    if teclado.pressed(KeyCode::KeyD) || teclado.pressed(KeyCode::ArrowRight) {
        horizontal += 1.0;
    }
    let origem = pixels_para_metros(jogador.0.posicao);
    let destino = destino_carga_piquete(origem, (horizontal, vertical), ALCANCE_LINHA_DEFESA_M);
    if destino == origem {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "linha_defesa".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Indica se o espelho local impede agendar a Linha de Defesa
/// (nível/Fôlego/Materiais/recarga/vida).
fn atualizado_invalido_linha(jogador: &insurgencia_sim::Jogador) -> bool {
    jogador.nivel < 6
        || jogador.folego < CUSTO_LINHA_DEFESA_FOLEGO
        || jogador.materiais < CUSTO_LINHA_DEFESA_MATERIAIS
        || jogador.linha_defesa_recarga_ticks > 0
        || jogador.vida <= 0
}

/// Solicita o Discurso Inspirador (tecla `3`) no espelho local.
///
/// Ação pessoal sem destino: confere nível ≥1, Fôlego ≥25, recarga zerada e
/// vida antes de agendar (`[HIPÓTESE]`/GDD §10.2, ciclo 092).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_discurso_inspirador(
    teclado: Res<ButtonInput<KeyCode>>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::Digit3) {
        return;
    }
    let Some(atual) = simulacao.0.jogadores.get(&peer.0) else {
        return;
    };
    if atualizado_invalido_discurso(atual) {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "discurso_inspirador".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: None,
    });
}

/// Indica se o espelho local impede agendar o Discurso (nível/Fôlego/recarga/vida).
fn atualizado_invalido_discurso(jogador: &insurgencia_sim::Jogador) -> bool {
    jogador.nivel < 1
        || jogador.folego < CUSTO_DISCURSO_FOLEGO
        || jogador.discurso_recarga_ticks > 0
        || jogador.vida <= 0
}

/// Solicita A Revolta (tecla `4`) no espelho local.
///
/// Ação pessoal sem destino: confere nível ≥6, Fôlego ≥45, Suprimentos ≥20,
/// recarga zerada e vida antes de agendar (`[HIPÓTESE]`/GDD §10.5, ciclo 093).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_a_revolta(
    teclado: Res<ButtonInput<KeyCode>>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::Digit4) {
        return;
    }
    let Some(atual) = simulacao.0.jogadores.get(&peer.0) else {
        return;
    };
    if atualizado_invalido_revolta(atual) {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "a_revolta".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: None,
    });
}

/// Indica se o espelho local impede agendar A Revolta
/// (nível/Fôlego/Suprimentos/recarga/vida).
fn atualizado_invalido_revolta(jogador: &insurgencia_sim::Jogador) -> bool {
    jogador.nivel < 6
        || jogador.folego < CUSTO_REVOLTA_FOLEGO
        || jogador.suprimentos < CUSTO_REVOLTA_SUPRIMENTOS
        || jogador.revolta_recarga_ticks > 0
        || jogador.vida <= 0
}

/// Solicita o Plano Mestre (tecla `5`) no Nó mais próximo.
///
/// Destino obrigatório: o Nó mais próximo é proposto e o `sim` recusa além de
/// 25 m. O espelho confere nível ≥6, Fôlego ≥40, recarga e vida antes de
/// agendar (`[HIPÓTESE]`/GDD §10.2, ciclo 094).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_plano_mestre(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::Digit5) {
        return;
    }
    let Some(atual) = simulacao.0.jogadores.get(&peer.0) else {
        return;
    };
    if atualizado_invalido_plano(atual) {
        return;
    }
    let origem = pixels_para_metros(jogador.0.posicao);
    let Some(destino) = posicao_no_mais_proximo(&simulacao.0, origem) else {
        return;
    };
    if (destino.0 - origem.0).hypot(destino.1 - origem.1) > ALCANCE_PLANO_M {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "plano_mestre".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Indica se o espelho local impede agendar o Plano Mestre
/// (nível/Fôlego/recarga/vida).
fn atualizado_invalido_plano(jogador: &insurgencia_sim::Jogador) -> bool {
    jogador.nivel < 6
        || jogador.folego < CUSTO_PLANO_FOLEGO
        || jogador.plano_recarga_ticks > 0
        || jogador.vida <= 0
}

/// Solicita o escambo de materiais (tecla `6`) no ponto de coleta mais próximo.
///
/// Converte 20 Ouro do time em 15 Materiais; exige Fôlego ≥ 10, Ouro ≥ 20,
/// recarga de escambo zerada e ponto de coleta a ≤ 3 m
/// (`[HIPÓTESE]`/GDD §10.7, ciclo 096).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_escambo_materiais(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
) {
    if !teclado.just_pressed(KeyCode::Digit6) {
        return;
    }
    let Some(atual) = simulacao.0.jogadores.get(&PEER_ID_PADRAO) else {
        return;
    };
    if atualizado_invalido_escambo(atual, &simulacao.0) {
        return;
    }
    let origem = pixels_para_metros(jogador.0.posicao);
    let Some((_id, destino)) = posicao_ponto_coleta_mais_proximo(&simulacao.0, origem) else {
        return;
    };
    if (destino.0 - origem.0).hypot(destino.1 - origem.1) > ALCANCE_ESCAMBO_M {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: PEER_ID_PADRAO,
        acao: "escambo_materiais".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Solicita o escambo de suprimentos (tecla `7`) no ponto de coleta mais próximo.
///
/// Converte 20 Ouro do time em 15 Suprimentos; exige Fôlego ≥ 10, Ouro ≥ 20,
/// recarga de escambo zerada e ponto de coleta a ≤ 3 m
/// (`[HIPÓTESE]`/GDD §10.7, ciclo 096).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_escambo_suprimentos(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
) {
    if !teclado.just_pressed(KeyCode::Digit7) {
        return;
    }
    let Some(atual) = simulacao.0.jogadores.get(&PEER_ID_PADRAO) else {
        return;
    };
    if atualizado_invalido_escambo(atual, &simulacao.0) {
        return;
    }
    let origem = pixels_para_metros(jogador.0.posicao);
    let Some((_id, destino)) = posicao_ponto_coleta_mais_proximo(&simulacao.0, origem) else {
        return;
    };
    if (destino.0 - origem.0).hypot(destino.1 - origem.1) > ALCANCE_ESCAMBO_M {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: PEER_ID_PADRAO,
        acao: "escambo_suprimentos".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Solicita o monopólio local (tecla `8`) no ponto de coleta mais próximo livre.
///
/// Compra o ponto por 8 s, restringindo a coleta ao comprador e rendendo 5
/// Ouro/s ao tempo; exige nível ≥ 3, Fôlego ≥ 30, Ouro ≥ 30, recarga zerada e
/// ponto a ≤ 10 m (`[HIPÓTESE]`/GDD §10.7, ciclo 097).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_monopolio_local(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
) {
    if !teclado.just_pressed(KeyCode::Digit8) {
        return;
    }
    let Some(atual) = simulacao.0.jogadores.get(&PEER_ID_PADRAO) else {
        return;
    };
    if atualizado_invalido_monopolio(atual, &simulacao.0) {
        return;
    }
    let origem = pixels_para_metros(jogador.0.posicao);
    let Some((_id, destino)) = posicao_ponto_coleta_mais_proximo(&simulacao.0, origem) else {
        return;
    };
    if (destino.0 - origem.0).hypot(destino.1 - origem.1) > ALCANCE_MONOPOLIO_M {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: PEER_ID_PADRAO,
        acao: "monopolio_local".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Escolhe o alvo do Escudo de Milícia no espelho autoritativo.
///
/// Prefere o aliado ativo (`vida > 0`) mais próximo a `ALCANCE_ESCUDO_M`, com
/// desempate pelo menor `peer_id`. Sem aliado elegível, protege a si mesmo;
/// sem o próprio jogador ativo no espelho, não há alvo. A comparação usa
/// distância ao quadrado e `total_cmp` para permanecer determinística.
#[must_use]
fn destino_escudo(mundo: &Mundo, posicao_m: (f64, f64), peer_id: u64) -> Option<(f64, f64)> {
    let origem = mundo.jogadores.get(&peer_id)?;
    if origem.vida <= 0 {
        return None;
    }
    let (x, y) = posicao_m;
    let alcance2 = ALCANCE_ESCUDO_M.powi(2);
    let aliado = mundo
        .jogadores
        .iter()
        .filter(|(&outro, jogador)| {
            if outro == peer_id || jogador.vida <= 0 {
                return false;
            }
            let dx = jogador.posicao.0 - x;
            let dy = jogador.posicao.1 - y;
            dx.mul_add(dx, dy * dy) <= alcance2
        })
        .min_by(|a, b| {
            let (id_a, aliado_a) = *a;
            let (id_b, aliado_b) = *b;
            let da = (aliado_a.posicao.0 - x)
                .mul_add(aliado_a.posicao.0 - x, (aliado_a.posicao.1 - y).powi(2));
            let db = (aliado_b.posicao.0 - x)
                .mul_add(aliado_b.posicao.0 - x, (aliado_b.posicao.1 - y).powi(2));
            da.total_cmp(&db).then_with(|| id_a.cmp(id_b))
        })
        .map(|(_, jogador)| jogador.posicao);
    Some(aliado.unwrap_or(posicao_m))
}

/// Agenda o Escudo de Milícia no aliado ativo mais próximo ao pressionar `V`.
///
/// Sem aliado em alcance, o destino é a própria posição; sem nenhum jogador
/// elegível, nenhum comando é agendado e os contadores locais não avançam.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_escudo(
    teclado: Res<ButtonInput<KeyCode>>,
    jogador: Res<JogadorLocal>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyV) {
        return;
    }
    let Some(destino) = destino_escudo(&simulacao.0, pixels_para_metros(jogador.0.posicao), peer.0)
    else {
        return;
    };
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "escudo".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: Some(destino),
    });
}

/// Agenda `sinalizar_sincronia` ao pressionar `Espaço`, sem destino.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_sincronia(
    teclado: Res<ButtonInput<KeyCode>>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    modo_rede: Res<ModoRede>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::Space) {
        return;
    }
    // Conectado, cada cliente só pode sinalizar como o próprio peer do link;
    // no solo, o rodízio de scaffold simula os 2 sinalizadores.
    let alvo = alvo_sincronia(modo_rede.0.is_some(), peer.0, local.proximo_peer_sinal);
    if ValidacaoComandos::validar(
        &simulacao.0,
        alvo,
        "sinalizar_sincronia",
        local.seq + 1,
        local.request_id + 1,
        None,
    )
    .is_err()
    {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    if modo_rede.0.is_none() {
        local.proximo_peer_sinal = if alvo == PEER_ID_PADRAO {
            PEER_ALVO_TREINO
        } else {
            PEER_ID_PADRAO
        };
    }
    simulacao.0.agendar_comando(Comando {
        peer_id: alvo,
        acao: "sinalizar_sincronia".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: None,
    });
}

/// Agenda `intentar_critico_ilha_meio` ao pressionar `N`, sem destino.
///
/// Valida no espelho local antes de agendar; em recusa, os monotônicos do
/// comando local não avançam (mesmo contrato de `solicitar_sincronia`).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_critico(
    teclado: Res<ButtonInput<KeyCode>>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyN) {
        return;
    }
    if ValidacaoComandos::validar(
        &simulacao.0,
        peer.0,
        "intentar_critico_ilha_meio",
        local.seq + 1,
        local.request_id + 1,
        None,
    )
    .is_err()
    {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "intentar_critico_ilha_meio".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: None,
    });
}

/// Agenda `fuga_pelas_sombras` ao pressionar `I`, sem destino.
///
/// Valida no espelho local antes de agendar; em recusa, os monotônicos do
/// comando local não avançam (mesmo contrato de `solicitar_critico`).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn solicitar_fuga(
    teclado: Res<ButtonInput<KeyCode>>,
    mut local: ResMut<ComandoLocal>,
    mut simulacao: ResMut<Simulacao>,
    peer: Res<PeerLocal>,
) {
    if !teclado.just_pressed(KeyCode::KeyI) {
        return;
    }
    if ValidacaoComandos::validar(
        &simulacao.0,
        peer.0,
        "fuga_pelas_sombras",
        local.seq + 1,
        local.request_id + 1,
        None,
    )
    .is_err()
    {
        return;
    }
    local.seq += 1;
    local.request_id += 1;
    simulacao.0.agendar_comando(Comando {
        peer_id: peer.0,
        acao: "fuga_pelas_sombras".to_owned(),
        seq: local.seq,
        request_id: local.request_id,
        destino: None,
    });
}

/// Sincroniza os marcadores estáticos (posicao; PNJ ativo some; cor de convertido).
#[expect(
    clippy::needless_pass_by_value,
    clippy::type_complexity,
    reason = "ParamSet das cinco consultas de marcadores; dividir o sistema perderia a atomicidade do frame"
)]
fn sincronizar_marcadores_estaticos(
    simulacao: Res<Simulacao>,
    mut materiais: ResMut<Assets<StandardMaterial>>,
    mut consultas: ParamSet<(
        Query<(&MarcadorPnj, &mut Transform, &mut Visibility)>,
        Query<(
            &MarcadorSudito,
            &mut Transform,
            &MeshMaterial3d<StandardMaterial>,
            &mut Visibility,
        )>,
        Query<(
            &MarcadorNo,
            &mut Transform,
            &MeshMaterial3d<StandardMaterial>,
            &mut Visibility,
        )>,
        Query<(&MarcadorAlavanca, &mut Transform, &mut Visibility)>,
        Query<(&MarcadorPonto, &mut Transform, &mut Visibility)>,
    )>,
) {
    for (marcador, mut transform, mut visibilidade) in &mut consultas.p0() {
        if let Some(pnj) = simulacao.0.pnjs.get(&marcador.0) {
            *transform = posicao_marcador(pnj.posicao, 12.0);
            *visibilidade = if pnj.ativo {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }
    for (marcador, mut transform, material, mut visibilidade) in &mut consultas.p1() {
        if let Some(sudito) = simulacao.0.suditos.get(&marcador.0) {
            *visibilidade = Visibility::Visible;
            *transform = posicao_marcador(sudito.posicao, 6.0);
            // Sinal de convertido só na cor: a escala não uniforme distorceria
            // a cena skinned filha (a base herda a cor pelo mesmo handle).
            let alvo = if sudito.convertido {
                Color::srgb(0.35, 0.75, 0.40)
            } else {
                Color::srgb(0.85, 0.70, 0.45)
            };
            if let Some(mut handle) = materiais.get_mut(&material.0) {
                if handle.base_color != alvo {
                    handle.base_color = alvo;
                }
            }
        } else {
            *visibilidade = Visibility::Hidden;
        }
    }
    for (marcador, mut transform, material, mut visibilidade) in &mut consultas.p2() {
        if let Some(no) = simulacao.0.nos.get(&marcador.0) {
            *visibilidade = Visibility::Visible;
            *transform = posicao_marcador(no.posicao, 14.0);
            transform.rotation = Quat::from_rotation_x(rotacao_no_convertido(no.convertido));
            let alvo = if no.convertido {
                Color::srgb(0.95, 0.80, 0.25)
            } else {
                Color::srgb(0.55, 0.35, 0.85)
            };
            if let Some(mut handle) = materiais.get_mut(&material.0) {
                if handle.base_color != alvo {
                    handle.base_color = alvo;
                }
            }
        } else {
            *visibilidade = Visibility::Hidden;
        }
    }
    for (marcador, mut transform, mut visibilidade) in &mut consultas.p3() {
        if let Some(alavanca) = simulacao.0.alavancas.get(&marcador.0) {
            *visibilidade = Visibility::Visible;
            *transform = posicao_marcador(alavanca.posicao, 0.0);
        } else {
            *visibilidade = Visibility::Hidden;
        }
    }
    for (marcador, mut transform, mut visibilidade) in &mut consultas.p4() {
        if let Some(ponto) = simulacao.0.pontos_coleta.get(&marcador.0) {
            *visibilidade = Visibility::Visible;
            *transform = posicao_marcador(ponto.posicao, 8.0);
        } else {
            *visibilidade = Visibility::Hidden;
        }
    }
}

/// Reconcilia os marcadores dinâmicos (barreiras, pontes, armadilhas) com o espelho.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
#[expect(
    clippy::too_many_lines,
    reason = "reconciliacao mecanica dos tres tipos dinamicos (spawn/despawn/atualiza)"
)]
fn sincronizar_marcadores_dinamicos(
    simulacao: Res<Simulacao>,
    mut comandos: Commands,
    mut malhas: ResMut<Assets<Mesh>>,
    mut materiais: ResMut<Assets<StandardMaterial>>,
    fontes: Res<AssetServer>,
    mut dinamicos: ResMut<MarcadoresDinamicos>,
    estados: Query<&EstadoModelo>,
) {
    for (&id, barreira) in &simulacao.0.barreiras {
        let modelo = modelo_barreira(barreira.pv);
        if let Some(&entidade) = dinamicos.barreiras.get(&id) {
            if estados.get(entidade).is_ok_and(|estado| estado.0 != modelo) {
                // Estado mudou: despawna e deixa o caminho vacante recriar.
                comandos.entity(entidade).despawn();
                dinamicos.barreiras.remove(&id);
            } else {
                comandos
                    .entity(entidade)
                    .insert(posicao_marcador(barreira.posicao, 11.0));
            }
        }
        if let Entry::Vacant(vaga) = dinamicos.barreiras.entry(id) {
            let entidade = spawnear_modelo(
                &mut comandos,
                &mut malhas,
                &mut materiais,
                &fontes,
                EstadoModelo(modelo),
                modelo,
                Color::srgb(0.45, 0.55, 0.70),
                barreira.posicao,
                11.0,
                escala_prop(ALTURA_BARRICADA_PX, ALTURA_MODELO_BARRICADA_M),
            );
            vaga.insert(entidade);
        }
    }
    let removidas: Vec<u64> = dinamicos
        .barreiras
        .keys()
        .filter(|id| !simulacao.0.barreiras.contains_key(*id))
        .copied()
        .collect();
    for id in removidas {
        if let Some(entidade) = dinamicos.barreiras.remove(&id) {
            comandos.entity(entidade).despawn();
        }
    }
    for (&id, ponte) in &simulacao.0.pontes {
        let modelo = modelo_ponte(ponte.pv);
        if let Some(&entidade) = dinamicos.pontes.get(&id) {
            if estados.get(entidade).is_ok_and(|estado| estado.0 != modelo) {
                comandos.entity(entidade).despawn();
                dinamicos.pontes.remove(&id);
            } else {
                comandos
                    .entity(entidade)
                    .insert(posicao_marcador(ponte.posicao, 6.0));
            }
        }
        if let Entry::Vacant(vaga) = dinamicos.pontes.entry(id) {
            let entidade = spawnear_modelo(
                &mut comandos,
                &mut malhas,
                &mut materiais,
                &fontes,
                EstadoModelo(modelo),
                modelo,
                Color::srgb(0.55, 0.40, 0.25),
                ponte.posicao,
                6.0,
                escala_prop(ALTURA_PONTE_PX, ALTURA_MODELO_PONTE_M),
            );
            vaga.insert(entidade);
        }
    }
    let removidas: Vec<u64> = dinamicos
        .pontes
        .keys()
        .filter(|id| !simulacao.0.pontes.contains_key(*id))
        .copied()
        .collect();
    for id in removidas {
        if let Some(entidade) = dinamicos.pontes.remove(&id) {
            comandos.entity(entidade).despawn();
        }
    }
    for (&id, linha) in &simulacao.0.linhas_defesa {
        let meio = (
            f64::midpoint(linha.inicio.0, linha.fim.0),
            f64::midpoint(linha.inicio.1, linha.fim.1),
        );
        let comprimento = (linha.fim.0 - linha.inicio.0).hypot(linha.fim.1 - linha.inicio.1);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Comprimento e angulo viram f32 de transformacao; precisao de tela basta"
        )]
        let (comprimento_f32, angulo) = (
            comprimento as f32 * 100.0,
            (linha.fim.1 - linha.inicio.1).atan2(linha.fim.0 - linha.inicio.0) as f32,
        );
        let mut transform = posicao_marcador(meio, 9.0);
        transform.rotation = Quat::from_rotation_y(angulo);
        transform.scale = Vec3::new(comprimento_f32.max(1.0), 1.0, 1.0);
        if let Some(&entidade) = dinamicos.linhas_defesa.get(&id) {
            comandos.entity(entidade).insert(transform);
        }
        if let Entry::Vacant(vaga) = dinamicos.linhas_defesa.entry(id) {
            let material = materiais.add(StandardMaterial {
                base_color: Color::srgb(0.85, 0.75, 0.30),
                perceptual_roughness: 0.8,
                ..default()
            });
            let entidade = comandos
                .spawn((
                    transform,
                    // Cubo unitário; comprimento/espessura vêm do Transform (scale).
                    Mesh3d(malhas.add(achatar(CuboidMeshBuilder::default()))),
                    MeshMaterial3d(material),
                    Visibility::default(),
                ))
                .id();
            vaga.insert(entidade);
        }
    }
    let removidas: Vec<u64> = dinamicos
        .linhas_defesa
        .keys()
        .filter(|id| !simulacao.0.linhas_defesa.contains_key(*id))
        .copied()
        .collect();
    for id in removidas {
        if let Some(entidade) = dinamicos.linhas_defesa.remove(&id) {
            comandos.entity(entidade).despawn();
        }
    }
    for (&id, armadilha) in &simulacao.0.armadilhas {
        if let Some(&entidade) = dinamicos.armadilhas.get(&id) {
            comandos
                .entity(entidade)
                .insert(posicao_marcador(armadilha.posicao, 4.0));
        }
        if let Entry::Vacant(vaga) = dinamicos.armadilhas.entry(id) {
            let material = materiais.add(StandardMaterial {
                base_color: Color::srgb(0.30, 0.30, 0.32),
                perceptual_roughness: 0.9,
                ..default()
            });
            let entidade = comandos
                .spawn((
                    posicao_marcador(armadilha.posicao, 4.0),
                    Mesh3d(malhas.add(achatar(ConeMeshBuilder::new(10.0, 10.0, 4)))),
                    MeshMaterial3d(material),
                    Visibility::default(),
                ))
                .id();
            vaga.insert(entidade);
        }
    }
    let removidas: Vec<u64> = dinamicos
        .armadilhas
        .keys()
        .filter(|id| !simulacao.0.armadilhas.contains_key(*id))
        .copied()
        .collect();
    for id in removidas {
        if let Some(entidade) = dinamicos.armadilhas.remove(&id) {
            comandos.entity(entidade).despawn();
        }
    }
    // PNJs dinâmicos (fora do conjunto de boot): malha presente ⟺ ativo no
    // espelho. O posicionamento/visibilidade por frame é do sync estático
    // (`MarcadorPnj`); aqui só se decide existência, pela decisão pura da lib.
    // Invariante: `PNJS_INICIAIS` espelha a seed de boot do `sim` — se um id
    // entrar para a seed, sai do filtro dinâmico (senão duplicaria a malha).
    let presentes: BTreeSet<u64> = dinamicos.pnjs.keys().copied().collect();
    let ativos_dinamicos: BTreeSet<u64> = simulacao
        .0
        .pnjs
        .values()
        .filter(|pnj| {
            pnj.ativo
                && !PNJS_INICIAIS
                    .iter()
                    .any(|&(id_inicial, _)| id_inicial == pnj.id)
        })
        .map(|pnj| pnj.id)
        .collect();
    let (a_spawn, a_remover) = marcadores_pnj_a_sincronizar(&presentes, &ativos_dinamicos);
    for id in a_spawn {
        if let Some(pnj) = simulacao.0.pnjs.get(&id) {
            let entidade = spawnear_modelo(
                &mut comandos,
                &mut malhas,
                &mut materiais,
                &fontes,
                MarcadorPnj(id),
                MODELO_PNJ,
                Color::srgb(0.80, 0.30, 0.22),
                pnj.posicao,
                12.0,
                escala_modelo(ALTURA_PNJ_PX, ALTURA_MODELO_M),
            );
            dinamicos.pnjs.insert(id, entidade);
        }
    }
    for id in a_remover {
        if let Some(entidade) = dinamicos.pnjs.remove(&id) {
            comandos.entity(entidade).despawn();
        }
    }
}

/// Estado local do flash de gasto dos recursos (detecta queda de estoque).
#[derive(Default)]
struct EstadoRecursos {
    mat_prev: i64,
    sup_prev: i64,
    flash_mat: u32,
    flash_sup: u32,
    iniciado: bool,
    posicoes: Vec<(f32, f32)>,
}

/// Sincroniza as barras gráficas de vida/fôlego e seus rótulos numéricos.
#[expect(
    clippy::needless_pass_by_value,
    clippy::type_complexity,
    reason = "ParamSet das consultas disjuntas do painel; acesso sequencial por frame"
)]
fn sincronizar_barras_hud(
    simulacao: Res<Simulacao>,
    mut consultas: ParamSet<(
        Query<&mut Node, With<BarraVidaFill>>,
        Query<&mut Node, With<BarraFolegoFill>>,
        Query<&mut Text, With<RotuloVida>>,
        Query<&mut Text, With<RotuloFolego>>,
    )>,
    peer: Res<PeerLocal>,
) {
    let remoto = simulacao.0.jogadores.get(&peer.0);
    let vida = remoto.map_or(0, |j| j.vida);
    let folego = remoto.map_or(0, |j| j.folego);
    for mut node in &mut consultas.p0() {
        node.width = Val::Percent(fracao(vida, VIDA_MAXIMA) * 100.0);
    }
    for mut node in &mut consultas.p1() {
        node.width = Val::Percent(fracao(folego, FOLEGO_MAXIMO) * 100.0);
    }
    for mut texto in &mut consultas.p2() {
        let novo = format!("Vida {vida}/{VIDA_MAXIMA}");
        if **texto != novo {
            (**texto).clone_from(&novo);
        }
    }
    for mut texto in &mut consultas.p3() {
        let novo = format!("Fôlego {folego}/{FOLEGO_MAXIMO}");
        if **texto != novo {
            (**texto).clone_from(&novo);
        }
    }
}

/// Sincroniza rótulos de recursos/presença e o flash de gasto (âmbar ao baixar estoque).
#[expect(
    clippy::needless_pass_by_value,
    clippy::type_complexity,
    reason = "ParamSet das consultas disjuntas do painel; acesso sequencial por frame"
)]
fn sincronizar_rotulos_hud(
    simulacao: Res<Simulacao>,
    jogador: Res<JogadorLocal>,
    modo_rede: Res<ModoRede>,
    mut consultas: ParamSet<(
        Query<&mut Text, With<RotuloMateriais>>,
        Query<&mut Text, With<RotuloSuprimentos>>,
        Query<&mut Text, With<RotuloPresenca>>,
        Query<&mut BackgroundColor, With<LinhaMateriais>>,
        Query<&mut BackgroundColor, With<LinhaSuprimentos>>,
    )>,
    mut estado: Local<EstadoRecursos>,
    peer: Res<PeerLocal>,
) {
    let remoto = simulacao.0.jogadores.get(&peer.0);
    let materiais = remoto.map_or(0, |j| j.materiais);
    let suprimentos = remoto.map_or(0, |j| j.suprimentos);
    for mut texto in &mut consultas.p0() {
        let novo = format!("Materiais {materiais}");
        if **texto != novo {
            (**texto).clone_from(&novo);
        }
    }
    for mut texto in &mut consultas.p1() {
        let novo = format!("Suprimentos {suprimentos}");
        if **texto != novo {
            (**texto).clone_from(&novo);
        }
    }
    if !estado.iniciado {
        estado.mat_prev = materiais;
        estado.sup_prev = suprimentos;
        estado.iniciado = true;
    }
    if materiais < estado.mat_prev {
        estado.flash_mat = 15;
    }
    if suprimentos < estado.sup_prev {
        estado.flash_sup = 15;
    }
    estado.mat_prev = materiais;
    estado.sup_prev = suprimentos;
    let cor_mat = if estado.flash_mat > 0 {
        Color::srgba(0.85, 0.65, 0.20, 0.55)
    } else {
        Color::srgba(0.0, 0.0, 0.0, 0.0)
    };
    let cor_sup = if estado.flash_sup > 0 {
        Color::srgba(0.85, 0.65, 0.20, 0.55)
    } else {
        Color::srgba(0.0, 0.0, 0.0, 0.0)
    };
    for mut fundo in &mut consultas.p3() {
        fundo.0 = cor_mat;
    }
    for mut fundo in &mut consultas.p4() {
        fundo.0 = cor_sup;
    }
    estado.flash_mat = estado.flash_mat.saturating_sub(1);
    estado.flash_sup = estado.flash_sup.saturating_sub(1);
    estado.posicoes.clear();
    estado.posicoes.extend(
        simulacao
            .0
            .jogadores
            .iter()
            .filter(|(&peer_id, _)| conta_peer_na_presenca(peer_id, modo_rede.0.is_some()))
            .map(|(_, j)| metros_para_pixels(j.posicao)),
    );
    let posicoes = &estado.posicoes;
    let texto_presenca = ilha_em(jogador.0.posicao).map_or_else(
        || "Ilha: —".to_owned(),
        |ilha| {
            format!(
                "Ilha {}: {} aqui",
                ilha.nome,
                contar_presentes(posicoes, ilha)
            )
        },
    );
    for mut texto in &mut consultas.p2() {
        if **texto != texto_presenca {
            (**texto).clone_from(&texto_presenca);
        }
    }
}

/// Sincroniza o medidor central de sincronia (visível só com janela/falha/conclusão recente).
#[expect(
    clippy::needless_pass_by_value,
    clippy::type_complexity,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; ParamSet separa pips/barra/texto"
)]
fn sincronizar_medidor_sincronia(
    simulacao: Res<Simulacao>,
    mut raiz: Query<(&MedidorSincroniaRaiz, &mut Visibility)>,
    mut consultas: ParamSet<(
        Query<(&PipSincronia, &mut BackgroundColor)>,
        Query<(&mut Node, &mut BackgroundColor), With<BarraSincroniaFill>>,
        Query<&mut Text, With<RotuloSincronia>>,
    )>,
    mut estado: ResMut<EstadoHudSincronia>,
) {
    let tick = simulacao.0.tick;
    let iniciadas = simulacao.0.sincronias_iniciadas;
    if iniciadas > estado.iniciadas_prev {
        estado.sucesso_expira_tick = tick + 45;
    }
    estado.iniciadas_prev = iniciadas;
    let aberta = simulacao.0.sincronia_ticks_restantes > 0;
    let escalonada = simulacao.0.escalonada_ticks_restantes > 0;
    let soma_gas: i64 = simulacao
        .0
        .jogadores
        .values()
        .map(|jogador| jogador.gas_lacrimogeneo_ticks)
        .sum();
    if deve_armar_latch_falha(aberta, escalonada, estado.soma_gas_prev, soma_gas) {
        estado.falha_expira_tick = tick + 45;
    }
    estado.soma_gas_prev = soma_gas;
    if aberta || escalonada {
        estado.sucesso_expira_tick = 0;
        estado.falha_expira_tick = 0;
    }
    let sucesso_recente = !aberta && !escalonada && tick < estado.sucesso_expira_tick;
    let falha_recente = !aberta && !escalonada && tick < estado.falha_expira_tick;
    let concluida = sucesso_recente;
    let falhou = escalonada || falha_recente;
    let visivel = aberta || falhou || concluida;
    for (_, mut visibilidade) in &mut raiz {
        let alvo = if visivel {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *visibilidade != alvo {
            *visibilidade = alvo;
        }
    }
    if !visivel {
        return;
    }
    let sinais = simulacao.0.sinalizadores_sincronia.len();
    for (pip, mut fundo) in &mut consultas.p0() {
        let cor = if falhou {
            Color::srgb(0.85, 0.25, 0.20)
        } else if concluida || pip.0 < sinais {
            Color::srgb(0.35, 0.85, 0.40)
        } else {
            Color::srgb(0.30, 0.30, 0.34)
        };
        if fundo.0 != cor {
            fundo.0 = cor;
        }
    }
    let restantes = i64::try_from(simulacao.0.sincronia_ticks_restantes).unwrap_or(0);
    let janela = i64::try_from(TICKS_JANELA_SINCRONIA).unwrap_or(1);
    let cor_barra = if falhou {
        Color::srgb(0.85, 0.25, 0.20)
    } else {
        Color::srgb(0.35, 0.85, 0.40)
    };
    let largura = if falhou {
        0.0
    } else if concluida && !aberta {
        100.0
    } else {
        fracao(restantes, janela) * 100.0
    };
    for (mut node, mut fundo) in &mut consultas.p1() {
        node.width = Val::Percent(largura);
        if fundo.0 != cor_barra {
            fundo.0 = cor_barra;
        }
    }
    let rotulo = if falhou {
        "SINCRONIA FALHOU".to_owned()
    } else if concluida && !aberta {
        format!("SINCRONIA {SINALIZADORES_SINCRONIA}/{SINALIZADORES_SINCRONIA}")
    } else {
        format!(
            "SINCRONIA {}/{}",
            sinais.min(SINALIZADORES_SINCRONIA),
            SINALIZADORES_SINCRONIA
        )
    };
    for mut texto in &mut consultas.p2() {
        if **texto != rotulo {
            (**texto).clone_from(&rotulo);
        }
    }
}

/// Sincroniza o preenchimento dos nós/arestas do mapa de rotas com o controle das ilhas.
#[expect(
    clippy::needless_pass_by_value,
    clippy::type_complexity,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; ParamSet separa nos/arestas"
)]
fn sincronizar_mapa(
    simulacao: Res<Simulacao>,
    mapa: Res<MapaAberto>,
    mut consultas: ParamSet<(
        Query<(&NoMapa, &mut BackgroundColor, &mut BorderColor)>,
        Query<(&ArestaMapa, &mut BackgroundColor)>,
        Query<(&SegmentoBordaMapa, &mut Visibility)>,
    )>,
) {
    if !mapa.0 {
        return;
    }
    for (no, mut fundo, mut borda) in &mut consultas.p0() {
        let base = no.1.to_srgba();
        let controlada = simulacao
            .0
            .ilhas
            .get(&no.0)
            .is_some_and(|ilha| ilha.controlada);
        let fator = if controlada { 1.0 } else { 0.62 };
        fundo.0 = Color::srgb(base.red * fator, base.green * fator, base.blue * fator);
        *borda = if controlada {
            BorderColor::all(if no.0 == 4 {
                Color::srgb(0.95, 0.80, 0.25)
            } else {
                Color::srgb(0.70, 0.72, 0.80)
            })
        } else {
            BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.0))
        };
    }
    for (segmento, mut visibilidade) in &mut consultas.p2() {
        let controlada = simulacao
            .0
            .ilhas
            .get(&segmento.0)
            .is_some_and(|ilha| ilha.controlada);
        *visibilidade = if controlada {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    for (aresta, mut fundo) in &mut consultas.p1() {
        let ambas = [aresta.0, aresta.1].iter().all(|id| {
            simulacao
                .0
                .ilhas
                .get(id)
                .is_some_and(|ilha| ilha.controlada)
        });
        fundo.0 = Color::srgba(0.80, 0.80, 0.85, if ambas { 0.85 } else { 0.30 });
    }
}

/// Canalização corrente do jogador local: (kind, ticks atuais, total).
fn canalizacao_atual(simulacao: &Simulacao, peer_id: u64) -> Option<(u8, i64, i64)> {
    let jogador = simulacao.0.jogadores.get(&peer_id)?;
    if jogador.construcao_ponto.is_some() {
        return Some((0, jogador.construcao_ticks, TICKS_CONSTRUCAO_BARREIRA));
    }
    if jogador.ponte_ponto.is_some() {
        return Some((1, jogador.ponte_ticks, TICKS_CONSTRUCAO_PONTE));
    }
    if jogador.coleta_ponto.is_some() {
        return Some((2, jogador.coleta_ticks, TICKS_COLETA));
    }
    if let Some(ponto) = simulacao
        .0
        .pontos_coleta
        .values()
        .find(|ponto| ponto.coletor == Some(peer_id) && ponto.ciclo_ticks > 0)
    {
        return Some((3, ponto.ciclo_ticks, TICKS_CICLO_PONTO_COLETA));
    }
    if let Some(no_id) = jogador.no_alvo {
        if let Some(no) = simulacao.0.nos.get(&no_id) {
            if !no.convertido && no.inativo_ticks == 0 && no.propaganda_ticks > 0 {
                return Some((4, no.propaganda_ticks, TICKS_PROPAGANDA_NO));
            }
        }
    }
    if let Some(alvo_id) = jogador.propaganda_alvo {
        if let Some(sudito) = simulacao.0.suditos.get(&alvo_id) {
            if !sudito.convertido && sudito.propaganda_ticks > 0 {
                return Some((5, sudito.propaganda_ticks, TICKS_PROPAGANDA));
            }
        }
    }
    None
}

/// Estado local da barra de canalização (anterior, tick-mundo anterior, flash congelado).
#[derive(Default)]
struct EstadoCanalizacao {
    anterior: Option<(u8, i64, i64)>,
    congelada: Option<f32>,
    congelada_tipo: u8,
    flash: u32,
    tick_prev: i64,
}

/// Sincroniza a barra de canalização sobre o avatar (verde; vermelha ao interromper).
#[expect(
    clippy::needless_pass_by_value,
    clippy::type_complexity,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; ParamSet separa fundo/fill"
)]
fn sincronizar_canalizacao(
    simulacao: Res<Simulacao>,
    mut materiais: ResMut<Assets<StandardMaterial>>,
    mut consultas: ParamSet<(
        Query<(&mut Transform, &mut Visibility), With<BarraCanalFundo>>,
        Query<
            (
                &mut Transform,
                &MeshMaterial3d<StandardMaterial>,
                &mut Visibility,
            ),
            With<BarraCanalFill>,
        >,
    )>,
    mut canal_interrompido: ResMut<CanalInterrompido>,
    mut estado: Local<EstadoCanalizacao>,
    peer: Res<PeerLocal>,
) {
    let atual = canalizacao_atual(&simulacao, peer.0);
    let delta = (simulacao.0.tick - estado.tick_prev).max(0);
    estado.tick_prev = simulacao.0.tick;
    if atual.is_none() {
        if let Some((tipo, atual_ticks, total)) = estado.anterior {
            // Borda aceita: interromper no último tick lê como conclusão (delta cobre o resto).
            let completou = atual_ticks + delta >= total;
            if !completou {
                estado.flash = 24;
                estado.congelada = Some(fracao(atual_ticks, total));
                estado.congelada_tipo = tipo;
            }
        }
    }
    let exibida = atual
        .map(|(_, ticks, total)| fracao(ticks, total))
        .or(if estado.flash > 0 {
            estado.congelada
        } else {
            None
        });
    let visivel = exibida.is_some();
    for (_, mut visibilidade) in &mut consultas.p0() {
        *visibilidade = if visivel {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    let cor = if estado.flash > 0 && atual.is_none() {
        Color::srgb(0.90, 0.25, 0.20)
    } else {
        Color::srgb(0.35, 0.85, 0.40)
    };
    for (mut transform, material, mut visibilidade) in &mut consultas.p1() {
        *visibilidade = if visivel {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        let frac = exibida.unwrap_or(0.0);
        transform.translation.x = -23.0 + 23.0 * frac;
        transform.scale.y = frac.max(0.02);
        if let Some(mut handle) = materiais.get_mut(&material.0) {
            if handle.base_color != cor {
                handle.base_color = cor;
            }
        }
    }
    if atual.is_some() {
        estado.flash = 0;
        estado.congelada = None;
    }
    estado.anterior = atual;
    estado.flash = estado.flash.saturating_sub(1);
    if estado.flash == 0 {
        estado.congelada = None;
    }
    canal_interrompido.ativo = estado.flash > 0 && estado.anterior.is_none();
    canal_interrompido.tipo = estado.congelada_tipo;
}

/// Alterna mapa de rotas (M) e painel de debug (F1) por visibilidade.
#[expect(
    clippy::needless_pass_by_value,
    clippy::type_complexity,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; ParamSet separa as duas consultas de Visibility"
)]
fn alternar_paineis(
    teclado: Res<ButtonInput<KeyCode>>,
    mut mapa: ResMut<MapaAberto>,
    mut debug: ResMut<DebugAberto>,
    mut consultas: ParamSet<(
        Query<&mut Visibility, With<PainelMapaRaiz>>,
        Query<&mut Visibility, With<TextoDebug>>,
        Query<&mut Visibility, With<NoMapa>>,
        Query<&mut Visibility, With<ArestaMapa>>,
        Query<&mut Visibility, With<SegmentoBordaMapa>>,
        Query<&mut Visibility, With<AnelCentralMapa>>,
    )>,
) {
    if teclado.just_pressed(KeyCode::KeyM) {
        mapa.0 = !mapa.0;
        let visibilidade = if mapa.0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        for mut vis in &mut consultas.p0() {
            *vis = visibilidade;
        }
        // Filhos do mapa nascem sob a raiz Hidden: a visibilidade herdada não
        // se recupera ao abrir (fill/rótulos somem) — alternar juntos.
        for mut vis in &mut consultas.p2() {
            *vis = visibilidade;
        }
        for mut vis in &mut consultas.p3() {
            *vis = visibilidade;
        }
        for mut vis in &mut consultas.p4() {
            *vis = visibilidade;
        }
        for mut vis in &mut consultas.p5() {
            *vis = visibilidade;
        }
    }
    if teclado.just_pressed(KeyCode::F1) {
        debug.0 = !debug.0;
        let visibilidade = if debug.0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        for mut vis in &mut consultas.p1() {
            *vis = visibilidade;
        }
    }
}

/// Copia a posição do estado para a transformação 3D do avatar no plano do mapa.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn sincronizar_avatar(
    jogador: Res<JogadorLocal>,
    mut avatares: Query<&mut Transform, With<Avatar>>,
) {
    for mut transform in &mut avatares {
        transform.translation.x = jogador.0.posicao.0;
        transform.translation.z = -jogador.0.posicao.1;
    }
}

/// Toca `idle_teste` em loop nos modelos de personagem recém-instanciados.
///
/// O loader do glTF insere `AnimationPlayer` + `AnimationTarget`, mas nenhum
/// clipe é reproduzido: sobe-se a hierarquia até o marcador com `ModeloAnimado`
/// para saber qual GLB carregar (`#Animation1` = `idle_teste` nos 7 arquivos).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn tocar_idle(
    mut comandos: Commands,
    mut jogadores: Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
    pais: Query<&ChildOf>,
    modelos: Query<&ModeloAnimado>,
    mut grafos: ResMut<Assets<AnimationGraph>>,
    fontes: Res<AssetServer>,
) {
    for (entidade, mut jogador) in &mut jogadores {
        let mut atual = entidade;
        while let Ok(pai) = pais.get(atual) {
            atual = pai.0;
            let Ok(modelo) = modelos.get(atual) else {
                continue;
            };
            let base = modelo.0.trim_end_matches("#Scene0");
            let clipe = fontes.load(format!("{base}#Animation1"));
            let (grafo, indice) = AnimationGraph::from_clip(clipe);
            comandos
                .entity(entidade)
                .insert(AnimationGraphHandle(grafos.add(grafo)));
            jogador.play(indice).repeat();
            break;
        }
    }
}

/// Mantém o estado local alinhado à posição autoritativa do espelho.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn sincronizar_sim(
    mut jogador: ResMut<JogadorLocal>,
    simulacao: Res<Simulacao>,
    peer: Res<PeerLocal>,
) {
    let Some(remoto) = simulacao.0.jogadores.get(&peer.0) else {
        return;
    };
    jogador.0.posicao = metros_para_pixels(remoto.posicao);
}

/// Agenda as decisões dos bots locais (policy pura da lib) antes do avanço.
///
/// Sem `--bots` é no-op. É espelho de apresentação (1 decisão/frame), não
/// oráculo de hash: a prova determinística é o harness tick-a-tick da lib.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn executar_bots(modo_bots: Res<ModoBots>, mut simulacao: ResMut<Simulacao>) {
    if !modo_bots.0 {
        return;
    }
    for comando in comandos_bots(&simulacao.0, &BOTS_PEERS) {
        simulacao.0.agendar_comando(comando);
    }
}

/// Avança a simulação em passos fixos, com teto de quatro ticks por frame.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn avancar_simulacao(
    tempo: Res<Time>,
    mut simulacao: ResMut<Simulacao>,
    mut acumulador: ResMut<AccumuladorTick>,
    modo_rede: Res<ModoRede>,
    rede_ativa: Res<RedeAtiva>,
) {
    // Conectado e já espelhando: o mundo vem do servidor autoritativo.
    // Antes do primeiro tick o jogo local segue (sem congelar em silêncio).
    if modo_rede.0.is_some() && rede_ativa.0 {
        return;
    }
    acumulador.0 += f64::from(tempo.delta_secs());
    for _ in 0..4 {
        if acumulador.0 < PASSO_SEGUNDOS {
            break;
        }
        simulacao.0.avancar_tick();
        acumulador.0 -= PASSO_SEGUNDOS;
    }
}

/// Aplica o espelho da rede ao mundo renderizado quando ele avança.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn sincronizar_rede(
    modo_rede: Res<ModoRede>,
    espectador: Option<Res<EspectadorRede>>,
    mut simulacao: ResMut<Simulacao>,
    mut rede_ativa: ResMut<RedeAtiva>,
    mut local: ResMut<ComandoLocal>,
    mut peer: ResMut<PeerLocal>,
) {
    if modo_rede.0.is_none() {
        return;
    }
    let Some(espectador) = espectador else {
        return;
    };
    // A identidade do peer vem do link: o `BemVindo` do servidor a atribui.
    // Só troca `peer.0` quando o espelho já contém o jogador atribuído, para
    // não ler o scaffold local (id 2) antes do primeiro snapshot.
    let atribuido = espectador.0.id();
    let Some(espelho) = espectador.0.espelho() else {
        return;
    };
    if atribuido > 0 && espelho.jogadores.contains_key(&atribuido) {
        peer.0 = atribuido;
    }
    // O primeiro tick recebido assume o mundo; depois só ticks à frente.
    if !rede_ativa.0 || espelho.tick > simulacao.0.tick {
        simulacao.0 = espelho;
        rede_ativa.0 = true;
    }
    // O seq do servidor é a autoridade: sem isso a validação local descartaria
    // as habilidades com `SeqOuRequestReplay` antes de chegarem à fila.
    if let Some(jogador) = simulacao.0.jogadores.get(&peer.0) {
        local.seq = jogador.seq;
        local.request_id = jogador.request_id;
    }
}

/// Encaminha toda a entrada local para a rede no modo conectado.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn encaminhar_entrada(
    mut simulacao: ResMut<Simulacao>,
    fila: Res<FilaJogador>,
    peer: Res<PeerLocal>,
) {
    let Some(fila) = fila.0.as_ref() else {
        return;
    };
    drenar_entrada(&mut simulacao.0.comandos_pendentes, fila, peer.0);
}

/// Endereço do servidor a partir de `--servidor <endereco>` ou `--servidor=<endereco>`.
fn argumento_servidor() -> Option<std::net::SocketAddr> {
    argumento_servidor_de(&std::env::args().skip(1).collect::<Vec<_>>())
}

/// Hash de Módulo a apresentar na `Ola` (`--hash-modulo <hash>` ou `--hash-modulo=<hash>`).
fn argumento_hash_modulo() -> Option<String> {
    argumento_hash_modulo_de(&std::env::args().skip(1).collect::<Vec<_>>())
}

/// Interpreta o hash de Módulo na lista de argumentos (spec 143).
fn argumento_hash_modulo_de(args: &[String]) -> Option<String> {
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let valor = if arg == "--hash-modulo" {
            let Some(valor) = args.next() else {
                eprintln!("--hash-modulo exige um valor");
                return None;
            };
            valor.clone()
        } else if let Some(valor) = arg.strip_prefix("--hash-modulo=") {
            valor.to_owned()
        } else {
            continue;
        };
        if valor.is_empty() || valor.starts_with("--") {
            eprintln!("--hash-modulo: valor invalido: {valor:?}");
            return None;
        }
        return Some(valor);
    }
    None
}

/// Interpreta o endereço do servidor na lista de argumentos.
fn argumento_servidor_de(args: &[String]) -> Option<std::net::SocketAddr> {
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let valor = if arg == "--servidor" {
            let Some(valor) = args.next() else {
                eprintln!("--servidor exige um endereco (ex.: 127.0.0.1:7777)");
                return None;
            };
            valor.clone()
        } else if let Some(valor) = arg.strip_prefix("--servidor=") {
            valor.to_owned()
        } else {
            continue;
        };
        let Ok(endereco) = valor.parse() else {
            eprintln!("--servidor: endereco invalido: {valor}");
            return None;
        };
        return Some(endereco);
    }
    None
}

/// Descreve o desfecho da partida para o painel da HUD.
#[must_use]
fn texto_resultado(simulacao: &Simulacao) -> String {
    match simulacao.0.resultado {
        Some(ResultadoPartida::Vitoria) => "Autogestão estabelecida".to_owned(),
        Some(ResultadoPartida::DerrotaPorTempo) => "Comuna dissolvida — tempo esgotado".to_owned(),
        Some(ResultadoPartida::DerrotaPorReconquista) => {
            format!("Comuna dissolvida — {MAX_RECONQUISTAS} reconquistas")
        }
        None => "em curso".to_owned(),
    }
}

/// Textos de progresso de construção e coleta exibidos no painel.
#[must_use]
fn texto_progresso(simulacao: &Simulacao, peer_id: u64) -> (String, String) {
    let remoto = simulacao.0.jogadores.get(&peer_id);
    let construindo = match remoto {
        Some(j) if j.construcao_ponto.is_some() => format!(
            "{} {}/{}",
            barra_texto(j.construcao_ticks, TICKS_CONSTRUCAO_BARREIRA, 10),
            j.construcao_ticks,
            TICKS_CONSTRUCAO_BARREIRA
        ),
        _ => "nao".to_owned(),
    };
    let coletando = match remoto {
        Some(j) if j.coleta_ponto.is_some() => format!(
            "{} {}/{}",
            barra_texto(j.coleta_ticks, TICKS_COLETA, 10),
            j.coleta_ticks,
            TICKS_COLETA
        ),
        _ => "nao".to_owned(),
    };
    (construindo, coletando)
}

/// Descreve o estoque e a recarga do ponto de coleta da Ilha Inferior.
#[must_use]
fn texto_ponto_coleta(simulacao: &Simulacao) -> String {
    let Some(ponto) = simulacao.0.pontos_coleta.values().next() else {
        return "ausente".to_owned();
    };
    if ponto.recarga_ticks > 0 {
        return format!(
            "{}/{} · recarga {}",
            ponto.ciclos_restantes, CICLOS_ESTOQUE_PONTO, ponto.recarga_ticks
        );
    }
    format!("{}/{}", ponto.ciclos_restantes, CICLOS_ESTOQUE_PONTO)
}

/// Conta os PNJs ativos e marcados pelo espelho autoritativo para a HUD.
#[must_use]
fn contar_pnjs_analisados(simulacao: &Simulacao) -> usize {
    simulacao
        .0
        .pnjs
        .values()
        .filter(|pnj| pnj.ativo && pnj.marca_ticks > 0)
        .count()
}

/// Valores exibidos no painel, coletados do espelho autoritativo e do jogador.
struct DadosHud {
    ilha: &'static str,
    funcao: &'static str,
    nivel: u8,
    coleta_eficiente_ticks: i64,
    coleta_eficiente_recarga_ticks: i64,
    pnjs: usize,
    analise: usize,
    autogestao: i64,
    barreiras: usize,
    pontes: usize,
    armadilhas: usize,
    alavancas: String,
    suditos: usize,
    resistencia: i64,
    nos_convertidos: usize,
    ilhas_controladas: usize,
    sinais: usize,
    sincronias: u64,
    resultado: String,
    hash: String,
    construindo: String,
    coletando: String,
    ponto_coleta: String,
    critico: String,
    invisivel_ticks: i64,
    prompt: String,
    objetivo: String,
    canal_tipo_interrompido: Option<u8>,
    sincronia_texto: String,
    bots: u32,
}

/// Flags de apresentação já resolvidas pelos sistemas de sync para a montagem do texto.
#[derive(Clone, Copy)]
struct ApresentacaoHud {
    debug_aberto: bool,
    sucesso_recente: bool,
    falha_recente: bool,
    canal_tipo_interrompido: Option<u8>,
    bots: u32,
}

/// Reúne em uma passagem os dados exibidos pela HUD, sem efeitos colaterais.
#[must_use]
fn coletar_dados_hud(
    jogador: &JogadorLocal,
    simulacao: &Simulacao,
    apresentacao: ApresentacaoHud,
    peer_id: u64,
) -> DadosHud {
    let (x, y) = jogador.0.posicao;
    let remoto = simulacao.0.jogadores.get(&peer_id);
    let pos_m = remoto.map_or_else(
        || pixels_para_metros(jogador.0.posicao),
        |jogador_remoto| jogador_remoto.posicao,
    );
    let (construindo, coletando) = texto_progresso(simulacao, peer_id);
    DadosHud {
        ilha: ilha_em((x, y)).map_or("nenhuma", |atual| atual.nome),
        funcao: remoto.map_or("Artesão", |j| j.funcao.nome()),
        nivel: remoto.map_or(1, |j| j.nivel),
        coleta_eficiente_ticks: remoto.map_or(0, |j| j.coleta_eficiente_ticks),
        coleta_eficiente_recarga_ticks: remoto.map_or(0, |j| j.coleta_eficiente_recarga_ticks),
        pnjs: simulacao.0.pnjs.values().filter(|pnj| pnj.ativo).count(),
        analise: contar_pnjs_analisados(simulacao),
        autogestao: remoto.map_or(0, |j| j.pontos_autogestao),
        barreiras: simulacao
            .0
            .barreiras
            .values()
            .filter(|barreira| barreira.dono == peer_id)
            .count(),
        pontes: simulacao
            .0
            .pontes
            .values()
            .filter(|ponte| ponte.dono == peer_id)
            .count(),
        armadilhas: simulacao
            .0
            .armadilhas
            .values()
            .filter(|armadilha| armadilha.dono == peer_id)
            .count(),
        alavancas: texto_desafio_alavanca(simulacao),
        suditos: simulacao
            .0
            .suditos
            .values()
            .filter(|sudito| sudito.convertido)
            .count(),
        ilhas_controladas: simulacao
            .0
            .ilhas
            .values()
            .filter(|ilha| ilha.controlada)
            .count(),
        resistencia: simulacao.0.resistencia_ideologica,
        nos_convertidos: simulacao.0.nos.values().filter(|no| no.convertido).count(),
        sinais: simulacao.0.sinais.len(),
        sincronias: simulacao.0.sincronias_iniciadas,
        resultado: texto_resultado(simulacao),
        hash: if apresentacao.debug_aberto {
            hash_curto(&simulacao.0.hash_estado())
        } else {
            String::new()
        },
        construindo,
        coletando,
        ponto_coleta: texto_ponto_coleta(simulacao),
        critico: texto_critico(simulacao, peer_id),
        invisivel_ticks: remoto.map_or(0, |j| j.invisivel_ticks),
        prompt: texto_prompt(simulacao, pos_m),
        objetivo: texto_objetivo(simulacao, pos_m),
        canal_tipo_interrompido: apresentacao.canal_tipo_interrompido,
        sincronia_texto: linha_sincronia_hud(
            i64::try_from(simulacao.0.sincronia_ticks_restantes).unwrap_or(0),
            i64::try_from(simulacao.0.escalonada_ticks_restantes).unwrap_or(0),
            simulacao.0.sinalizadores_sincronia.len(),
            apresentacao.sucesso_recente,
            apresentacao.falha_recente,
            i64::try_from(TICKS_JANELA_SINCRONIA).unwrap_or(1),
        ),
        bots: apresentacao.bots,
    }
}

/// Objetivo interagível mais próximo do jogador local, com direção e distância.
/// Candidatos a objetivo na ordem canônica: próxima alavanca do desafio
/// ativo, nós não convertidos, pontos prontos e PNJs ativos. Fonte única
/// do texto de objetivo e do marcador do minimapa (sem divergência).
fn candidatos_objetivo(simulacao: &Simulacao) -> Vec<(&'static str, (f64, f64))> {
    let mut candidatos: Vec<(&'static str, (f64, f64))> = Vec::new();
    if let Some(desafio) = simulacao
        .0
        .desafios_alavanca
        .values()
        .find(|desafio| !desafio.capturada)
    {
        if let Some(alavanca_id) = desafio.ordem.get(desafio.progresso) {
            if let Some(alavanca) = simulacao.0.alavancas.get(alavanca_id) {
                candidatos.push(("Alavanca", alavanca.posicao));
            }
        }
    }
    for no in simulacao.0.nos.values().filter(|no| !no.convertido) {
        candidatos.push(("No", no.posicao));
    }
    for ponto in simulacao
        .0
        .pontos_coleta
        .values()
        .filter(|ponto| ponto.ciclos_restantes > 0 && ponto.recarga_ticks == 0)
    {
        candidatos.push(("Ponto de coleta", ponto.posicao));
    }
    for pnj in simulacao.0.pnjs.values().filter(|pnj| pnj.ativo) {
        candidatos.push((rotulo_objetivo_pnj(pnj.elite), pnj.posicao));
    }
    candidatos
}

fn texto_objetivo(simulacao: &Simulacao, origem: (f64, f64)) -> String {
    let candidatos = candidatos_objetivo(simulacao);
    let posicoes: Vec<(f64, f64)> = candidatos.iter().map(|&(_, pos)| pos).collect();
    objetivo_mais_proximo(origem, &posicoes).map_or_else(
        || "Objetivo: —".to_owned(),
        |(indice, distancia, _rumo)| {
            let (dx, dy) = (posicoes[indice].0 - origem.0, posicoes[indice].1 - origem.1);
            format!(
                "Objetivo: {} a {distancia:.1} m ({})",
                candidatos[indice].0,
                direcao_caridal(dx, dy)
            )
        },
    )
}

/// Prompt contextual derivado das distâncias do espelho (lib pura decide o texto).
fn texto_prompt(simulacao: &Simulacao, origem: (f64, f64)) -> String {
    let distancia = |destino: (f64, f64)| (destino.0 - origem.0).hypot(destino.1 - origem.1);
    let dist_alavanca = simulacao
        .0
        .desafios_alavanca
        .values()
        .find(|desafio| !desafio.capturada && desafio.bloqueado_ticks == 0)
        .and_then(|desafio| desafio.ordem.get(desafio.progresso))
        .and_then(|id_alavanca| simulacao.0.alavancas.get(id_alavanca))
        .map(|alavanca| distancia(alavanca.posicao));
    let dist_ponto = simulacao
        .0
        .pontos_coleta
        .values()
        .filter(|ponto| ponto.ciclos_restantes > 0 && ponto.recarga_ticks == 0)
        .map(|ponto| distancia(ponto.posicao))
        .reduce(f64::min);
    let dist_no = simulacao
        .0
        .nos
        .values()
        .filter(|no| !no.convertido && no.inativo_ticks == 0)
        .map(|no| distancia(no.posicao))
        .reduce(f64::min);
    prompt_interacao(dist_alavanca, dist_ponto, dist_no)
        .map_or_else(|| "—".to_owned(), ToOwned::to_owned)
}

/// Descreve o registro do crítico da Ilha Meio do jogador local para a HUD.
#[must_use]
fn texto_critico(simulacao: &Simulacao, peer_id: u64) -> String {
    simulacao
        .0
        .jogadores
        .get(&peer_id)
        .and_then(|jogador| jogador.critico_ilha_meio)
        .map_or_else(
            || "nao registrado".to_owned(),
            |tick| format!("registrado no tick {tick}"),
        )
}

/// Descreve o progresso do Desafio das Três Alavancas para a HUD.
#[must_use]
fn texto_desafio_alavanca(simulacao: &Simulacao) -> String {
    simulacao.0.desafios_alavanca.values().next().map_or_else(
        || "0/0".to_owned(),
        |desafio| {
            let total = desafio.ordem.len();
            if desafio.capturada {
                format!("{total}/{total} (capturada)")
            } else {
                format!("{}/{total}", desafio.progresso)
            }
        },
    )
}

/// Dica curta da tela primária (a completa fica no painel de debug).
const DICA_CURTA: &str = "WASD mover · B barreira · P ponte · C/J coletar · G/R propaganda · F/No atacar · Q atacar · L alavanca · Espaço sincronia · M mapa · F1 debug";

/// Dica de teclas completa, exibida no painel de debug; `Y` força análise e `V` ergue o escudo.
const DICA_TECLAS: &str = concat!(
    "WASD ou setas para mover · B para construir barreira · P para construir ponte · ",
    "C para coletar materiais · G para propaganda · R para propaganda no Nó · ",
    "F para atacar o Nó · Aproxime-se do alvo e use Q para atacar · L para acionar alavanca · ",
    "H para vandalismo (Agitador, protótipo) · ",
    "K para coleta eficiente (Camponês, protótipo) · J para coletar no ponto da Ilha Inferior · ",
    "T para atacar o PNJ mais próximo · E para armadilha (Artesão) ou analisar o PNJ ",
    "mais próximo · Y para analisar em qualquer papel · V para erguer escudo · ",
    "Espaço para sinalizar sincronia · N para criticar a Ilha Meio (protótipo) · ",
    "I para Fuga pelas Sombras (Agitador, protótipo) · M mapa de rotas · F1 painel de debug"
);

/// Monta o texto do painel a partir do estado local e do espelho da simulação.
#[must_use]
fn texto_hud(
    jogador: &JogadorLocal,
    simulacao: &Simulacao,
    apresentacao: ApresentacaoHud,
    peer_id: u64,
) -> (String, String) {
    let dados = coletar_dados_hud(jogador, simulacao, apresentacao, peer_id);
    let linha_bots = if dados.bots > 0 {
        format!("Bots locais: {} (espelho, sem rede)\n", dados.bots)
    } else {
        String::new()
    };
    let estado = format!(
        concat!(
            "Ilha: {ilha} · {funcao} nv{nivel}/{NIVEL_MAXIMO}\nIlhas: {ilhas}/4 · Nós: {nos}/3 · Alavancas: {alavancas}\n",
            "{objetivo}\n{linha_bots}Interação: {prompt}\n",
        ),
        ilha = dados.ilha,
        ilhas = dados.ilhas_controladas,
        nos = dados.nos_convertidos,
        alavancas = dados.alavancas,
        funcao = dados.funcao,
        nivel = dados.nivel,
        NIVEL_MAXIMO = NIVEL_MAXIMO,
        objetivo = dados.objetivo,
        linha_bots = linha_bots,
        prompt = dados.prompt,
    );
    let rotulo = " · INTERROMPIDA";
    let (rotulo_construindo, rotulo_coleta, rotulo_ponto, rotulo_resultado) =
        match dados.canal_tipo_interrompido {
            Some(0 | 1) => (rotulo_canal_interrompido(true), "", "", ""),
            Some(2) => ("", rotulo_canal_interrompido(true), "", ""),
            Some(3) => ("", "", rotulo_canal_interrompido(true), ""),
            Some(_) => ("", "", "", rotulo),
            None => ("", "", "", ""),
        };
    let progresso = format!(
        concat!(
            "Resultado: {resultado}{rotulo_resultado}\n",
            "Construindo: {construindo}{rotulo_construindo}\nColeta: {coletando}{rotulo_coleta}\nPonto: {ponto_coleta}{rotulo_ponto}\n",
            "Coleta eficiente: {buff} (recarga {rec})\n{sincronia_texto}\n",
        ),
        resultado = dados.resultado,
        rotulo_resultado = rotulo_resultado,
        construindo = dados.construindo,
        rotulo_construindo = rotulo_construindo,
        coletando = dados.coletando,
        rotulo_coleta = rotulo_coleta,
        ponto_coleta = dados.ponto_coleta,
        rotulo_ponto = rotulo_ponto,
        buff = dados.coleta_eficiente_ticks,
        rec = dados.coleta_eficiente_recarga_ticks,
        sincronia_texto = dados.sincronia_texto,
    );
    let debug = format!(
        concat!(
            "Limites: X +/-{LIMITE_X:.0} · Y +/-{LIMITE_Y:.0}\n",
            "PNJs: {pnjs}\nAnálise: {analise}\nAutogestão: {autogestao}\nBarreiras: {barreiras}\n",
            "Pontes: {pontes}\nArmadilhas: {armadilhas}\nAlavancas: {alavancas}\n",
            "Súditos: {suditos}\nResistência: {resistencia}\nNós: {nos_convertidos}/3\n",
            "Ilhas: {ilhas_controladas}\nSinais: {sinais}\nSincronias: {sincronias}\n",
            "Hash: {hash}\nCrítico Ilha Meio: {critico}\nInvisível: {invisivel} ticks\nDicas completas: {dica_completa}\n",
        ),
        LIMITE_X = LIMITE_X,
        LIMITE_Y = LIMITE_Y,
        pnjs = dados.pnjs,
        analise = dados.analise,
        autogestao = dados.autogestao,
        barreiras = dados.barreiras,
        pontes = dados.pontes,
        armadilhas = dados.armadilhas,
        alavancas = dados.alavancas,
        suditos = dados.suditos,
        resistencia = dados.resistencia,
        nos_convertidos = dados.nos_convertidos,
        ilhas_controladas = dados.ilhas_controladas,
        sinais = dados.sinais,
        sincronias = dados.sincronias,
        hash = dados.hash,
        critico = dados.critico,
        invisivel = dados.invisivel_ticks,
        dica_completa = DICA_TECLAS,
    );
    let principal = format!(
        "INSURGÊNCIA — low-poly\n{}\n{dica}",
        montar_blocos_hud(&estado, &progresso, ""),
        dica = DICA_CURTA
    );
    let isolado_debug = montar_blocos_hud("", "", &debug);
    (principal, isolado_debug)
}

/// Ajusta a escala da UI para janelas estreitas e recentraliza medidor/mapa (translações Px).
#[expect(
    clippy::type_complexity,
    reason = "ParamSet separa as consultas do modo compacto (<900px)"
)]
fn responsivo_escala(
    janelas: Query<&Window, With<PrimaryWindow>>,
    mut escala: ResMut<bevy::ui::UiScale>,
    mut transacoes: ParamSet<(
        Query<&mut UiTransform, With<MedidorSincroniaRaiz>>,
        Query<&mut UiTransform, With<PainelMapaRaiz>>,
        Query<&mut Visibility, With<RaizFeed>>,
        Query<&mut Node, With<RaizSlots>>,
        Query<&mut Node, With<RaizPainelEstado>>,
        Query<&mut Node, With<MedidorSincroniaRaiz>>,
        Query<&mut Node, With<RaizMinimapa>>,
        Query<&mut Node, With<SlotLargura>>,
    )>,
    mut ultima_dimensao: Local<(f32, f32)>,
) {
    let janela = janelas.iter().next();
    let largura = janela.map_or(1280.0, Window::width);
    let altura = janela.map_or(720.0, Window::height);
    let fator = fator_escala_responsiva(largura);
    let fator_mudou = (escala.0 - fator).abs() > f32::EPSILON;
    // Geometria do medidor a cada mudança de largura (não só ao cruzar
    // 900px): encolhe ao vão painel→molduras abaixo de ~786px. Valores em
    // px de layout — o UiScale já escala na resolução (lição do 075).
    // A troca de fator força reaplicação mesmo com Δlargura ≤ 0,5px na
    // descontinuidade de 900px (ACR 078). O eixo vertical reaplica junto:
    // minimapa/slots/painel sem interseções a 480≤H<600 (ciclo 079).
    if (ultima_dimensao.0 - largura).abs() > 0.5
        || (ultima_dimensao.1 - altura).abs() > 0.5
        || fator_mudou
    {
        *ultima_dimensao = (largura, altura);
        let geometria = geometria_medidor_sincronia(largura);
        for mut node in &mut transacoes.p5() {
            node.width = px(geometria.largura_px);
        }
        for mut transform in &mut transacoes.p0() {
            transform.translation.x = Val::Px(geometria.translacao_x_px);
        }
        let vertical = geometria_vertical_janela(largura, altura);
        for mut node in &mut transacoes.p6() {
            node.height = px(vertical.altura_minimapa_px);
        }
        // Fileira de slots: encolhe slot e gap em janelas estreitas para
        // caber na janela mínima de aceite de 640px (ciclo 091).
        let (slot_px, gap_px, _) = dimensoes_fileira_slots(largura, TOTAL_SLOTS_HUD);
        for mut node in &mut transacoes.p3() {
            node.bottom = px(vertical.bottom_slots_px);
            node.column_gap = px(gap_px);
            // 96% só no compacto: acima do piso de aceite a geometria é
            // idêntica à anterior (90%). A 640px, 96% evita o aperto em 576px.
            node.max_width = Val::Percent(if fator < 1.0 { 96.0 } else { 90.0 });
        }
        for mut node in &mut transacoes.p7() {
            node.width = px(slot_px);
        }

        for mut node in &mut transacoes.p4() {
            node.max_height = Val::Percent(vertical.teto_altura_painel_percent);
        }
    }
    if (escala.0 - fator).abs() > f32::EPSILON {
        escala.0 = fator;
        let compacto = fator < 1.0;
        for mut transform in &mut transacoes.p1() {
            transform.translation.x = Val::Px(-280.0);
        }
        for mut vis in &mut transacoes.p2() {
            *vis = if compacto {
                Visibility::Hidden
            } else {
                Visibility::Visible
            };
        }
        // `bottom` dos slots e teto de altura do painel são da geometria
        // vertical (aplicadas acima, inclusive na troca de fator).
        for mut node in &mut transacoes.p4() {
            // Painel mais estreito no compacto libera o vão do medidor
            // (a 800px os 430px de layout ainda vencem: sem regressão).
            node.max_width = Val::Percent(if compacto {
                LARGURA_MAX_PAINEL_COMPACTO_PERCENT
            } else {
                55.0
            });
        }
    }
}

/// Ajusta a fonte dos rótulos dos slots ao modo: 11px no compacto, 18px no
/// normal. No compacto o slot físico é ~37px (48 × 0,78): rótulos compostos
/// ("Z Rumores" ~47px a 11px) ainda excedem o slot e quebram em linhas —
/// condição herdada do 091, não uma regressão deste ciclo.
fn fonte_slots_responsiva(
    janelas: Query<&Window, With<PrimaryWindow>>,
    mut rotulos: Query<&mut TextFont, With<RotuloSlot>>,
) {
    let largura = janelas.iter().next().map_or(1280.0, Window::width);
    let tamanho = if fator_escala_responsiva(largura) < 1.0 {
        11.0
    } else {
        18.0
    };
    for mut fonte_slot in &mut rotulos {
        if fonte_slot.font_size != FontSize::Px(tamanho) {
            fonte_slot.font_size = FontSize::Px(tamanho);
        }
    }
}

/// Sincroniza o minimapa persistente (ilhas por controle; marcadores do espelho).
#[expect(
    clippy::needless_pass_by_value,
    clippy::type_complexity,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; ParamSet separa marcadores/ilhas do minimapa"
)]
fn sincronizar_minimapa(
    simulacao: Res<Simulacao>,
    mut consultas: ParamSet<(
        Query<(
            &PontoMinimap,
            &mut Node,
            &mut UiTransform,
            &mut Visibility,
            &mut BackgroundColor,
        )>,
        Query<(&IlhaMinimap, &mut BackgroundColor)>,
    )>,
    peer: Res<PeerLocal>,
) {
    for (ilha, mut fundo) in &mut consultas.p1() {
        let id = u64::try_from(ilha.0).unwrap_or(0) + 1;
        let controlada = simulacao
            .0
            .ilhas
            .get(&id)
            .is_some_and(|atual| atual.controlada);
        let cor = ILHAS[ilha.0.min(ILHAS.len() - 1)].cor;
        let fator = if controlada { 1.0 } else { 0.45 };
        let alvo = Color::srgb(cor.0 * fator, cor.1 * fator, cor.2 * fator);
        if fundo.0 != alvo {
            fundo.0 = alvo;
        }
    }
    let pos_jogadores = |peer: u64| simulacao.0.jogadores.get(&peer).map(|j| j.posicao);
    // Os marcadores 1/2 do minimapa mostram os dois primeiros outros peers do
    // espelho (no solo, os scaffolds 2 e 3; conectado, os peers reais; spec 141).
    let outros: Vec<u64> = simulacao
        .0
        .jogadores
        .keys()
        .copied()
        .filter(|&id| id != peer.0 && id < 100)
        .collect();
    let pos_remoto_visivel = |peer: u64| {
        simulacao.0.jogadores.get(&peer).and_then(|jogador| {
            jogador_visivel_no_minimapa(jogador.invisivel_ticks, jogador.revelado_ticks)
                .then_some(jogador.posicao)
        })
    };
    let objetivo_pos = pos_jogadores(peer.0).and_then(|origem| {
        let candidatos = candidatos_objetivo(&simulacao);
        let posicoes: Vec<(f64, f64)> = candidatos.iter().map(|&(_, pos)| pos).collect();
        objetivo_mais_proximo(origem, &posicoes).map(|(indice, _, _)| posicoes[indice])
    });
    for (ponto, mut node, mut transform, mut visibilidade, mut fundo) in &mut consultas.p0() {
        let mut alvo_pos: Option<(f64, f64)> = None;
        match ponto.0 {
            0 => alvo_pos = pos_jogadores(peer.0),
            1 => alvo_pos = outros.first().and_then(|&id| pos_remoto_visivel(id)),
            2 => alvo_pos = outros.get(1).and_then(|&id| pos_remoto_visivel(id)),
            3 => alvo_pos = objetivo_pos,
            4 => {
                alvo_pos = simulacao
                    .0
                    .pontos_coleta
                    .values()
                    .any(|p| {
                        p.posicao == POSICAO_PONTO_COLETA
                            && p.ciclos_restantes > 0
                            && p.recarga_ticks == 0
                    })
                    .then_some(POSICAO_PONTO_COLETA);
            }
            7..=10 => alvo_pos = pos_remoto_visivel(ponto.0),
            id if id >= 100 => {
                if let Some(no) = simulacao.0.nos.get(&(id - 100)) {
                    alvo_pos = Some(no.posicao);
                    let cor = if no.convertido {
                        Color::srgb(0.95, 0.80, 0.25)
                    } else {
                        Color::srgb(0.55, 0.35, 0.85)
                    };
                    if fundo.0 != cor {
                        fundo.0 = cor;
                    }
                    transform.rotation = Rot2::radians(if no.convertido {
                        core::f32::consts::FRAC_PI_4
                    } else {
                        0.0
                    });
                }
            }
            _ => {}
        }
        if let Some(pos) = alvo_pos {
            let (x, y) = posicao_minimapa(pos);
            if node.left != Val::Percent(x) {
                node.left = Val::Percent(x);
            }
            if node.top != Val::Percent(y) {
                node.top = Val::Percent(y);
            }
            *visibilidade = Visibility::Visible;
        } else {
            *visibilidade = Visibility::Hidden;
        }
    }
}

/// Sincroniza o feed de eventos recentes a partir de `sinais` (cursor read-only, sem drenar).
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; &Res<T> nao implementa SystemParam"
)]
fn sincronizar_feed(
    simulacao: Res<Simulacao>,
    mut cursor: ResMut<CursorSinais>,
    mut rotulo: Query<&mut Text, With<RotuloFeed>>,
) {
    if simulacao.0.sinais.len() < cursor.vistos {
        cursor.vistos = 0;
    }
    if simulacao.0.sinais.len() > cursor.vistos {
        if let Some(ultimo) = simulacao.0.sinais.back() {
            cursor.ultimo = rotulo_evento_sinal(ultimo);
            cursor.ultimo_tick = simulacao.0.tick;
        }
        cursor.vistos = simulacao.0.sinais.len();
    }
    let texto = if !cursor.ultimo.is_empty() && simulacao.0.tick - cursor.ultimo_tick <= 300 {
        format!("Evento: {}", cursor.ultimo)
    } else {
        "Evento: —".to_owned()
    };
    for mut t in &mut rotulo {
        if **t != texto {
            (**t).clone_from(&texto);
        }
    }
}

/// Sincroniza as barras/textos de recarga dos slots de ação do jogador local.
#[expect(
    clippy::needless_pass_by_value,
    clippy::type_complexity,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; ParamSet separa preenchimentos/rótulos"
)]
fn sincronizar_slots_acao(
    simulacao: Res<Simulacao>,
    mut consultas: ParamSet<(
        Query<(&SlotAcao, &mut Node), With<BarraSlotFill>>,
        Query<(&SlotAcao, &mut Text), With<RotuloSlot>>,
    )>,
    peer: Res<PeerLocal>,
) {
    let Some(jogador) = simulacao.0.jogadores.get(&peer.0) else {
        return;
    };
    let dados: [(i64, i64); TOTAL_SLOTS_HUD] = [
        (jogador.escudo_recarga_ticks, RECARGA_ESCUDO_TICKS),
        (
            jogador.analise_recarga_ticks,
            RECARGA_ANALISE_MATERIALISTA_TICKS,
        ),
        (jogador.vandalismo_recarga_ticks, RECARGA_VANDALISMO_TICKS),
        (jogador.armadilha_recarga_ticks, RECARGA_ARMADILHA_TICKS),
        (
            jogador.coleta_eficiente_recarga_ticks,
            RECARGA_COLETA_EFICIENTE_TICKS,
        ),
        (jogador.fuga_recarga_ticks, RECARGA_FUGA_TICKS),
        (jogador.rumores_recarga_ticks, RECARGA_RUMORES_TICKS),
        (jogador.greve_recarga_ticks, RECARGA_GREVE_TICKS),
        (jogador.carga_recarga_ticks, RECARGA_CARGA_TICKS),
        (jogador.ferramentas_recarga_ticks, RECARGA_FERRAMENTAS_TICKS),
        (jogador.sabotagem_recarga_ticks, RECARGA_SABOTAGEM_TICKS),
        (
            jogador.linha_defesa_recarga_ticks,
            RECARGA_LINHA_DEFESA_TICKS,
        ),
        (jogador.discurso_recarga_ticks, RECARGA_DISCURSO_TICKS),
        (jogador.revolta_recarga_ticks, RECARGA_REVOLTA_TICKS),
        (jogador.plano_recarga_ticks, RECARGA_PLANO_TICKS),
    ];
    let morto = jogador.vida <= 0;
    for (slot, mut node) in &mut consultas.p0() {
        let (restantes, total) = dados[usize::from(slot.0).min(TOTAL_SLOTS_HUD - 1)];
        let largura = Val::Percent(if morto {
            0.0
        } else {
            fracao_recarga(restantes, total) * 100.0
        });
        if node.width != largura {
            node.width = largura;
        }
    }
    for (slot, mut texto) in &mut consultas.p1() {
        let indice = usize::from(slot.0).min(TOTAL_SLOTS_HUD - 1);
        let (restantes, _) = dados[indice];
        let (tecla, nome_base) = SLOTS_ACAO[indice];
        // O slot das Ferramentas exibe a postura corrente no lugar do nome fixo.
        let nome = if indice == 9 {
            nome_postura_agricola(jogador.postura)
        } else {
            nome_base
        };
        let rotulo = if morto {
            format!("{tecla} {nome} —")
        } else if indice == 10 && jogador.sabotagem_no_alvo.is_some() {
            rotulo_canalizacao_sabotagem(jogador.sabotagem_ticks)
        } else if restantes <= 0 {
            format!("{tecla} {nome} pronta")
        } else {
            format!("{tecla} {nome} {restantes}t")
        };
        if **texto != rotulo {
            (**texto).clone_from(&rotulo);
        }
    }
}

/// Sincroniza as molduras dos peers do espelho (Vida/Fôlego em barra+número, estados).
#[expect(
    clippy::needless_pass_by_value,
    clippy::type_complexity,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; ParamSet separa barras/rótulos das molduras"
)]
fn sincronizar_molduras(
    simulacao: Res<Simulacao>,
    mut consultas: ParamSet<(
        Query<(&BarraVidaMoldura, &mut Node)>,
        Query<(&BarraFolegoMoldura, &mut Node)>,
        Query<(&RotuloVidaMoldura, &mut Text)>,
        Query<(&RotuloStatusMoldura, &mut Text)>,
        Query<(&RotuloPeerMoldura, &mut Text)>,
    )>,
    peer: Res<PeerLocal>,
) {
    for (moldura, mut node) in &mut consultas.p0() {
        let largura = Val::Percent(
            simulacao
                .0
                .jogadores
                .get(&moldura.0)
                .map_or(0.0, |j| fracao(j.vida, VIDA_MAXIMA) * 100.0),
        );
        if node.width != largura {
            node.width = largura;
        }
    }
    for (moldura, mut node) in &mut consultas.p1() {
        let largura = Val::Percent(
            simulacao
                .0
                .jogadores
                .get(&moldura.0)
                .map_or(0.0, |j| fracao(j.folego, FOLEGO_MAXIMO) * 100.0),
        );
        if node.width != largura {
            node.width = largura;
        }
    }
    for (moldura, mut texto) in &mut consultas.p2() {
        let rotulo = simulacao.0.jogadores.get(&moldura.0).map_or_else(
            || "Vida —".to_owned(),
            |j| format!("Vida {}/{}", j.vida, VIDA_MAXIMA),
        );
        if **texto != rotulo {
            (**texto).clone_from(&rotulo);
        }
    }
    for (moldura, mut texto) in &mut consultas.p3() {
        let rotulo = simulacao.0.jogadores.get(&moldura.0).map_or_else(
            || "Fôlego —".to_owned(),
            |j| {
                format!(
                    "Fôlego {} · gás {} · imob. {} · silênc. {}",
                    j.folego, j.gas_lacrimogeneo_ticks, j.imobilizado_ticks, j.silenciado_ticks
                )
            },
        );
        if **texto != rotulo {
            (**texto).clone_from(&rotulo);
        }
    }
    // O rótulo de "você" segue a identidade atribuída pelo link (spec 141).
    for (moldura, mut texto) in &mut consultas.p4() {
        let rotulo = rotulo_peer_moldura(moldura.0, peer.0);
        if **texto != rotulo {
            (**texto).clone_from(&rotulo);
        }
    }
}

/// Atualiza o painel principal e o bloco de debug com o texto montado por [`texto_hud`].
#[expect(
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "Bevy 0.20 SystemParam exige Res<T> por valor; ParamSet separa principal/debug"
)]
fn atualizar_texto(
    jogador: Res<JogadorLocal>,
    simulacao: Res<Simulacao>,
    debug_aberto: Res<DebugAberto>,
    modo_bots: Res<ModoBots>,
    estado_sincronia: Res<EstadoHudSincronia>,
    canal_interrompido: Res<CanalInterrompido>,
    mut consultas: ParamSet<(
        Query<&mut Text, With<TextoEstado>>,
        Query<&mut Text, With<TextoDebug>>,
    )>,
    peer: Res<PeerLocal>,
) {
    let aberta = simulacao.0.sincronia_ticks_restantes > 0;
    let escalonada = simulacao.0.escalonada_ticks_restantes > 0;
    let sucesso_recente =
        !aberta && !escalonada && simulacao.0.tick < estado_sincronia.sucesso_expira_tick;
    let falha_recente =
        !aberta && !escalonada && simulacao.0.tick < estado_sincronia.falha_expira_tick;
    let (principal, debug) = texto_hud(
        &jogador,
        &simulacao,
        ApresentacaoHud {
            debug_aberto: debug_aberto.0,
            sucesso_recente,
            falha_recente,
            canal_tipo_interrompido: if canal_interrompido.ativo {
                Some(canal_interrompido.tipo)
            } else {
                None
            },
            bots: if modo_bots.0 {
                u32::try_from(BOTS_PEERS.len()).unwrap_or(0)
            } else {
                0
            },
        },
        peer.0,
    );
    for mut texto in &mut consultas.p0() {
        if **texto != principal {
            (**texto).clone_from(&principal);
        }
    }
    for mut texto in &mut consultas.p1() {
        if **texto != debug {
            (**texto).clone_from(&debug);
        }
    }
}

/// Peer da sinalização de sincronia: no conectado, o próprio peer do link;
/// no solo, o rodízio de scaffold (`1 -> 2`, depois `2 -> 1`).
fn alvo_sincronia(conectado: bool, peer_local: u64, proximo_scaffold: u64) -> u64 {
    if conectado {
        peer_local
    } else {
        proximo_scaffold
    }
}

/// `true` quando o peer entra na contagem de presença da ilha: no conectado
/// todos contam; no solo o scaffold `PEER_ALVO_TREINO` fica de fora.
fn conta_peer_na_presenca(peer_id: u64, conectado: bool) -> bool {
    conectado || peer_id != PEER_ALVO_TREINO
}

/// Rótulo do cabeçalho da moldura de peer: marca "você" no peer local atual.
fn rotulo_peer_moldura(moldura: u64, peer_local: u64) -> String {
    let papel = if moldura == peer_local {
        "você"
    } else {
        "peer"
    };
    format!("P{moldura} · {papel} (espelho)")
}

#[cfg(test)]
mod testes {
    use super::{
        alvo_sincronia, argumento_servidor_de, conta_peer_na_presenca, rotulo_peer_moldura,
    };

    fn args(partes: &[&str]) -> Vec<String> {
        partes.iter().map(|parte| (*parte).to_string()).collect()
    }

    #[test]
    fn peer_local_default_e_um() {
        assert_eq!(super::PeerLocal::default(), super::PeerLocal(1));
    }

    #[test]
    fn hash_modulo_aceita_as_duas_formas() {
        let h = |s: &[&str]| super::argumento_hash_modulo_de(&args(s));
        assert_eq!(h(&["--hash-modulo", "abc"]), Some("abc".to_owned()));
        assert_eq!(h(&["--hash-modulo=abc"]), Some("abc".to_owned()));
        assert_eq!(h(&["--bots", "--hash-modulo=abc"]), Some("abc".to_owned()));
        assert_eq!(h(&[]), None);
        assert_eq!(h(&["--hash-modulo"]), None);
        assert_eq!(h(&["--hash-modulo", "--bots"]), None);
        assert_eq!(h(&["--hash-modulo=--bots"]), None);
        assert_eq!(h(&["--hash-modulo="]), None);
    }

    #[test]
    fn sincronia_conectada_usa_o_peer_do_link_e_solo_rotaciona() {
        assert_eq!(alvo_sincronia(true, 2, 1), 2);
        assert_eq!(alvo_sincronia(false, 2, 1), 1);
        assert_eq!(alvo_sincronia(false, 2, 2), 2);
    }

    #[test]
    fn presenca_conectada_conta_e_solo_exclui_apenas_o_alvo() {
        assert!(!conta_peer_na_presenca(2, false));
        assert!(conta_peer_na_presenca(1, false));
        assert!(conta_peer_na_presenca(3, false));
        assert!(conta_peer_na_presenca(2, true));
        assert!(conta_peer_na_presenca(3, true));
    }

    #[test]
    fn rotulo_da_moldura_marca_voce_no_peer_local() {
        assert_eq!(rotulo_peer_moldura(2, 2), "P2 · você (espelho)");
        assert_eq!(rotulo_peer_moldura(1, 2), "P1 · peer (espelho)");
    }

    #[test]
    fn servidor_aceita_as_duas_formas() {
        assert!(argumento_servidor_de(&args(&["--servidor", "127.0.0.1:7777"])).is_some());
        assert!(argumento_servidor_de(&args(&["--servidor=127.0.0.1:7777"])).is_some());
        assert!(
            argumento_servidor_de(&args(&["--servidor", "127.0.0.1:7777", "--bots"])).is_some()
        );
    }

    #[test]
    fn servidor_recusa_formas_invalidas() {
        assert!(argumento_servidor_de(&args(&[])).is_none());
        assert!(argumento_servidor_de(&args(&["--minimizado"])).is_none());
        assert!(argumento_servidor_de(&args(&["--servidor"])).is_none());
        assert!(argumento_servidor_de(&args(&["--servidor", "nope"])).is_none());
        assert!(argumento_servidor_de(&args(&["--servidor=localhost:4000"])).is_none());
    }
}
