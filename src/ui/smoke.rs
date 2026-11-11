//! Scripted smoke runs driven by environment variables. Each one steers the
//! game into a specific scene, optionally saves screenshots, then exits.

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::window::PrimaryWindow;

use super::debug::{open_debug, DebugUi};
use crate::core::{AppState, BotMode, DebugCheats, Player, RunStats};
use crate::director::FloorState;
use crate::doors::Door;
use crate::level::{cell_center, Level};
use crate::shop::ShopTerminal;

fn enabled(var: &str) -> bool {
    std::env::var(var).is_ok()
}

/// Run length from `BLACKSITE_SECS`, or `default` seconds.
fn time_limit(default: f32) -> f32 {
    std::env::var("BLACKSITE_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

/// Save `<prefix>_NN.png` into `BLACKSITE_SHOTS` as each time mark passes.
fn capture_shots(
    commands: &mut Commands,
    time: &Time,
    taken: &mut usize,
    prefix: &str,
    marks: &[f32],
) {
    let Ok(dir) = std::env::var("BLACKSITE_SHOTS") else {
        return;
    };
    if marks
        .get(*taken)
        .is_some_and(|&mark| time.elapsed_secs() > mark)
    {
        let path = format!("{dir}/{prefix}_{:02}.png", *taken);
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
        *taken += 1;
    }
}

/// Auto-enter a shop floor and capture proof shots when `BLACKSITE_SHOP=1`.
#[allow(clippy::too_many_arguments)]
pub(super) fn shop_smoke(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<State<AppState>>,
    floor: Option<Res<FloorState>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    terminals: Query<&Transform, (With<ShopTerminal>, Without<Player>)>,
    mut player: Query<(&mut Transform, &mut Player), Without<ShopTerminal>>,
    bot: Option<Res<BotMode>>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: EventWriter<AppExit>,
    mut shots: Local<usize>,
    mut logged: Local<bool>,
    mut faced: Local<bool>,
) {
    if !enabled("BLACKSITE_SHOP") {
        return;
    }
    // Bot already drives the menu; this path is for mouse-lock verification without BotMode.
    if bot.is_none() && *state.get() == AppState::Menu && time.elapsed_secs() > 1.2 {
        next.set(AppState::Run);
    }
    let Some(floor) = floor else {
        return;
    };
    if !floor.is_shop {
        return;
    }
    if !*faced {
        if let (Ok((mut ptf, mut pl)), Ok(term)) = (player.single_mut(), terminals.single()) {
            // Stand beyond the stock row so CRT + pedestals share the view.
            let stand = term.translation + Vec3::new(0.0, 0.0, 8.5);
            ptf.translation.x = stand.x;
            ptf.translation.z = stand.z;
            let d = term.translation - ptf.translation;
            pl.yaw = (-d.x).atan2(-d.z);
            pl.pitch = 0.08;
            *faced = true;
        }
    }
    if !*logged {
        if let Ok(window) = windows.single() {
            println!(
                "[SHOP] cursor grab={:?} visible={} terminals={}",
                window.cursor_options.grab_mode,
                window.cursor_options.visible,
                terminals.iter().count()
            );
            *logged = true;
        }
    }
    capture_shots(
        &mut commands,
        &time,
        &mut shots,
        "shop",
        &[3.8, 4.4, 5.0, 5.6],
    );
    let limit = time_limit(10.0);
    if time.elapsed_secs() > limit && bot.is_none() {
        println!("[SHOP] smoke finished");
        exit.write(AppExit::Success);
    }
}

/// Face a smashable door and capture proof shots when `BLACKSITE_DOOR=1`.
#[allow(clippy::too_many_arguments)]
pub(super) fn door_smoke(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<State<AppState>>,
    level: Option<Res<Level>>,
    doors: Query<(&Transform, &Door)>,
    mut player: Query<(&mut Transform, &mut Player), Without<Door>>,
    bot: Option<Res<BotMode>>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: EventWriter<AppExit>,
    mut faced: Local<bool>,
    mut shots: Local<usize>,
) {
    if !enabled("BLACKSITE_DOOR") {
        return;
    }
    if bot.is_none() && *state.get() == AppState::Menu && time.elapsed_secs() > 1.0 {
        next.set(AppState::Run);
    }
    if !*faced {
        let Some(level) = level.as_ref() else {
            return;
        };
        // Prefer multi-cell corridor seals so width + height are both visible.
        let mut best: Option<(&Transform, &Door)> = None;
        for (tf, door) in &doors {
            if best
                .as_ref()
                .is_none_or(|(_, d)| door.cells.len() > d.cells.len())
            {
                best = Some((tf, door));
            }
        }
        let Some((dtf, door)) = best else {
            return;
        };
        if let Ok((mut ptf, mut pl)) = player.single_mut() {
            let (cx, cz) = door.cells[0];
            let mut stand = None;
            for (dx, dz) in [
                (0, 2),
                (0, -2),
                (2, 0),
                (-2, 0),
                (0, 3),
                (0, -3),
                (3, 0),
                (-3, 0),
            ] {
                let (nx, nz) = (cx + dx, cz + dz);
                if level.walkable(nx, nz) {
                    stand = Some(cell_center(nx, nz));
                    break;
                }
            }
            let Some(stand) = stand else {
                return;
            };
            ptf.translation = stand;
            let d = dtf.translation - ptf.translation;
            pl.yaw = (-d.x).atan2(-d.z);
            pl.pitch = 0.18;
            println!(
                "[DOOR] cells={} height={:.2} secret={}",
                door.cells.len(),
                door.height,
                door.secret
            );
            *faced = true;
        }
    }
    capture_shots(&mut commands, &time, &mut shots, "door", &[3.5, 4.3, 5.1]);
    let limit = time_limit(8.0);
    if *faced && time.elapsed_secs() > limit && bot.is_none() {
        println!("[DOOR] smoke finished");
        exit.write(AppExit::Success);
    }
}

/// Auto-open debug console + capture proof shots when `BLACKSITE_DEBUG=1`.
#[allow(clippy::too_many_arguments)]
pub(super) fn debug_smoke(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<State<AppState>>,
    mut debug: ResMut<DebugCheats>,
    windows: Query<&Window, With<PrimaryWindow>>,
    existing: Query<Entity, With<DebugUi>>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: EventWriter<AppExit>,
    stats: Option<Res<RunStats>>,
    mut opened: Local<bool>,
    mut shots: Local<usize>,
    mut logged: Local<bool>,
) {
    if !enabled("BLACKSITE_DEBUG") {
        return;
    }
    if *state.get() == AppState::Menu && time.elapsed_secs() > 1.0 {
        next.set(AppState::Run);
    }
    let Some(stats) = stats else {
        return;
    };
    if stats.floor == 0 {
        return;
    }
    if !*opened && *state.get() == AppState::Run {
        if existing.is_empty() {
            open_debug(&mut commands, &debug);
            debug.open = true;
        }
        *opened = true;
    }
    if !*logged && debug.open && time.elapsed_secs() > 2.5 {
        if let Ok(window) = windows.single() {
            println!(
                "[DEBUG] open={} grab={:?} visible={}",
                debug.open, window.cursor_options.grab_mode, window.cursor_options.visible
            );
            *logged = true;
        }
    }
    capture_shots(&mut commands, &time, &mut shots, "debug", &[3.7, 4.5, 5.3]);
    let limit = time_limit(8.0);
    if *opened && time.elapsed_secs() > limit {
        println!("[DEBUG] smoke finished");
        exit.write(AppExit::Success);
    }
}
