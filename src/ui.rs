//! Menus, HUD, and overlays — retro chrome, mouse-first navigation.

mod debug;
mod hud;
mod menu;
mod minimap;
mod overlays;
mod shop_ui;
mod smoke;
mod style;

use bevy::prelude::*;
use bevy::window::{CursorGrabMode, PrimaryWindow};

use crate::core::{AppState, BotMode, DebugCheats, Phase};
use crate::director::FloorState;
use crate::level::Level;
use crate::shop::ShopCatalogOpen;

use debug::DebugUi;
use hud::{spawn_hud, HudRoot};
use menu::{menu_actions, spawn_menu, MenuUi};
use minimap::MapUi;
use overlays::{DeadUi, LevelUpUi, PauseUi, TransitionUi};
use shop_ui::ShopUiRoot;
use style::button_visuals;

#[derive(Resource, Default)]
pub struct HighScore(pub u64);

/// Best score is kept as plain text beside the working directory.
pub(crate) const SCORE_FILE: &str = "highscore.txt";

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
            Phase::Paused | Phase::LevelUp | Phase::Map | Phase::Dead | Phase::Transition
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
                    smoke::shop_smoke,
                    smoke::door_smoke,
                    smoke::debug_smoke,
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
                    despawn_all::<MapUi>,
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
                    hud::hud_update.run_if(in_state(AppState::Run).and(resource_exists::<Level>)),
                    minimap::minimap_update
                        .run_if(in_state(AppState::Run).and(resource_exists::<Level>)),
                    hud::hud_family_clicks.run_if(in_state(AppState::Run)),
                    shop_ui::shop_ui_sync
                        .run_if(in_state(AppState::Run).and(resource_exists::<FloorState>)),
                    shop_ui::shop_wallet_text.run_if(in_state(AppState::Run)),
                    shop_ui::shop_reroll_text.run_if(in_state(AppState::Run)),
                    shop_ui::shop_ui_buy.run_if(in_state(AppState::Run)),
                    shop_ui::shop_ui_reroll.run_if(in_state(AppState::Run)),
                ),
            )
            .add_systems(OnEnter(Phase::Paused), overlays::spawn_pause)
            .add_systems(OnExit(Phase::Paused), despawn_all::<PauseUi>)
            .add_systems(
                Update,
                overlays::pause_input.run_if(in_state(Phase::Paused)),
            )
            .add_systems(Update, overlays::pause_toggle.run_if(crate::core::playing))
            .add_systems(OnEnter(Phase::Map), minimap::spawn_full_map)
            .add_systems(OnExit(Phase::Map), despawn_all::<MapUi>)
            .add_systems(
                Update,
                (
                    minimap::map_toggle.run_if(crate::core::playing),
                    minimap::map_input.run_if(in_state(Phase::Map)),
                ),
            )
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
