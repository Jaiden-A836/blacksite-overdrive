//! Run lifecycle and the "director": builds each floor, escalates arena
//! fights, and opens the exit portal once enough of the floor is cleared.

mod build;
mod encounters;
mod lifecycle;
mod lighting;

use bevy::prelude::*;

use crate::assets::glow;
use crate::audio::Sfx;
use crate::core::{horizontal, AppState, Boot, CameraFx, Phase, PlaySfx, Player, RunStats, Sim};
use crate::enemy::{Enemy, EnemySpawner};
use crate::fx::Fx;
use crate::level::{Level, RoomKind};
use crate::progression::Progress;

use encounters::Wave;

/// Share of a floor's enemies that must die before the exit unlocks.
const CLEAR_FRACTION: f32 = 0.55;
pub const PORTAL_OPEN_COLOR: Color = Color::srgb(0.2, 1.0, 0.4);

/// Set to request a fresh floor to be generated next frame.
#[derive(Resource, Default)]
pub struct GenRequest(pub bool);

#[derive(Resource)]
pub struct RunSeed {
    pub seed: u64,
    pub theme_offset: usize,
}

#[derive(Resource, Default)]
pub struct FloorState {
    /// Enemies spawned on this floor so far, including arena waves.
    pub total: u32,
    pub exit_open: bool,
    pub exit_pos: Vec3,
    /// Per-room flag: the arena ambush has triggered.
    pub ambush_done: Vec<bool>,
    /// Per-room flag: the reinforcement wave has triggered.
    pub wave2_done: Vec<bool>,
    pub transition_t: f32,
    pub is_shop: bool,
    /// Next floor index that becomes a shop (re-rolled after each visit).
    pub next_shop_floor: u32,
}

impl FloorState {
    /// Kills required before the exit unlocks.
    pub fn kills_needed(&self) -> u32 {
        (self.total as f32 * CLEAR_FRACTION).ceil() as u32
    }
}

#[derive(Component)]
pub struct ExitPortal;

#[derive(Component)]
pub(crate) struct PortalRing;

/// Exit unlocking, arena ambushes and the walk-into-portal transition.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn floor_logic(
    time: Res<Time>,
    level: Res<Level>,
    stats: Res<RunStats>,
    progress: Res<Progress>,
    mut spawner: EnemySpawner,
    mut fx: Fx,
    mut floor: ResMut<FloorState>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    mut next_phase: ResMut<NextState<Phase>>,
    mut player: Query<(&Transform, &mut Player)>,
    enemies: Query<&Enemy>,
    mut rings: Query<
        (&mut Transform, &mut MeshMaterial3d<StandardMaterial>),
        (With<PortalRing>, Without<Player>),
    >,
) {
    let Ok((ptf, mut pl)) = player.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    let alive = enemies.iter().count() as u32;
    let dead = floor.total.saturating_sub(alive);
    if !floor.exit_open && dead >= floor.kills_needed() {
        floor.exit_open = true;
        cam_fx.say("EXIT UNLOCKED");
        sfx.write(PlaySfx::ui(Sfx::PortalOpen));
        let open = glow(&mut spawner.materials, PORTAL_OPEN_COLOR);
        for (_, mut material) in &mut rings {
            material.0 = open.clone();
        }
    }
    for (i, (mut tf, _)) in rings.iter_mut().enumerate() {
        let i = i as f32;
        tf.rotate_y(dt * (1.0 + i));
        tf.translation.y = 0.2 + i * 0.9 + (t * 2.0 + i).sin() * 0.08;
    }

    // Arenas ambush on entry, then send reinforcements once the room is cleared.
    let arena = level
        .room_at(ptf.translation)
        .filter(|&i| level.rooms[i].kind == RoomKind::Arena);
    if let Some(room) = arena {
        let wave = if !floor.ambush_done[room] {
            floor.ambush_done[room] = true;
            Some((Wave::Ambush, "AMBUSH!"))
        } else if !floor.wave2_done[room] && !enemies.iter().any(|e| e.room == room) {
            floor.wave2_done[room] = true;
            Some((Wave::Reinforcements, "REINFORCEMENTS!"))
        } else {
            None
        };
        if let Some((wave, banner)) = wave {
            cam_fx.say(banner);
            let difficulty = encounters::difficulty(&stats, &progress);
            floor.total += encounters::spawn_arena_wave(
                &mut spawner,
                &mut fx,
                &level,
                room,
                difficulty,
                ptf.translation,
                wave,
            );
        }
    }

    if floor.exit_open && horizontal(ptf.translation - floor.exit_pos).length() < 2.0 {
        pl.halt();
        floor.transition_t = 0.0;
        next_phase.set(Phase::Transition);
    }
}

pub struct DirectorPlugin;

impl Plugin for DirectorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GenRequest>()
            .init_resource::<FloorState>()
            .insert_resource(AmbientLight {
                color: Color::srgb(0.82, 0.82, 0.76),
                brightness: 1_050.0,
                ..default()
            })
            .add_systems(OnEnter(AppState::Run), lifecycle::reset_run)
            .add_systems(OnExit(AppState::Run), lifecycle::cleanup_run)
            .add_systems(OnEnter(AppState::Restart), lifecycle::to_restart)
            .add_systems(
                Update,
                build::generate_floor
                    .run_if(in_state(AppState::Run))
                    .in_set(Boot::Generate),
            )
            .add_systems(Update, floor_logic.in_set(Sim::Resolve))
            .add_systems(
                Update,
                lifecycle::transition_tick.run_if(in_state(Phase::Transition)),
            );
    }
}
