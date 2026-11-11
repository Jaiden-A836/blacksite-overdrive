//! Backtick-toggled mouse debug console for in-run cheats.

use bevy::app::AppExit;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::window::PrimaryWindow;

use crate::assets::glow;
use crate::audio::Sfx;
use crate::core::{
    AppState, CameraFx, DebugCheats, Hit, HitKind, Phase, PlaySfx, Player, RunStats, Vitals,
};
use crate::director::{FloorState, PortalRing};
use crate::enemy::Enemy;
use crate::level::{cell_center, Level};
use crate::progression::{roll_choices, LevelUpChoices, Progress, Upgrades, Wallet};
use crate::ui::minimap::Minimap;
use crate::weapons::{Arsenal, GrenadeKind, GrenadeLoadout, WeaponKind};

use super::style::{
    button_chrome, just_clicked, label, BtnTone, AMBER, CYAN, DIM_GREEN, GREEN, MUTED, RED,
};

#[derive(Component)]
pub struct DebugUi;

#[derive(Component)]
struct DebugGodLabel;

#[derive(Component, Clone, Copy)]
enum DebugAction {
    ToggleGod,
    FullHeal,
    AddCoins,
    UnlockArsenal,
    KillAll,
    OpenExit,
    RevealMap,
    WarpExit,
    WarpStart,
    SkipFloor,
    ForceLevelUp,
    Close,
}

pub fn debug_toggle(
    keys: Res<ButtonInput<KeyCode>>,
    phase: Option<Res<State<Phase>>>,
    mut debug: ResMut<DebugCheats>,
    mut commands: Commands,
    existing: Query<Entity, With<DebugUi>>,
) {
    let playing = phase.is_some_and(|p| *p.get() == Phase::Playing);
    if !playing && !debug.open {
        return;
    }
    let toggle = keys.just_pressed(KeyCode::Backquote);
    let escape_close = debug.open && keys.just_pressed(KeyCode::Escape);
    if !toggle && !escape_close {
        return;
    }
    if debug.open {
        close_debug(&mut commands, &mut debug, &existing);
    } else if toggle && playing {
        open_debug(&mut commands, &debug);
        debug.open = true;
    }
}

fn open_debug(commands: &mut Commands, debug: &DebugCheats) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(14.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.02, 0.0, 0.55)),
            DebugUi,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(340.0),
                    max_width: Val::Percent(96.0),
                    max_height: Val::Percent(96.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(14.0)),
                    row_gap: Val::Px(6.0),
                    border: UiRect::all(Val::Px(2.0)),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                BackgroundColor(super::style::PANEL_BG),
                BorderColor(DIM_GREEN),
            ))
            .with_children(|p| {
                p.spawn((
                    label("DEBUG CONSOLE", 24.0, AMBER),
                    TextLayout::new_with_justify(JustifyText::Center),
                    Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                ));
                p.spawn((
                    label("// PRESS ` OR ESC TO CLOSE //", 11.0, DIM_GREEN),
                    TextLayout::new_with_justify(JustifyText::Center),
                    Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                ));
                p.spawn((
                    label(
                        god_label(debug.god),
                        13.0,
                        if debug.god { CYAN } else { MUTED },
                    ),
                    DebugGodLabel,
                    Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        margin: UiRect::bottom(Val::Px(2.0)),
                        ..default()
                    },
                ));
                debug_btn(
                    p,
                    DebugAction::ToggleGod,
                    "TOGGLE GOD MODE",
                    BtnTone::Primary,
                    GREEN,
                );
                debug_btn(
                    p,
                    DebugAction::FullHeal,
                    "FULL HEAL + ARMOR",
                    BtnTone::Primary,
                    GREEN,
                );
                debug_btn(
                    p,
                    DebugAction::AddCoins,
                    "+500 COINS",
                    BtnTone::Primary,
                    GREEN,
                );
                debug_btn(
                    p,
                    DebugAction::UnlockArsenal,
                    "UNLOCK ALL WEAPONS",
                    BtnTone::Primary,
                    GREEN,
                );
                debug_btn(
                    p,
                    DebugAction::KillAll,
                    "KILL ALL ENEMIES",
                    BtnTone::Danger,
                    RED,
                );
                debug_btn(
                    p,
                    DebugAction::OpenExit,
                    "OPEN EXIT",
                    BtnTone::Primary,
                    GREEN,
                );
                debug_btn(
                    p,
                    DebugAction::RevealMap,
                    "REVEAL MINIMAP",
                    BtnTone::Primary,
                    GREEN,
                );
                debug_btn(
                    p,
                    DebugAction::WarpExit,
                    "WARP TO EXIT",
                    BtnTone::Primary,
                    GREEN,
                );
                debug_btn(
                    p,
                    DebugAction::WarpStart,
                    "WARP TO START",
                    BtnTone::Primary,
                    GREEN,
                );
                debug_btn(
                    p,
                    DebugAction::SkipFloor,
                    "SKIP FLOOR",
                    BtnTone::Danger,
                    RED,
                );
                debug_btn(
                    p,
                    DebugAction::ForceLevelUp,
                    "FORCE LEVEL UP",
                    BtnTone::Primary,
                    GREEN,
                );
                debug_btn(p, DebugAction::Close, "CLOSE", BtnTone::Danger, RED);
            });
        });
}

