//! Spike 004 (descartavel): carrega boneco-teste.glb via
//! GltfAssetLabel::Scene(0) + Animation(0) no pin bevy =0.20.1, SEM janela.
//! Padrao headless adaptado do exemplo oficial 0.20.1
//! `externally_driven_headless_renderer` (SubApps + pump manual + poll)
//! combinado ao padrao de spawn do exemplo oficial `animated_mesh.rs`
//! (WorldAssetRoot + AnimationGraph::from_clip + observer WorldInstanceReady).
//! NAO e o cliente do jogo; nao toca em crates/sim.

use std::time::Instant;

use bevy::{
    asset::LoadState,
    prelude::*,
    render::{render_resource::PollType, renderer::RenderDevice, RenderPlugin},
    window::ExitCondition,
    winit::WinitPlugin,
    world_serialization::{WorldAsset, WorldInstanceReady},
};

const GLTF_PATH: &str = "boneco-teste.glb";
const MAX_FRAMES: u32 = 600;

#[derive(Component)]
struct AnimationToPlay {
    graph_handle: Handle<AnimationGraph>,
    index: AnimationNodeIndex,
}

#[derive(Resource, Default)]
struct SpikeState {
    scene_ready: bool,
    player_found: bool,
    player_entity: Option<Entity>,
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let (graph, index) = AnimationGraph::from_clip(
        asset_server.load(GltfAssetLabel::Animation(0).from_asset(GLTF_PATH)),
    );
    let graph_handle = graphs.add(graph);
    let mesh_scene =
        WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(GLTF_PATH)));
    commands
        .spawn((
            AnimationToPlay {
                graph_handle,
                index,
            },
            mesh_scene,
            Transform::from_xyz(0.0, 0.0, 0.0),
        ))
        .observe(on_scene_ready);
    // Camera/luz nao sao necessarias p/ provar carga+spawn; mantidas fora
    // para o spike nao depender de renderizacao de janela.
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(2.0, 4.0, 2.0),
    ));
}

fn on_scene_ready(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    animations_to_play: Query<&AnimationToPlay>,
    mut players: Query<&mut AnimationPlayer>,
    mut state: ResMut<SpikeState>,
) {
    state.scene_ready = true;
    println!("SPIKE004 WorldInstanceReady entity={:?}", ready.entity);
    if let Ok(anim) = animations_to_play.get(ready.entity) {
        for child in children.iter_descendants(ready.entity) {
            if let Ok(mut player) = players.get_mut(child) {
                state.player_found = true;
                state.player_entity = Some(child);
                player.play(anim.index).repeat();
                commands
                    .entity(child)
                    .insert(AnimationGraphHandle(anim.graph_handle.clone()));
                println!(
                    "SPIKE004 AnimationPlayer encontrado em {:?}; clipe idle_teste tocando (repeat)",
                    child
                );
            }
        }
    }
}

fn main() {
    let started = Instant::now();
    precheck_glb_file();

    let render_plugin = RenderPlugin {
        synchronous_pipeline_compilation: true,
        ..default()
    };
    let window_plugin = WindowPlugin {
        primary_window: None,
        exit_condition: ExitCondition::DontExit,
        ..default()
    };

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(window_plugin)
            .set(render_plugin)
            .disable::<WinitPlugin>(),
    )
    .init_resource::<SpikeState>()
    .add_systems(Startup, setup);

    app.finish();
    app.cleanup();
    let mut sub = std::mem::take(app.sub_apps_mut());

    // Handles p/ consultar o estado de carga (mesma carga de setup).
    // Criados apos finish(): so entao o AssetServer existe no world.
    // O sistema Startup (setup) ainda nao rodou: load() deduplica por path.
    let scene_handle: Handle<WorldAsset> = sub
        .main
        .world()
        .resource::<AssetServer>()
        .load(GltfAssetLabel::Scene(0).from_asset(GLTF_PATH));
    let anim_handle: Handle<AnimationClip> = sub
        .main
        .world()
        .resource::<AssetServer>()
        .load(GltfAssetLabel::Animation(0).from_asset(GLTF_PATH));

    let mut loaded_scene = false;
    let mut loaded_anim = false;
    let mut failed = false;
    let mut frame = 0u32;
    while frame < MAX_FRAMES {
        sub.update();
        let _ = sub
            .main
            .world()
            .resource::<RenderDevice>()
            .wgpu_device()
            .poll(PollType::Wait {
                submission_index: None,
                timeout: None,
            });
        frame += 1;
        {
            let server = sub.main.world().resource::<AssetServer>();
            match server.get_load_state(scene_handle.id()) {
                Some(LoadState::Loaded) => loaded_scene = true,
                Some(LoadState::Failed(_)) => failed = true,
                _ => {}
            }
            match server.get_load_state(anim_handle.id()) {
                Some(LoadState::Loaded) => loaded_anim = true,
                Some(LoadState::Failed(_)) => failed = true,
                _ => {}
            }
        }
        let (ready, player) = {
            let st = sub.main.world().resource::<SpikeState>();
            (st.scene_ready, st.player_found)
        };
        if frame % 60 == 0 {
            println!(
                "SPIKE004 frame={} scene_loaded={} anim0_loaded={} world_ready={} player={} elapsed_ms={}",
                frame,
                loaded_scene,
                loaded_anim,
                ready,
                player,
                started.elapsed().as_millis()
            );
        }
        if ready && player && loaded_scene && loaded_anim {
            break;
        }
        if failed && frame > 120 {
            break;
        }
    }
    let (ready, player) = {
        let st = sub.main.world().resource::<SpikeState>();
        (st.scene_ready, st.player_found)
    };
    println!(
        "SPIKE004_VERDICT scene0_loaded={} animation0_loaded={} world_instance_ready={} animation_player={} frames={} elapsed_ms={}",
        loaded_scene,
        loaded_anim,
        ready,
        player,
        frame,
        started.elapsed().as_millis()
    );
    if !(loaded_scene && loaded_anim && ready && player) {
        println!("SPIKE004_VERDICT_RESULT FAIL");
        std::process::exit(1);
    }
    println!("SPIKE004_VERDICT_RESULT PASS");
}

/// Le o GLB direto do disco (independe da raiz de assets do AssetServer):
/// prova magic/versao/tamanho antes da carga Bevy.
fn precheck_glb_file() {
    let candidates = [
        std::path::PathBuf::from(GLTF_PATH),
        std::path::PathBuf::from("assets").join(GLTF_PATH),
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(GLTF_PATH),
    ];
    for path in &candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let le32 = |slice: &[u8]| -> u32 {
                u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]])
            };
            let magic_ok = bytes.len() >= 12 && le32(&bytes[0..4]) == 0x4654_6C67;
            let version = if bytes.len() >= 12 { le32(&bytes[4..8]) } else { 0 };
            println!(
                "SPIKE004 precheck path={} bytes={} glb_magic={} version={}",
                path.display(),
                bytes.len(),
                magic_ok,
                version
            );
            return;
        }
    }
    println!("SPIKE004 precheck FAIL nenhum caminho encontrado: {candidates:?}");
}
