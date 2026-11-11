//! Autoplay test bot (enabled with `BLACKSITE_BOT=1`) used to smoke-test the game loop.
//!
//! Environment variables: `BLACKSITE_GOD=1` makes the bot unkillable, `BLACKSITE_SECS` sets how long to
//! run before exiting, and `BLACKSITE_SHOTS=<dir>` saves periodic screenshots into that directory.

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use rand::Rng;

use crate::core::{horizontal, AppState, Phase, Player, PlayerInput, RunStats, Sim, Vitals};
use crate::director::FloorState;
use crate::enemy::Enemy;
use crate::level::{cell_center, cell_of, Level};
use crate::progression::Progress;
use crate::weapons::{Arsenal, WeaponKind};

#[derive(Default)]
struct BotState {
    field: Vec<u16>,
    goal: (i32, i32),
    refresh: f32,
    last_pos: Vec3,
    stuck_check: f32,
    jitter: f32,
    jitter_dir: f32,
    strafe: f32,
    strafe_t: f32,
    fire_toggle: bool,
    swap_t: f32,
    action_t: f32,
    /// Cycles punch / charge / saw for viewmodel smoke shots.
    view_demo_t: f32,
    view_demo_phase: u8,
}

fn wrap(mut a: f32) -> f32 {
    while a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    }
    while a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

#[allow(clippy::too_many_arguments)]
fn bot_input(
    time: Res<Time>,
    level: Res<Level>,
    floor: Res<FloorState>,
    arsenal: Res<Arsenal>,
    mut input: ResMut<PlayerInput>,
    mut st: Local<BotState>,
    player: Query<(&Transform, &Player)>,
    enemies: Query<(&Transform, &Enemy)>,
) {
    let Ok((ptf, pl)) = player.single() else {
        return;
    };
    let dt = time.delta_secs();
    let mut rng = rand::thread_rng();
    let pos = ptf.translation;
    let eye = pl.eye_pos(pos);
    *input = PlayerInput::default();

    st.strafe_t -= dt;
    if st.strafe_t <= 0.0 {
        st.strafe = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
        st.strafe_t = rng.gen_range(0.6..1.8);
    }
    st.swap_t -= dt;
    st.action_t -= dt;
    st.jitter = (st.jitter - dt).max(0.0);

    // Nearest visible enemy.
    let mut best: Option<(f32, Vec3)> = None;
    for (tf, en) in &enemies {
        let chest = tf.translation + Vec3::Y * en.height * 0.7;
        let d = chest.distance(eye);
        if d < 50.0 && best.is_none_or(|(bd, _)| d < bd) && level.los(eye, chest) {
            best = Some((d, chest));
        }
    }

    let mut desired_yaw = pl.yaw;
    let mut desired_pitch = 0.0;
    let mut forward = 0.0;
    let mut side = 0.0;

    if let Some((dist, target)) = best {
        let d = target - eye;
        desired_yaw = (-d.x).atan2(-d.z);
        desired_pitch = (d.y / d.length().max(0.01)).asin();
        forward = if dist > 14.0 {
            1.0
        } else if dist < 6.0 {
            -0.6
        } else {
            0.2
        };
        side = st.strafe;
        let aim_err = wrap(pl.yaw - desired_yaw).abs() + (pl.pitch - desired_pitch).abs();
        input.fire_held = aim_err < 0.12;
        st.fire_toggle = !st.fire_toggle;
        input.fire_pressed = input.fire_held && st.fire_toggle;
        if dist < 2.8 {
            // Alternate punch vs chainsaw so viewmodels get smoke coverage.
            if st.fire_toggle {
                input.melee = true;
                input.melee_held = true;
                input.melee_released = true;
            } else {
                input.chainsaw_held = true;
            }
        } else if dist < 5.5 && rng.gen_bool(0.35) {
            // Charge the hold-F fist blast from mid range.
            input.melee_held = true;
        }
        if dist > 5.0 && dist < 22.0 && rng.gen_bool(0.012) {
            input.throw_grenade_held = true;
            input.throw_grenade_released = true;
        }
        if st.action_t <= 0.0 {
            match rng.gen_range(0..4) {
                0 => input.jump_pressed = true,
                1 => input.slide_pressed = true,
                2 => input.dash = true,
                _ => {}
            }
            st.action_t = rng.gen_range(0.8..2.5);
        }
        input.jump_held = input.jump_pressed;
    } else {
        // Navigate to the exit if open, otherwise to the nearest enemy anywhere.
        let goal_pos = if floor.exit_open {
            Some(floor.exit_pos)
        } else {
            enemies
                .iter()
                .map(|(t, _)| t.translation)
                .min_by(|a, b| a.distance(pos).total_cmp(&b.distance(pos)))
                .or(Some(floor.exit_pos))
        };
        if let Some(g) = goal_pos {
            let cell = cell_of(g);
            st.refresh -= dt;
            if cell != st.goal || st.refresh <= 0.0 || st.field.is_empty() {
                st.goal = cell;
                st.refresh = 0.7;
                st.field = level.flow_field(cell);
            }
            let from = cell_of(pos);
            let next = level
                .flow_step(&st.field, from)
                .map(|(x, z)| cell_center(x, z))
                .unwrap_or(g);
            let mut d = horizontal(next - pos);
            if d.length() < 0.3 {
                d = horizontal(g - pos);
            }
            desired_yaw = (-d.x).atan2(-d.z);
            forward = 1.0;
            input.sprint = true;
            if st.action_t <= 0.0 {
                input.slide_pressed =
                    pl.grounded && horizontal(pl.vel).length() > 8.0 && rng.gen_bool(0.3);
                st.action_t = rng.gen_range(1.5..4.0);
            }
        }
    }

    // Unstick.
    st.stuck_check += dt;
    if st.stuck_check > 1.2 {
        if horizontal(pos - st.last_pos).length() < 0.8 && best.is_none() {
            st.jitter = 0.7;
            st.jitter_dir = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
        }
        st.last_pos = pos;
        st.stuck_check = 0.0;
    }
    if st.jitter > 0.0 {
        side = st.jitter_dir;
        input.jump_held = true;
        input.jump_pressed = st.jitter > 0.65;
        input.dash = st.jitter > 0.69;
    }

    let k = 1.0 - (-14.0 * dt).exp();
    input.look.x = wrap(pl.yaw - desired_yaw) * k;
    input.look.y = (pl.pitch - desired_pitch) * k;
    input.axis = Vec2::new(side, forward);
    input.slide_held = pl.slide_t > 0.2 && false;

    if st.swap_t <= 0.0 {
        st.swap_t = rng.gen_range(6.0..12.0);
        let owned_families: Vec<usize> = (0..4)
            .filter(|&fam| {
                WeaponKind::ALL.iter().any(|k| {
                    k.family().key() == fam
                        && arsenal.slots[k.index()].owned
                        && arsenal.slots[k.index()].ammo > 0
                })
            })
            .collect();
        if !owned_families.is_empty() {
            input.select = Some(owned_families[rng.gen_range(0..owned_families.len())]);
        }
    }
    let slot = arsenal.slots[arsenal.current];
    if slot.ammo == 0 {
        input.select = Some(0);
    } else if best.is_some() && slot.ammo < 8 {
        input.chainsaw_held = true;
    }

    // When screenshotting, cycle fist charge / punch / saw so shots catch viewmodels.
    if std::env::var_os("BLACKSITE_SHOTS").is_some() {
        st.view_demo_t -= dt;
        if st.view_demo_t <= 0.0 {
            st.view_demo_phase = (st.view_demo_phase + 1) % 3;
            st.view_demo_t = match st.view_demo_phase {
                0 => 1.4,  // hold-F charge
                1 => 0.55, // punch release
                _ => 1.2,  // chainsaw
            };
        }
        match st.view_demo_phase {
            0 => input.melee_held = true,
            1 => {
                input.melee = true;
                input.melee_held = false;
                input.melee_released = true;
            }
            _ => input.chainsaw_held = true,
        }
    }
}