fn god_label(on: bool) -> String {
    if on {
        "GOD MODE  [ON]".into()
    } else {
        "GOD MODE  [OFF]".into()
    }
}

fn debug_btn(
    parent: &mut ChildSpawnerCommands,
    action: DebugAction,
    title: &str,
    tone: BtnTone,
    color: Color,
) {
    parent
        .spawn((
            button_chrome(tone),
            action,
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(34.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                flex_shrink: 0.0,
                ..default()
            },
        ))
        .with_children(|b| {
            b.spawn(label(title, 14.0, color));
        });
}

fn close_debug(
    commands: &mut Commands,
    debug: &mut DebugCheats,
    existing: &Query<Entity, With<DebugUi>>,
) {
    for e in existing.iter() {
        commands.entity(e).despawn();
    }
    debug.open = false;
}

#[derive(SystemParam)]
pub(super) struct DebugCheatsEnv<'w> {
    vitals: ResMut<'w, Vitals>,
    wallet: ResMut<'w, Wallet>,
    arsenal: ResMut<'w, Arsenal>,
    saw: ResMut<'w, crate::weapons::Chainsaw>,
    nades: ResMut<'w, GrenadeLoadout>,
    floor: ResMut<'w, FloorState>,
    map: ResMut<'w, Minimap>,
    progress: ResMut<'w, Progress>,
    choices: ResMut<'w, LevelUpChoices>,
    cam_fx: ResMut<'w, CameraFx>,
    next_phase: ResMut<'w, NextState<Phase>>,
    hits: EventWriter<'w, Hit>,
    sfx: EventWriter<'w, PlaySfx>,
    up: Res<'w, Upgrades>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
}

#[derive(SystemParam)]
pub(super) struct DebugWorld<'w, 's> {
    level: Option<Res<'w, Level>>,
    enemies: Query<'w, 's, (Entity, &'static Enemy, &'static Transform), Without<Player>>,
    player: Query<'w, 's, (&'static mut Transform, &'static mut Player), Without<Enemy>>,
    rings: Query<'w, 's, &'static mut MeshMaterial3d<StandardMaterial>, With<PortalRing>>,
    existing: Query<'w, 's, Entity, With<DebugUi>>,
    god_label_q: Query<'w, 's, &'static mut Text, With<DebugGodLabel>>,
    actions: Query<'w, 's, (&'static Interaction, &'static DebugAction), Changed<Interaction>>,
}

