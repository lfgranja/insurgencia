//! Spike 005 (descartavel): compila um EffectAsset de aerossol de gas
//! (billboards, vida 3 s) contra bevy =0.20.1 + bevy_hanabi =0.20.0.
//! API copiada/adaptada do exemplo oficial do hanabi 0.20.0
//! `examples/demo/billboard.rs` (tag v0.20.0): ExprWriter, modifiers de
//! init, ParticleTextureModifier + OrientModifier(FaceCameraPosition) +
//! SizeOverLifetimeModifier, HanabiPlugin, EffectMaterial com slot de textura.
//! Tambem carrega o asset RON `gas-aerossol.effect` (formato confirmado na
//! fonte: EffectAssetLoader, extensao "effect") ao lado do efeito em codigo.
//! NAO adiciona hanabi ao Cargo do jogo.

use bevy::prelude::*;
use bevy_hanabi::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(bevy_hanabi::HanabiPlugin)
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut effects: ResMut<Assets<EffectAsset>>,
) {
    // Camera baixa olhando o aerossol (leitura do briefing 005: gas baixo).
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(4.0, 1.2, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        PointLight {
            intensity: 400_000.0,
            ..default()
        },
        Transform::from_xyz(3.0, 5.0, 3.0),
    ));

    let texture_handle: Handle<Image> = asset_server.load("radial.png");

    // Efeito em codigo: aerossol continuo de gas, vida 3 s (expulsao sincronia).
    let code_effect = effects.add(create_gas_aerosol());
    commands.spawn((
        Name::new("gas-aerossol-codigo"),
        ParticleEffect::new(code_effect),
        EffectMaterial {
            images: vec![texture_handle.clone()],
        },
    ));

    // Mesmo efeito como asset .effect (RON) ao lado, p/ provar o loader.
    let asset_effect: Handle<EffectAsset> = asset_server.load("gas-aerossol.effect");
    commands.spawn((
        Name::new("gas-aerossol-asset"),
        ParticleEffect::new(asset_effect),
        EffectMaterial {
            images: vec![texture_handle],
        },
        Transform::from_xyz(3.0, 0.0, 0.0),
    ));
    println!("SPIKE005 setup: gas-aerossol (codigo + gas-aerossol.effect) spawned");
}

fn create_gas_aerosol() -> EffectAsset {
    let writer = ExprWriter::new();

    let init_age = SetAttributeModifier::new(Attribute::AGE, writer.lit(0.0).expr());
    // Vida 3 s: casa com a duracao do gas de lagrimogeneo do sim (3 s).
    let init_lifetime = SetAttributeModifier::new(Attribute::LIFETIME, writer.lit(3.0).expr());

    // Nascimento baixo: circulo horizontal raio 2 m proximo do chao (y=0.15).
    let init_pos = SetPositionCircleModifier {
        center: writer.lit(Vec3::new(0.0, 0.15, 0.0)).expr(),
        axis: writer.lit(Vec3::Y).expr(),
        radius: writer.lit(2.0).expr(),
        dimension: ShapeDimension::Volume,
    };
    let init_vel = SetVelocityCircleModifier {
        center: writer.lit(Vec3::ZERO).expr(),
        axis: writer.lit(Vec3::Y).expr(),
        speed: (writer.lit(0.25) + writer.lit(0.15) * writer.rand(ScalarType::Float)).expr(),
    };

    // Cor branco-cinzento por particula (nunca verde "toxico", briefing 005 §2).
    let init_color = SetAttributeModifier::new(
        Attribute::COLOR,
        writer
            .rand(VectorType::VEC4F)
            .pack4x8unorm()
            .expr(),
    );
    // Rotacao no plano do billboard, guardada no atributo generico F32_0.
    let init_rotation = SetAttributeModifier::new(
        Attribute::F32_0,
        (writer.rand(ScalarType::Float) * writer.lit(std::f32::consts::TAU)).expr(),
    );
    let rotation_attr = writer.attr(Attribute::F32_0).expr();
    // Alpha cutoff oscilando no tempo (mesmo padrao do exemplo billboard).
    let alpha_cutoff =
        ((writer.time() * writer.lit(2.0)).sin() * writer.lit(0.3) + writer.lit(0.4)).expr();

    let mut module = writer.finish();
    module.add_texture_slot("color", SlotDimension::D2);

    EffectAsset::new(512, SpawnerSettings::rate(32.0.into()), module)
        .with_name("gas-aerossol")
        .with_alpha_mode(bevy_hanabi::AlphaMode::Mask(alpha_cutoff))
        .init(init_pos)
        .init(init_vel)
        .init(init_age)
        .init(init_lifetime)
        .init(init_rotation)
        .init(init_color)
        .render(ParticleTextureModifier {
            texture_slot: 0,
            sample_mapping: ImageSampleMapping::ModulateOpacityFromR,
        })
        .render(OrientModifier {
            mode: OrientMode::FaceCameraPosition,
            rotation: Some(rotation_attr),
        })
        .render(SizeOverLifetimeModifier {
            gradient: bevy_hanabi::Gradient::constant([0.2; 3].into()),
            screen_space_size: false,
        })
}