fn bot_menu(time: Res<Time>, mut next: ResMut<NextState<AppState>>) {
    if time.elapsed_secs() > 2.0 {
        next.set(AppState::Run);
    }
}

#[allow(clippy::too_many_arguments)]
fn bot_report(
    mut commands: Commands,
    time: Res<Time>,
    stats: Res<RunStats>,
    vitals: Res<Vitals>,
    progress: Res<Progress>,
    phase: Option<Res<State<Phase>>>,
    state: Res<State<AppState>>,
    enemies: Query<&Enemy>,
    mut exit: EventWriter<AppExit>,
    mut next_report: Local<f32>,
    mut shots: Local<usize>,
) {
    let now = time.elapsed_secs();
    let limit: f32 = std::env::var("BLACKSITE_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(60.0);
    if let Ok(dir) = std::env::var("BLACKSITE_SHOTS") {
        let marks = [
            1.0, 3.5, 4.8, 6.2, 7.5, 9.0, 11.0, 12.5, 20.0, 30.0, 45.0, 60.0,
        ];
        if *shots < marks.len() && now > marks[*shots] {
            let path = format!("{dir}/shot_{:02}.png", *shots);
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
            *shots += 1;
        }
    }
    if now >= *next_report {
        *next_report = now + 3.0;
        println!(
            "[BOT] t={:.0}s fps={:.0} state={:?} phase={:?} floor={} hp={:.0} lvl={} kills={} score={} enemies={}",
            now,
            1.0 / time.delta_secs().max(0.0001),
            state.get(),
            phase.map(|p| *p.get()),
            stats.floor,
            vitals.hp,
            progress.level,
            stats.kills,
            stats.score,
            enemies.iter().count(),
        );
    }
    if now > limit {
        println!(
            "[BOT] FINISHED floors={} kills={} score={} level={} time={:.0}",
            stats.floor, stats.kills, stats.score, progress.level, stats.time
        );
        exit.write(AppExit::Success);
    }
}

pub struct BotPlugin;

impl Plugin for BotPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, bot_input.in_set(Sim::Input))
            .add_systems(Update, bot_menu.run_if(in_state(AppState::Menu)))
            .add_systems(Update, bot_report);
    }
}
