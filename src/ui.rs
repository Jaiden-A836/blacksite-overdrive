//! Menus, HUD, and overlays — retro chrome, mouse-first navigation.

mod hud;
mod menu;
mod overlays;
mod shop_ui;
mod style;

use bevy::prelude::*;
use bevy::window::{CursorGrabMode, PrimaryWindow};

use crate::core::{AppState, BotMode, Phase};
use crate::director::{FloorState, GenRequest};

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
pub fn pointer_ui_active(
    keys: &ButtonInput<KeyCode>,
    floor: Option<&FloorState>,
    phase: Option<&State<Phase>>,
) -> bool {
    let overlay = phase.is_some_and(|p| {
        matches!(
            *p.get(),
            Phase::Paused | Phase::LevelUp | Phase::Dead | Phase::Transition
        )
    });
    // Tab is an intentional free-cursor peek; hold only (not a sticky unlock).
    overlay || floor.is_some_and(|f| f.is_shop) || keys.pressed(KeyCode::Tab)
}

fn cursor_control(
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    state: Res<State<AppState>>,
    phase: Option<Res<State<Phase>>>,
    floor: Option<Res<FloorState>>,
    keys: Res<ButtonInput<KeyCode>>,
    bot: Option<Res<BotMode>>,
) {
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    let pointer = pointer_ui_active(&keys, floor.as_deref(), phase.as_deref());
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
            .add_systems(Startup, load_highscore)
            .add_systems(Update, (cursor_control, button_visuals))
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
                ),
            )
            .add_systems(
                Update,
                (
                    hud::hud_update.run_if(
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