pub(super) fn debug_actions(
    mut commands: Commands,
    mut debug: ResMut<DebugCheats>,
    mut env: DebugCheatsEnv,
    mut world: DebugWorld,
) {
    if !debug.open {
        return;
    }
    let clicked: Vec<DebugAction> = world
        .actions
        .iter()
        .filter(|(interaction, _)| just_clicked(interaction))
        .map(|(_, action)| *action)
        .collect();
    for action in clicked {
        env.sfx.write(PlaySfx::ui(Sfx::UiSelect));
        match action {
            DebugAction::ToggleGod => {
                debug.god = !debug.god;
                for mut text in &mut world.god_label_q {
                    text.0 = god_label(debug.god);
                }
                env.cam_fx.say(if debug.god { "GOD ON" } else { "GOD OFF" });
            }
            DebugAction::FullHeal => {
                env.vitals.hp = env.vitals.max_hp;
                env.vitals.armor = env.vitals.max_armor;
                env.vitals.invuln = env.vitals.invuln.max(0.5);
                env.cam_fx.say("RESTORED");
            }
            DebugAction::AddCoins => {
                env.wallet.coins = env.wallet.coins.saturating_add(500);
                env.cam_fx.say("+500c");
            }
            DebugAction::UnlockArsenal => {
                for kind in WeaponKind::ALL {
                    env.arsenal.give(kind, env.up.ammo.max(1.0));
                    let i = kind.index();
                    env.arsenal.slots[i].ammo = Arsenal::cap(kind, env.up.ammo.max(1.0));
                }
                for kind in GrenadeKind::ALL {
                    env.nades.give(kind);
                    let i = kind.index();
                    env.nades.slots[i].count = kind.def().max_count;
                }
                env.saw.charges = env.saw.max_charges;
                env.cam_fx.say("ARSENAL FULL");
            }
            DebugAction::KillAll => {
                let mut n = 0u32;
                for (entity, en, tf) in &world.enemies {
                    env.hits.write(Hit {
                        target: entity,
                        damage: en.hp.max(1.0) + 9999.0,
                        dir: Vec3::NEG_Y,
                        knockback: 0.0,
                        headshot: false,
                        point: tf.translation + Vec3::Y * (en.height * 0.5),
                        kind: HitKind::Finisher,
                    });
                    n += 1;
                }
                env.cam_fx.say(format!("WIPED {n}"));
            }
            DebugAction::OpenExit => {
                env.floor.exit_open = true;
                let green = glow(&mut env.materials, Color::srgb(0.2, 1.0, 0.4));
                for mut mat in &mut world.rings {
                    mat.0 = green.clone();
                }
                env.cam_fx.say("EXIT OPEN");
            }
            DebugAction::RevealMap => {
                env.map.reveal_all();
                env.cam_fx.say("MAP CLEAR");
            }
            DebugAction::WarpExit => {
                if let Ok((mut tf, mut pl)) = world.player.single_mut() {
                    tf.translation.x = env.floor.exit_pos.x;
                    tf.translation.z = env.floor.exit_pos.z;
                    pl.vel = Vec3::ZERO;
                    env.cam_fx.say("WARPED EXIT");
                }
            }
            DebugAction::WarpStart => {
                if let (Some(level), Ok((mut tf, mut pl))) =
                    (world.level.as_ref(), world.player.single_mut())
                {
                    let start = level.rooms[level.start_room].center_cell();
                    let pos = cell_center(start.0, start.1);
                    tf.translation.x = pos.x;
                    tf.translation.z = pos.z;
                    pl.vel = Vec3::ZERO;
                    env.cam_fx.say("WARPED START");
                }
            }
            DebugAction::SkipFloor => {
                if let Ok((_, mut pl)) = world.player.single_mut() {
                    pl.vel = Vec3::ZERO;
                    pl.dash_t = 0.0;
                    pl.slide_t = 0.0;
                    pl.slam_t = 0.0;
                    pl.wall_run_t = 0.0;
                }
                env.floor.exit_open = true;
                env.floor.transition_t = 0.0;
                close_debug(&mut commands, &mut debug, &world.existing);
                env.next_phase.set(Phase::Transition);
                env.cam_fx.say("SKIP FLOOR");
            }
            DebugAction::ForceLevelUp => {
                env.progress.pending = env.progress.pending.max(1);
                env.choices.0 = roll_choices(&env.up, &env.arsenal);
                close_debug(&mut commands, &mut debug, &world.existing);
                env.next_phase.set(Phase::LevelUp);
                env.sfx.write(PlaySfx::ui(Sfx::LevelUp));
            }
            DebugAction::Close => {
                close_debug(&mut commands, &mut debug, &world.existing);
            }
        }
    }
}

pub fn reset_debug_on_exit(mut debug: ResMut<DebugCheats>) {
    debug.open = false;
    // Keep god sticky across floors inside a run; clear on full run exit.
    debug.god = false;
}

/// Auto-open debug console + capture proof shots when `BLACKSITE_DEBUG=1`.
#[allow(clippy::too_many_arguments)]
pub fn debug_smoke(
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
    if std::env::var("BLACKSITE_DEBUG").is_err() {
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
    if let Ok(dir) = std::env::var("BLACKSITE_SHOTS") {
        let marks = [1.2, 2.0, 2.8];
        if *shots < marks.len() && time.elapsed_secs() > marks[*shots] + 2.5 {
            let path = format!("{dir}/debug_{:02}.png", *shots);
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
    if *opened && time.elapsed_secs() > limit {
        println!("[DEBUG] smoke finished");
        exit.write(AppExit::Success);
    }
}
