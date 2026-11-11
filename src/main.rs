//! BLACKSITE: OVERDRIVE - an endless procedural retro arcade FPS built on Bevy.

mod assets;
mod audio;
mod bot;
mod core;
mod director;
mod doors;
mod enemy;
mod fx;
mod item_sprites;
mod level;
mod pickups;
mod player;
mod progression;
mod projectile;
mod props;
mod render;
mod shop;
mod spatial;
mod sprite;
mod ui;
mod weapons;

use bevy::core_pipeline::bloom::Bloom;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::render::settings::{RenderCreation, WgpuSettings};
use bevy::render::RenderPlugin as BevyRenderPlugin;
use bevy::window::PresentMode;

use crate::core::{
    playing, AppState, Boot, BotMode, CameraFx, Explode, GameCamera, Hit, Kill, Noise, Phase,
    PlaySfx, PlayerHit, RunStats, Settings, Sim, Vitals,
};
use crate::render::Ps2PostSettings;

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Camera {
            hdr: true,
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: 95f32.to_radians(),
            near: 0.05,
            far: 110.0,
            ..default()
        }),
        Msaa::Off,
        Tonemapping::TonyMcMapface,
        Bloom {
            intensity: 0.06,
            ..Bloom::NATURAL
        },
        DistanceFog {
            color: Color::srgb(0.4, 0.42, 0.38),
            falloff: FogFalloff::Linear {
                start: 42.0,
                end: 78.0,
            },
            ..default()
        },
        Ps2PostSettings::default(),
        Transform::from_xyz(0.0, 1.65, 0.0),
        GameCamera,
    ));
}

fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "BLACKSITE: OVERDRIVE".into(),
                    resolution: (1280.0_f32, 720.0_f32).into(),
                    present_mode: PresentMode::AutoVsync,
                    ..default()
                }),
                ..default()
            })
            .set(BevyRenderPlugin {
                render_creation: RenderCreation::Automatic(WgpuSettings {
                    power_preference: bevy::render::settings::PowerPreference::HighPerformance,
                    ..default()
                }),
                ..default()
            }),
    )
    .insert_resource(ClearColor(Color::srgb(0.38, 0.4, 0.36)))
    .init_state::<AppState>()
    .add_sub_state::<Phase>()
    .init_resource::<Settings>()
    .init_resource::<Vitals>()
    .init_resource::<RunStats>()
    .init_resource::<CameraFx>()
    .add_event::<Hit>()
    .add_event::<PlayerHit>()
    .add_event::<Explode>()
    .add_event::<Kill>()
    .add_event::<PlaySfx>()
    .add_event::<Noise>()
    .configure_sets(Update, Boot::Generate.before(Boot::Recycle))
    .configure_sets(Update, Boot::Recycle.before(Sim::Input))
    .configure_sets(
        Update,
        (
            Sim::Input,
            Sim::Move,
            Sim::Combat,
            Sim::Resolve,
            Sim::Fx,
            Sim::Camera,
        )
            .chain()
            .run_if(playing),
    )
    .add_systems(Startup, (assets::setup_assets, spawn_camera))
    .add_plugins((
        render::RenderPlugin,
        audio::AudioPlugin,
        fx::FxPlugin,
        sprite::SpritePlugin,
        item_sprites::ItemSpritePlugin,
    ))
    .add_plugins((
        player::PlayerPlugin,
        weapons::WeaponPlugin,
        enemy::EnemyPlugin,
        projectile::ProjectilePlugin,
        props::PropPlugin,
        doors::DoorPlugin,
        pickups::PickupPlugin,
        shop::ShopPlugin,
        progression::ProgressionPlugin,
        director::DirectorPlugin,
        ui::UiPlugin,
    ));

    if std::env::var("BLACKSITE_BOT").is_ok() {
        app.insert_resource(BotMode {
            god: std::env::var("BLACKSITE_GOD").is_ok(),
        })
        .add_plugins(bot::BotPlugin);
    }
    app.run();
}
