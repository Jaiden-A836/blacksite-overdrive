//! Menus, HUD, and overlays — retro chrome, mouse-first navigation.

mod debug;
mod hud;
mod menu;
mod minimap;
mod overlays;
mod shop_ui;
mod style;

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::window::{CursorGrabMode, PrimaryWindow};

use crate::core::{AppState, BotMode, DebugCheats, Phase, Player};
use crate::director::{FloorState, GenRequest};
use crate::doors::Door;
use crate::shop::{ShopCatalogOpen, ShopTerminal};

use debug::DebugUi;
use hud::{spawn_hud, HudRoot};
use menu::{menu_actions, spawn_menu, MenuUi};
use overlays::{DeadUi, LevelUpUi, PauseUi, TransitionUi};
use shop_ui::ShopUiRoot;
use style::button_visuals;

#[derive(Resource, Default)]
pub struct HighScore(pub u64);

const SCORE_FILE: &str = "highscore.txt";

fn load_highscore(mut commands: Commands) {
    let score = std::fs::read_to_string(SCORE_FILE)
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    commands.insert_resource(HighScore(score));
}

pub(crate) fn despawn_all<T: Component>(mut commands: Commands, q: Query<Entity, With<T>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

/// True when the player should use a free mouse cursor over UI.
///
/// World look stays locked on shop floors until the CRT terminal is opened.
pub fn pointer_ui_active(
    keys: &ButtonInput<KeyCode>,
    phase: Option<&State<Phase>>,
    catalog_open: bool,
    debug_open: bool,
) -> bool {
    let overlay = phase.is_some_and(|p| {
        matches!(
            *p.get(),
            Phase::Paused | Phase::LevelUp | Phase::Dead | Phase::Transition
        )
    });
    // Tab is an intentional free-cursor peek; hold only (not a sticky unlock).
    overlay || catalog_open || debug_open || keys.pressed(KeyCode::Tab)
}

fn cursor_control(
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    state: Res<State<AppState>>,
    phase: Option<Res<State<Phase>>>,
    keys: Res<ButtonInput<KeyCode>>,
    catalog: Option<Res<ShopCatalogOpen>>,
    debug: Res<DebugCheats>,
    bot: Option<Res<BotMode>>,
) {
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    let pointer = pointer_ui_active(
        &keys,
        phase.as_deref(),
        catalog.as_ref().is_some_and(|c| c.0),
        debug.open,
    );
    let want_lock = bot.is_none()
        && *state.get() == AppState::Run
        && phase.is_some_and(|p| *p.get() == Phase::Playing)
        && !pointer;
    // Re-assert every frame while locked so OS focus loss / accidental release
    // cannot leave the cursor free mid-run.
    let grab = if want_lock {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
    if window.cursor_options.grab_mode != grab {
        window.cursor_options.grab_mode = grab;
    }
    let visible = !want_lock;
    if window.cursor_options.visible != visible {
        window.cursor_options.visible = visible;
    }
}

/// Auto-enter a shop floor and capture proof shots when `BLACKSITE_SHOP=1`.
#[allow(clippy::too_many_arguments)]
fn shop_smoke(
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
    mut armed: Local<bool>,
    mut shots: Local<usize>,
    mut logged: Local<bool>,
    mut faced: Local<bool>,
) {
    if std::env::var("BLACKSITE_SHOP").is_err() {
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
    if let Ok(dir) = std::env::var("BLACKSITE_SHOTS") {
        let marks = [0.8, 1.4, 2.0, 2.6];
        if *shots < marks.len() && time.elapsed_secs() > marks[*shots] + 3.0 {
            let path = format!("{dir}/shop_{:02}.png", *shots);
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
            *shots += 1;
        }
    }
    let limit: f32 = std::env::var("BLACKSITE_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(10.0);
    if !*armed && floor.is_shop {
        *armed = true;
    }
    if *armed && time.elapsed_secs() > limit && bot.is_none() {
        println!("[SHOP] smoke finished");
        exit.write(AppExit::Success);
    }
}

/// Face a smashable door and capture proof shots when `BLACKSITE_DOOR=1`.
#[allow(clippy::too_many_arguments)]
fn door_smoke(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<State<AppState>>,
    level: Option<Res<crate::level::Level>>,
    doors: Query<(&Transform, &Door)>,
    mut player: Query<(&mut Transform, &mut Player), Without<Door>>,
    bot: Option<Res<BotMode>>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: EventWriter<AppExit>,
    mut faced: Local<bool>,
    mut shots: Local<usize>,
) {
    if std::env::var("BLACKSITE_DOOR").is_err() {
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
                    stand = Some(crate::level::cell_center(nx, nz));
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
    if let Ok(dir) = std::env::var("BLACKSITE_SHOTS") {
        let marks = [1.0, 1.8, 2.6];
        if *shots < marks.len() && time.elapsed_secs() > marks[*shots] + 2.5 {
            let path = format!("{dir}/door_{:02}.png", *shots);
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
            *shots += 1;
        }
    }
    let limit: f32 = std::env::var("BLACKSITE_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8.0);
    if *faced && time.elapsed_secs() > limit && bot.is_none() {
        println!("[DOOR] smoke finished");
        exit.write(AppExit::Success);
    }
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HighScore>()
            .init_resource::<DebugCheats>()
            .add_systems(Startup, (load_highscore, minimap::setup_minimap))
            .add_systems(
                Update,
                (
                    debug::debug_toggle.run_if(in_state(AppState::Run)),
                    cursor_control,
                    button_visuals,
                    shop_smoke,
                    door_smoke,
                    debug::debug_smoke,
                )
                    .chain(),
            )
            .add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(OnExit(AppState::Menu), despawn_all::<MenuUi>)
            .add_systems(Update, menu_actions.run_if(in_state(AppState::Menu)))
            .add_systems(OnEnter(AppState::Run), spawn_hud)
            .add_systems(
                OnExit(AppState::Run),
                (
                    despawn_all::<HudRoot>,
                    despawn_all::<PauseUi>,
                    despawn_all::<LevelUpUi>,
                    despawn_all::<DeadUi>,
                    despawn_all::<TransitionUi>,
                    despawn_all::<ShopUiRoot>,
                    despawn_all::<DebugUi>,
                    debug::reset_debug_on_exit,
                ),
            )
            .add_systems(
                Update,
                (
                    hud::hud_update.run_if(
                        in_state(AppState::Run).and(resource_exists::<crate::level::Level>),
                    ),
                    minimap::minimap_update.run_if(
                        in_state(AppState::Run).and(resource_exists::<crate::level::Level>),
                    ),
                    hud::hud_family_clicks.run_if(in_state(AppState::Run)),
                    shop_ui::shop_ui_sync
                        .run_if(in_state(AppState::Run).and(resource_exists::<FloorState>)),
                    shop_ui::shop_wallet_text.run_if(in_state(AppState::Run)),
                    shop_ui::shop_ui_buy.run_if(in_state(AppState::Run)),
                ),
            )
            .add_systems(OnEnter(Phase::Paused), overlays::spawn_pause)
            .add_systems(OnExit(Phase::Paused), despawn_all::<PauseUi>)
            .add_systems(
                Update,
                overlays::pause_input.run_if(in_state(Phase::Paused)),
            )
            .add_systems(Update, overlays::pause_toggle.run_if(crate::core::playing))
            .add_systems(
                Update,
                debug::debug_actions
                    .run_if(in_state(AppState::Run).and(resource_exists::<FloorState>)),
            )
            .init_resource::<overlays::LevelUpPick>()
            .add_systems(OnEnter(Phase::LevelUp), overlays::enter_levelup)
            .add_systems(OnExit(Phase::LevelUp), despawn_all::<LevelUpUi>)
            .add_systems(
                Update,
                overlays::levelup_input.run_if(in_state(Phase::LevelUp)),
            )
            .add_systems(OnEnter(Phase::Dead), overlays::enter_dead)
            .add_systems(OnExit(Phase::Dead), despawn_all::<DeadUi>)
            .add_systems(Update, overlays::dead_input.run_if(in_state(Phase::Dead)))
            .add_systems(OnEnter(Phase::Transition), overlays::spawn_transition)
            .add_systems(OnExit(Phase::Transition), despawn_all::<TransitionUi>)
            .add_systems(
                Update,
                overlays::transition_text.run_if(in_state(Phase::Transition)),
            );
        let _ = GenRequest::default;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shop_keeps_mouse_locked_until_terminal() {
        let keys = ButtonInput::<KeyCode>::default();
        assert!(
            !pointer_ui_active(&keys, None, false, false),
            "shop floor alone must not unlock the cursor"
        );
        assert!(
            pointer_ui_active(&keys, None, true, false),
            "CRT terminal catalog should free the cursor"
        );
        assert!(
            pointer_ui_active(&keys, None, false, true),
            "debug console should free the cursor"
        );
        let mut held = ButtonInput::<KeyCode>::default();
        held.press(KeyCode::Tab);
        assert!(
            pointer_ui_active(&held, None, false, false),
            "Tab should still free the cursor"
        );
    }
}
