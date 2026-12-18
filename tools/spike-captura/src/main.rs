//! Spike 006 (descartavel): captura headless de frames via Screenshot.
//! Padrao adaptado do exemplo oficial 0.20.1
//! `externally_driven_headless_renderer` + `window/screenshot.rs`:
//! render target em Image (aqui 1920x1080), camera sem janela
//! (primary_window: None, ExitCondition::DontExit, WinitPlugin desabilitado),
//! loop manual SubApps::update + RenderDevice::poll(PollType::Wait) p/
//! drenar o readback, Screenshot::image(target) + save_to_disk(path).
//! Nao copia o exemplo cegamente: resolucao do briefing (1080p), cena
//! proprio (boneco de caixas + chao), contagem/tempo por frame impressos.

use std::time::Instant;

use bevy::{
    app::SubApps,
    asset::RenderAssetUsages,
    camera::RenderTarget,
    diagnostic::FrameCount,
    image::Image,
    prelude::*,
    render::{
        render_resource::{PollType, TextureFormat},
        renderer::RenderDevice,
        view::screenshot::{save_to_disk, Screenshot},
        RenderPlugin,
    },
    window::ExitCondition,
    winit::WinitPlugin,
};

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;
const FRAMES: u32 = 5;

fn main() {
    let started = Instant::now();
    let out_dir = std::env::var("SPIKE_OUT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_default());
    let _ = std::fs::create_dir_all(&out_dir);
    println!("SPIKE006 out_dir={} {}x{}", out_dir.display(), WIDTH, HEIGHT);

    let mut app = App::new();
    let render_plugin = RenderPlugin {
        synchronous_pipeline_compilation: true,
        ..default()
    };
    let window_plugin = WindowPlugin {
        primary_window: None,
        exit_condition: ExitCondition::DontExit,
        ..default()
    };
    app.add_plugins(
        DefaultPlugins
            .set(window_plugin)
            .set(render_plugin)
            .disable::<WinitPlugin>(),
    )
    .add_systems(Startup, spawn_test_scene)
    .add_systems(Update, update_camera);
    app.finish();
    app.cleanup();
    let mut sub = std::mem::take(app.sub_apps_mut());
    let mut wrapper = Wrapper(sub);

    let target = wrapper.new_render_target(WIDTH, HEIGHT);
    wrapper.spawn_camera(target.clone());

    let mut frame_times_ms = Vec::new();
    for i in 0..FRAMES {
        let t0 = Instant::now();
        let path = out_dir.join(format!("frame-{i:03}.png"));
        wrapper.screenshot(&target, &path);
        wrapper.update();
        let ms = t0.elapsed().as_millis();
        frame_times_ms.push(ms);
        println!("SPIKE006 frame={} screenshot_pedido={} pump_ms={}", i, path.display(), ms);
    }
    // Frames extras p/ o readback assincrono gravar em disco.
    for _ in 0..3 {
        wrapper.update();
    }
    // frame.png = copia do primeiro frame (entregavel do spike).
    let first = out_dir.join("frame-000.png");
    let canonical = out_dir.join("frame.png");
    match std::fs::copy(&first, &canonical) {
        Ok(n) => println!("SPIKE006 frame_png_copia_bytes={} de={}", n, first.display()),
        Err(e) => println!("SPIKE006 frame_png_copia FALHOU erro={e}"),
    }
    let sum: u128 = frame_times_ms.iter().sum();
    println!(
        "SPIKE006_VERDICT frames={} media_ms_por_frame={:.1} total_ms={}",
        FRAMES,
        sum as f64 / FRAMES as f64,
        started.elapsed().as_millis()
    );
}

struct Wrapper(SubApps);

impl Wrapper {
    fn new_render_target(&mut self, width: u32, height: u32) -> RenderTarget {
        let mut target =
            Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
        target.asset_usage = RenderAssetUsages::RENDER_WORLD;
        self.0
            .main
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(target)
            .into()
    }

    fn spawn_camera(&mut self, target: RenderTarget) -> Entity {
        self.0
            .main
            .world_mut()
            .spawn((Camera3d::default(), target, Transform::IDENTITY))
            .id()
    }

    fn update(&mut self) {
        self.0.update();
        let _ = self
            .0
            .main
            .world()
            .resource::<RenderDevice>()
            .wgpu_device()
            .poll(PollType::Wait {
                submission_index: None,
                timeout: None,
            });
    }

    fn screenshot(&mut self, target: &RenderTarget, path: &std::path::Path) {
        let image = target.as_image().expect("render target sem imagem");
        self.0
            .main
            .world_mut()
            .spawn(Screenshot::image(image.clone()))
            .observe(save_to_disk(path.to_path_buf()));
    }
}

fn spawn_test_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Chao circular.
    commands.spawn((
        Mesh3d(meshes.add(Circle::new(6.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.3, 0.5, 0.3))),
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    ));
    // Boneco de caixas: pernas+tronco+cabeca (cena procedural minima).
    for (y, size, color) in [
        (0.45f32, Vec3::new(0.7, 0.9, 0.4), Color::srgb(0.55, 0.35, 0.25)),
        (1.35, Vec3::new(0.9, 0.8, 0.5), Color::srgb(0.4, 0.4, 0.55)),
        (2.05, Vec3::new(0.5, 0.5, 0.5), Color::srgb(0.85, 0.7, 0.55)),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
            MeshMaterial3d(materials.add(color)),
            Transform::from_xyz(0.0, y, 0.0),
        ));
    }
    commands.spawn((
        PointLight {
            intensity: 400_000.0,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));
}

fn update_camera(mut camera: Query<&mut Transform, With<Camera>>, frame_count: Res<FrameCount>) {
    for mut t in camera.iter_mut() {
        let (s, c) = (frame_count.0 as f32 * 0.3).sin_cos();
        *t = Transform::from_xyz(s * 10.0, 4.5, c * 10.0).looking_at(Vec3::ZERO, Vec3::Y);
    }
}
