//! Enemy archetypes, AI, damage handling and corpses.

mod ai;
mod combat;
mod model;
mod spawn;
mod spec;
mod sprite;

pub use spawn::spawn_enemy;
pub use spec::kind_name;
pub use sprite::EnemySprites;

use std::collections::VecDeque;

use bevy::prelude::*;

use crate::core::{EnemyKind, Sim};

#[derive(Component)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub elite: bool,
    pub hp: f32,
    pub max_hp: f32,
    pub dmg_scale: f32,
    pub awake: bool,
    pub vel: Vec3,
    pub attack_cd: f32,
    pub burst_left: u32,
    pub burst_t: f32,
    pub windup: f32,
    pub strafe: f32,
    pub strafe_t: f32,
    pub stagger: f32,
    pub flash: f32,
    pub slide_cd: f32,
    pub room: usize,
    pub model: Entity,
    pub mat: Handle<StandardMaterial>,
    pub base: Color,
    pub los: bool,
    pub los_t: f32,
    pub laser: Option<Entity>,
    pub anim: f32,
    pub radius: f32,
    pub height: f32,
    pub speed: f32,
    pub lunge: f32,
    pub lunge_cd: f32,
    pub beep: f32,
    pub scale: f32,
    pub hover: bool,
    /// Wall/ceiling climber locomotion.
    pub crawl: bool,
}

#[derive(Component)]
pub struct Corpse {
    pub vel: Vec3,
    pub spin: Vec3,
    pub life: f32,
}

#[derive(Component)]
pub(crate) struct Model;

#[derive(Resource, Default)]
pub struct PlayerField {
    pub data: Vec<u16>,
    pub cell: (i32, i32),
    pub timer: f32,
    pub queue: VecDeque<(i32, i32)>,
}

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerField>()
            .add_systems(Startup, sprite::setup_enemy_sprites)
            .add_systems(
                Update,
                (ai::update_field, ai::enemy_ai, ai::enemy_separation)
                    .chain()
                    .in_set(Sim::Combat),
            )
            .add_systems(
                Update,
                (combat::enemy_hits, combat::corpse_update).in_set(Sim::Resolve),
            )
            .add_systems(Update, combat::enemy_visuals.in_set(Sim::Fx));
    }
}
