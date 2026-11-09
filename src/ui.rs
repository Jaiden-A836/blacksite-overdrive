//! Menus, HUD and overlays, all in a retro terminal style (ASCII only, monospace).

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, PrimaryWindow};

use crate::audio::Sfx;
use crate::core::{
    horizontal, AppState, BotMode, CameraFx, Phase, PlaySfx, Player, RunStats, Settings, Vitals,
};
use crate::director::{FloorState, GenRequest};
use crate::enemy::{kind_name, Enemy};
use crate::level::THEMES;
use crate::progression::{
    apply_upgrade, roll_choices, Combo, LevelUpChoices, Progress, UpgradeId, Upgrades, Wallet,
};
use crate::weapons::{Arsenal, WeaponFamily};

const GREEN: Color = Color::srgb(0.35, 1.0, 0.45);
const DIM_GREEN: Color = Color::srgb(0.15, 0.55, 0.25);
const AMBER: Color = Color::srgb(1.0, 0.75, 0.2);
const RED: Color = Color::srgb(1.0, 0.25, 0.2);
const CYAN: Color = Color::srgb(0.3, 0.9, 1.0);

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

fn label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(color),
    )
}

fn full_screen(bg: Color) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(8.0),
            ..default()
        },
        BackgroundColor(bg),
    )
}

fn corner(left: Option<f32>, right: Option<f32>, top: Option<f32>, bottom: Option<f32>) -> Node {
    let px = |v: Option<f32>| v.map_or(Val::Auto, Val::Px);
    Node {
        position_type: PositionType::Absolute,
        left: px(left),
        right: px(right),
        top: px(top),
        bottom: px(bottom),
        ..default()
    }
}

fn despawn_all<T: Component>(mut commands: Commands, q: Query<Entity, With<T>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

// ---------------------------------------------------------------- cursor

fn cursor_control(
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    state: Res<State<AppState>>,
    phase: Option<Res<State<Phase>>>,
    bot: Option<Res<BotMode>>,
    mut last: Local<Option<bool>>,
) {
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    let want_lock = bot.is_none()
        && *state.get() == AppState::Run
        && phase.is_some_and(|p| *p.get() == Phase::Playing);
    if *last == Some(want_lock) {
        return;
    }
    *last = Some(want_lock);
    window.cursor_options.grab_mode = if want_lock {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
    window.cursor_options.visible = !want_lock;
}

// ---------------------------------------------------------------- main menu

#[derive(Component)]
struct MenuUi;

#[derive(Component)]
struct MenuText;

#[derive(Resource, Default)]
struct MenuState {
    settings_page: bool,
    index: usize,
    blink: f32,
}

const TITLE: &str = r#" ___  _      _    ___ _  _____ ___ _____ ___
| _ )| |    /_\  / __| |/ / __|_ _|_   _| __|
| _ \| |__ / _ \| (__| ' <\__ \| |  | | | _|
|___/|____/_/ \_\\___|_|\_\|___/___| |_| |___|
   ___  __   __ ___ ___ ___  ___ _____   __
  / _ \ \ \ / /| __| _ \   \| _ \_ _\ \ / /
 | (_) | \ V / | _||   / |) |   /| | \ V /
  \___/   \_/  |___|_|_\___/|_|_\___| \_/   "#;

fn spawn_menu(mut commands: Commands, mut menu: ResMut<MenuState>, high: Res<HighScore>) {
    menu.settings_page = false;
    menu.index = 0;
    commands
        .spawn((full_screen(Color::srgb(0.01, 0.03, 0.02)), MenuUi))
        .with_children(|p| {
            p.spawn(label(TITLE, 20.0, GREEN));
            p.spawn(label("// DEEP COVER OPERATIVE PROTOCOL //", 18.0, DIM_GREEN));
            p.spawn((label("", 26.0, AMBER), MenuText, Node { margin: UiRect::top(Val::Px(30.0)), ..default() }));
            p.spawn((
                label(format!("HIGH SCORE: {:08}", high.0), 18.0, CYAN),
                Node { margin: UiRect::top(Val::Px(24.0)), ..default() },
            ));
            p.spawn(label(
                "W/S + ENTER: select   A/D: adjust   |   WASD move  SPACE jump  SHIFT sprint  CTRL slide/slam  Q/E dash\nLMB fire  RMB alt-fire  R reload  F melee  1-4 weapon families  WHEEL variants  ESC pause",
                14.0,
                DIM_GREEN,
            ));
        });
}

#[allow(clippy::too_many_arguments)]
fn menu_input(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut menu: ResMut<MenuState>,
    mut settings: ResMut<Settings>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: EventWriter<AppExit>,
    mut sfx: EventWriter<PlaySfx>,
    mut text: Query<&mut Text, With<MenuText>>,
) {
    menu.blink += time.delta_secs();
    let count = if menu.settings_page { 5 } else { 3 };
    let up = keys.just_pressed(KeyCode::KeyW) || keys.just_pressed(KeyCode::ArrowUp);
    let down = keys.just_pressed(KeyCode::KeyS) || keys.just_pressed(KeyCode::ArrowDown);
    if up {
        menu.index = (menu.index + count - 1) % count;
        sfx.write(PlaySfx::ui(Sfx::UiMove));
    }
    if down {
        menu.index = (menu.index + 1) % count;
        sfx.write(PlaySfx::ui(Sfx::UiMove));
    }
    let step = if keys.just_pressed(KeyCode::KeyD) || keys.just_pressed(KeyCode::ArrowRight) {
        1.0
    } else if keys.just_pressed(KeyCode::KeyA) || keys.just_pressed(KeyCode::ArrowLeft) {
        -1.0
    } else {
        0.0
    };
    let confirm = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space);
    if menu.settings_page {
        if step != 0.0 {
            sfx.write(PlaySfx::ui(Sfx::UiMove));
            match menu.index {
                0 => settings.sensitivity = (settings.sensitivity + step * 0.1).clamp(0.2, 3.0),
                1 => settings.music = (settings.music + step * 0.1).clamp(0.0, 1.0),
                2 => settings.sfx = (settings.sfx + step * 0.1).clamp(0.0, 1.0),
                3 => settings.fov = (settings.fov + step * 5.0).clamp(80.0, 110.0),
                _ => {}
            }
        }
        if confirm && menu.index == 4 {
            menu.settings_page = false;
            menu.index = 1;
            sfx.write(PlaySfx::ui(Sfx::UiSelect));
        }
    } else if confirm {
        sfx.write(PlaySfx::ui(Sfx::UiSelect));
        match menu.index {
            0 => next.set(AppState::Run),
            1 => {
                menu.settings_page = true;
                menu.index = 0;
            }
            _ => {
                exit.write(AppExit::Success);
            }
        }
    }

    let cursor = if (menu.blink * 2.0) as i32 % 2 == 0 {
        "_"
    } else {
        " "
    };
    let mark = |i: usize| {
        if menu.index == i {
            format!("> {cursor}")
        } else {
            "    ".to_string()
        }
    };
    let body = if menu.settings_page {
        format!(
            "{}MOUSE SENSITIVITY  < {:.1} >\n{}MUSIC VOLUME       < {:.0}% >\n{}SFX VOLUME         < {:.0}% >\n{}FIELD OF VIEW      < {:.0} >\n{}BACK",
            mark(0),
            settings.sensitivity,
            mark(1),
            settings.music * 100.0,
            mark(2),
            settings.sfx * 100.0,
            mark(3),
            settings.fov,
            mark(4),
        )
    } else {
        format!("{}NEW RUN\n{}SETTINGS\n{}QUIT", mark(0), mark(1), mark(2))
    };
    for mut t in &mut text {
        t.0 = body.clone();
    }
}

// ---------------------------------------------------------------- HUD

#[derive(Component)]
struct HudRoot;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Hud {
    Sector,
    Objective,
    Score,
    Stats,
    Vitals,
    Weapon,
    Banner,
    Arrow,
    Hitmarker,
    Boosts,
}

#[derive(Component)]
struct HurtOverlay;

fn spawn_hud(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            HudRoot,
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 0.0, 0.0, 0.0)),
                HurtOverlay,
            ));
            p.spawn((
                label("", 18.0, GREEN),
                Hud::Sector,
                corner(Some(18.0), None, Some(14.0), None),
            ));
            p.spawn((
                label("", 18.0, AMBER),
                Hud::Objective,
                corner(Some(18.0), None, Some(60.0), None),
            ));
            p.spawn((
                label("", 30.0, GREEN),
                Hud::Score,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(10.0),
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                TextLayout::new_with_justify(JustifyText::Center),
            ));
            p.spawn((
                label("", 18.0, GREEN),
                Hud::Stats,
                corner(None, Some(18.0), Some(14.0), None),
                TextLayout::new_with_justify(JustifyText::Right),
            ));
            p.spawn((
                label("", 22.0, GREEN),
                Hud::Vitals,
                corner(Some(18.0), None, None, Some(16.0)),
            ));
            p.spawn((
                label("", 24.0, AMBER),
                Hud::Weapon,
                corner(None, Some(18.0), None, Some(16.0)),
                TextLayout::new_with_justify(JustifyText::Right),
            ));
            p.spawn((
                label("", 18.0, CYAN),
                Hud::Boosts,
                corner(Some(18.0), None, None, Some(150.0)),
            ));
            p.spawn((
                label("", 40.0, AMBER),
                Hud::Banner,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Percent(24.0),
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                TextLayout::new_with_justify(JustifyText::Center),
            ));
            p.spawn((
                label("", 22.0, CYAN),
                Hud::Arrow,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Percent(14.0),
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                TextLayout::new_with_justify(JustifyText::Center),
            ));
            // Crosshair and hit marker, centred.
            p.spawn(Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|c| {
                c.spawn(label("+", 30.0, Color::srgba(0.4, 1.0, 0.5, 0.9)));
                c.spawn((
                    label("X", 40.0, Color::srgba(1.0, 1.0, 1.0, 0.0)),
                    Hud::Hitmarker,
                    Node {
                        position_type: PositionType::Absolute,
                        ..default()
                    },
                ));
            });
        });
}

fn bar(value: f32, max: f32, width: usize) -> String {
    let filled = ((value / max.max(1.0)).clamp(0.0, 1.0) * width as f32).round() as usize;
    format!("[{}{}]", "#".repeat(filled), "-".repeat(width - filled))
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn hud_update(
    stats: Res<RunStats>,
    vitals: Res<Vitals>,
    progress: Res<Progress>,
    combo: Res<Combo>,
    arsenal: Res<Arsenal>,
    wallet: Res<Wallet>,
    cam_fx: Res<CameraFx>,
    floor: Res<FloorState>,
    level: Option<Res<crate::level::Level>>,
    time: Res<Time>,
    player: Query<(&Transform, &Player)>,
    enemies: Query<(&Transform, &Enemy)>,
    goods: Query<(&Transform, &crate::shop::ShopGood)>,
    mut texts: Query<(&Hud, &mut Text, &mut TextColor)>,
    mut hurt: Query<&mut BackgroundColor, With<HurtOverlay>>,
) {
    let Ok((ptf, pl)) = player.single() else {
        return;
    };
    let alive = enemies.iter().count() as u32;
    let needed = (floor.total as f32 * 0.65).ceil() as u32;
    let dead = floor.total.saturating_sub(alive);
    let theme = level.as_ref().map_or("", |l| THEMES[l.theme].name);
    let kind = arsenal.kind();
    let def = kind.def();
    let slot = arsenal.slots[kind.index()];

    let nearest = enemies
        .iter()
        .map(|(t, e)| (horizontal(t.translation - ptf.translation), e.kind))
        .min_by(|a, b| a.0.length().total_cmp(&b.0.length()));
    let near_good = goods
        .iter()
        .find(|(tf, _)| horizontal(tf.translation - ptf.translation).length() < 3.5);
    let (target, label_text) = if floor.is_shop {
        if let Some((tf, g)) = near_good {
            (
                Some(horizontal(tf.translation - ptf.translation)),
                format!("{}  {}c  [F/LMB BUY]", g.offer.label(), g.cost),
            )
        } else {
            (
                Some(horizontal(floor.exit_pos - ptf.translation)),
                "SHOP - BUY GOODS / EXIT OPEN".to_string(),
            )
        }
    } else if floor.exit_open {
        (
            Some(horizontal(floor.exit_pos - ptf.translation)),
            "EXIT".to_string(),
        )
    } else if let Some((d, k)) = nearest {
        (Some(d), format!("NEAREST {}", kind_name(k)))
    } else {
        (None, String::new())
    };
    let arrow = target.map_or(String::new(), |d| {
        let yaw_t = (-d.x).atan2(-d.z);
        let mut rel = yaw_t - pl.yaw;
        while rel > std::f32::consts::PI {
            rel -= std::f32::consts::TAU;
        }
        while rel < -std::f32::consts::PI {
            rel += std::f32::consts::TAU;
        }
        let dir = if rel > 0.4 {
            "<<<   "
        } else if rel < -0.4 {
            "   >>>"
        } else {
            " ^^^^ "
        };
        format!("{dir}  {label_text} {:.0}m  {dir}", d.length())
    });

    let boosts = {
        let mut s = String::new();
        if vitals.dmg_boost > 0.0 {
            s += &format!("DAMAGE x1.5 {:.0}s  ", vitals.dmg_boost);
        }
        if vitals.speed_boost > 0.0 {
            s += &format!("SPEED+ {:.0}s  ", vitals.speed_boost);
        }
        s
    };

    let family = kind.family();
    let weapons = WeaponFamily::ALL
        .iter()
        .map(|f| {
            let owned = f.variants().iter().any(|k| arsenal.slots[k.index()].owned);
            if !owned {
                " . ".to_string()
            } else if *f == family {
                format!("[{}]", f.key() + 1)
            } else {
                format!(" {} ", f.key() + 1)
            }
        })
        .collect::<String>();
    let variant_line = family
        .variants()
        .iter()
        .filter(|k| arsenal.slots[k.index()].owned)
        .map(|k| {
            if *k == kind {
                format!("[{}]", k.def().name)
            } else {
                k.def().name.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" / ");
    let ammo_line = if arsenal.reload_left > 0.0 {
        format!(
            "RELOADING {}",
            bar(def.reload - arsenal.reload_left, def.reload, 10)
        )
    } else if slot.mag == 0 && slot.reserve == 0 {
        "NO AMMO".to_string()
    } else {
        format!("{:>3} / {:<3}", slot.mag, slot.reserve)
    };
    let alt_line = if arsenal.charge > 0.05 {
        format!(
            "ALT {} {}",
            def.secondary.label,
            bar(arsenal.charge, 1.0, 8)
        )
    } else if arsenal.alt_cd > 0.0 {
        format!("ALT CD {:.1}s", arsenal.alt_cd)
    } else {
        format!("ALT: {}", def.secondary.label)
    };
    let dash = if pl.dash_cd <= 0.0 {
        "DASH READY".to_string()
    } else {
        format!("DASH {:.1}s", pl.dash_cd)
    };

    let mins = (stats.time / 60.0) as u32;
    let secs = (stats.time % 60.0) as u32;

    for (hud, mut text, mut color) in &mut texts {
        match hud {
            Hud::Sector => text.0 = format!("SECTOR {:02} // {theme}", stats.floor),
            Hud::Objective => {
                if floor.is_shop {
                    text.0 = format!(
                        "BLACK MARKET  COINS {}  - walk up + F/LMB to buy",
                        wallet.coins
                    );
                    color.0 = AMBER;
                } else if floor.exit_open {
                    text.0 = format!("EXIT OPEN - HOSTILES LEFT: {alive}");
                    color.0 = GREEN;
                } else {
                    text.0 = format!("NEUTRALIZE HOSTILES {dead}/{needed}   (REMAINING {alive})");
                    color.0 = AMBER;
                }
            }
            Hud::Score => {
                text.0 = if combo.count > 1 {
                    format!(
                        "{:08}\nCOMBO x{:.1} ({})",
                        stats.score,
                        combo.multiplier(),
                        combo.count
                    )
                } else {
                    format!("{:08}", stats.score)
                };
                color.0 = if combo.count > 4 { AMBER } else { GREEN };
            }
            Hud::Stats => {
                text.0 = format!(
                    "KILLS {}\nTIME {mins:02}:{secs:02}\nLVL {}\nCOINS {}",
                    stats.kills, progress.level, wallet.coins
                )
            }
            Hud::Vitals => {
                text.0 = format!(
                    "HP  {} {:>3.0}/{:.0}\nARM {} {:>3.0}\nXP  {} LVL {}",
                    bar(vitals.hp, vitals.max_hp, 20),
                    vitals.hp,
                    vitals.max_hp,
                    bar(vitals.armor, vitals.max_armor, 20),
                    vitals.armor,
                    bar(progress.xp, progress.next, 20),
                    progress.level,
                );
                color.0 = if vitals.hp < vitals.max_hp * 0.3 {
                    RED
                } else {
                    GREEN
                };
            }
            Hud::Weapon => {
                text.0 = format!(
                    "{}\n{ammo_line}\n{alt_line}\n{} {}\n{variant_line}\n{dash}",
                    def.name,
                    family.name(),
                    weapons
                )
            }
            Hud::Banner => {
                text.0 = cam_fx.banner.clone();
                color.0 = AMBER.with_alpha((cam_fx.banner_t * 2.0).clamp(0.0, 1.0));
            }
            Hud::Arrow => text.0 = arrow.clone(),
            Hud::Boosts => text.0 = boosts.clone(),
            Hud::Hitmarker => {
                color.0 = if cam_fx.hitmarker_head {
                    RED
                } else {
                    Color::WHITE
                }
                .with_alpha(cam_fx.hitmarker.clamp(0.0, 1.0));
            }
        }
    }
    let _ = time;
    for mut bg in &mut hurt {
        let low = if vitals.hp < vitals.max_hp * 0.3 {
            0.12
        } else {
            0.0
        };
        bg.0 = if cam_fx.kill_flash > 0.0 {
            Color::srgba(1.0, 0.75, 0.25, cam_fx.kill_flash * 0.32)
        } else if cam_fx.heal > 0.0 {
            Color::srgba(0.1, 1.0, 0.3, cam_fx.heal * 0.18)
        } else {
            Color::srgba(1.0, 0.0, 0.0, cam_fx.hurt * 0.4 + low)
        };
    }
}

// ---------------------------------------------------------------- pause / level up / dead / transition

#[derive(Component)]
struct PauseUi;

#[derive(Component)]
struct LevelUpUi;

#[derive(Component)]
struct UpgradeButton(usize);

#[derive(Component)]
struct DeadUi;

#[derive(Component)]
struct TransitionUi;

#[derive(Component)]
struct TransitionText;

fn spawn_pause(mut commands: Commands) {
    commands
        .spawn((full_screen(Color::srgba(0.0, 0.03, 0.0, 0.8)), PauseUi))
        .with_children(|p| {
            p.spawn(label("== PAUSED ==", 44.0, GREEN));
            p.spawn(label(
                "ESC: resume      M: abort to main menu",
                20.0,
                DIM_GREEN,
            ));
        });
}

fn pause_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut next: ResMut<NextState<Phase>>,
    mut app: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(Phase::Playing);
    }
    if keys.just_pressed(KeyCode::KeyM) {
        app.set(AppState::Menu);
    }
}

fn pause_toggle(keys: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<Phase>>) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(Phase::Paused);
    }
}

fn spawn_levelup_ui(commands: &mut Commands, choices: &[UpgradeId], up: &Upgrades, level: u32) {
    commands
        .spawn((full_screen(Color::srgba(0.0, 0.02, 0.0, 0.82)), LevelUpUi))
        .with_children(|p| {
            p.spawn(label(format!("*** LEVEL {level} ***"), 46.0, AMBER));
            p.spawn(label(
                "SELECT AN UPGRADE  (press 1 / 2 / 3 or click)",
                20.0,
                DIM_GREEN,
            ));
            p.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(24.0),
                margin: UiRect::top(Val::Px(24.0)),
                ..default()
            })
            .with_children(|row| {
                for (i, id) in choices.iter().enumerate() {
                    let stacks = up.stacks(*id);
                    row.spawn((
                        Button,
                        Node {
                            width: Val::Px(300.0),
                            height: Val::Px(190.0),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            padding: UiRect::all(Val::Px(14.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            row_gap: Val::Px(12.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.02, 0.1, 0.05)),
                        BorderColor(GREEN),
                        UpgradeButton(i),
                    ))
                    .with_children(|b| {
                        b.spawn(label(format!("[{}] {}", i + 1, id.name()), 24.0, AMBER));
                        b.spawn((
                            label(id.desc(), 18.0, GREEN),
                            TextLayout::new_with_justify(JustifyText::Center),
                        ));
                        if stacks > 0 {
                            b.spawn(label(format!("owned x{stacks}"), 16.0, DIM_GREEN));
                        }
                    });
                }
            });
        });
}

fn enter_levelup(
    mut commands: Commands,
    choices: Res<LevelUpChoices>,
    up: Res<Upgrades>,
    progress: Res<Progress>,
) {
    spawn_levelup_ui(&mut commands, &choices.0, &up, progress.level);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn levelup_input(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    bot: Option<Res<BotMode>>,
    mut choices: ResMut<LevelUpChoices>,
    mut up: ResMut<Upgrades>,
    mut vitals: ResMut<Vitals>,
    mut arsenal: ResMut<Arsenal>,
    mut progress: ResMut<Progress>,
    mut next: ResMut<NextState<Phase>>,
    mut sfx: EventWriter<PlaySfx>,
    ui: Query<Entity, With<LevelUpUi>>,
    mut buttons: Query<(&Interaction, &UpgradeButton, &mut BackgroundColor), Changed<Interaction>>,
) {
    let mut pick = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3]
        .iter()
        .position(|k| keys.just_pressed(*k));
    for (interaction, button, mut bg) in &mut buttons {
        match interaction {
            Interaction::Pressed => pick = Some(button.0),
            Interaction::Hovered => bg.0 = Color::srgb(0.06, 0.22, 0.1),
            Interaction::None => bg.0 = Color::srgb(0.02, 0.1, 0.05),
        }
    }
    if bot.is_some() {
        pick = Some(0);
    }
    let Some(i) = pick else {
        return;
    };
    let Some(id) = choices.0.get(i).copied() else {
        return;
    };
    apply_upgrade(id, &mut up, &mut vitals, &mut arsenal);
    sfx.write(PlaySfx::ui(Sfx::UiSelect));
    progress.pending = progress.pending.saturating_sub(1);
    if progress.pending > 0 {
        choices.0 = roll_choices(&up, &arsenal);
        for e in &ui {
            commands.entity(e).despawn();
        }
        spawn_levelup_ui(
            &mut commands,
            &choices.0,
            &up,
            progress.level - progress.pending + 1,
        );
    } else {
        next.set(Phase::Playing);
    }
}

fn enter_dead(
    mut commands: Commands,
    stats: Res<RunStats>,
    progress: Res<Progress>,
    mut high: ResMut<HighScore>,
    level: Option<Res<crate::level::Level>>,
) {
    let new_best = stats.score > high.0;
    if new_best {
        high.0 = stats.score;
        if let Err(err) = std::fs::write(SCORE_FILE, high.0.to_string()) {
            warn!("could not save high score: {err}");
        }
    }
    let theme = level.map_or("", |l| THEMES[l.theme].name);
    let mins = (stats.time / 60.0) as u32;
    let secs = (stats.time % 60.0) as u32;
    let accuracy_line = if stats.kills > 0 {
        format!(
            "HEADSHOTS         {} ({:.0}%)",
            stats.headshots,
            stats.headshots as f32 / stats.kills as f32 * 100.0
        )
    } else {
        "HEADSHOTS         0".to_string()
    };
    commands
        .spawn((full_screen(Color::srgba(0.12, 0.0, 0.0, 0.88)), DeadUi))
        .with_children(|p| {
            p.spawn(label("*** OPERATIVE DOWN ***", 48.0, RED));
            p.spawn(label(
                format!(
                    "FINAL SCORE       {:08}{}\nSECTOR REACHED    {:02} ({theme})\nENEMIES ELIMINATED {}\n{accuracy_line}\nEXECUTIONS        {}\nHIGHEST LEVEL     {}\nBEST COMBO        {}\nTIME SURVIVED     {mins:02}:{secs:02}\nDAMAGE TAKEN      {:.0}\nHIGH SCORE        {:08}",
                    stats.score,
                    if new_best { "  ** NEW HIGH SCORE **" } else { "" },
                    stats.floor,
                    stats.kills,
                    stats.executions,
                    progress.level,
                    stats.best_combo,
                    stats.damage_taken,
                    high.0,
                ),
                22.0,
                GREEN,
            ));
            p.spawn((
                label("[ENTER] / [R] RESTART RUN      [M] MAIN MENU", 24.0, AMBER),
                Node { margin: UiRect::top(Val::Px(20.0)), ..default() },
            ));
        });
}

fn dead_input(
    keys: Res<ButtonInput<KeyCode>>,
    bot: Option<Res<BotMode>>,
    mut next: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::KeyR) || bot.is_some() {
        next.set(AppState::Restart);
    }
    if keys.just_pressed(KeyCode::KeyM) {
        next.set(AppState::Menu);
    }
}

fn spawn_transition(mut commands: Commands) {
    commands
        .spawn((full_screen(Color::srgba(0.0, 0.0, 0.0, 0.92)), TransitionUi))
        .with_children(|p| {
            p.spawn((label("", 24.0, GREEN), TransitionText));
        });
}

fn transition_text(
    floor: Res<FloorState>,
    stats: Res<RunStats>,
    mut q: Query<&mut Text, With<TransitionText>>,
) {
    let full = format!(
        "> SECTOR {:02} NEUTRALIZED\n> BOUNTY AWARDED: +{}\n> UPLOADING COMBAT DATA ........ OK\n> HEALING NANOBOTS ............. OK\n> RESUPPLYING MAGAZINES ........ OK\n> GENERATING NEXT SITE ......... ",
        stats.floor,
        500 * stats.floor,
    );
    let shown = ((floor.transition_t / 1.3).clamp(0.0, 1.0) * full.len() as f32) as usize;
    let mut s: String = full.chars().take(shown).collect();
    if (floor.transition_t * 4.0) as i32 % 2 == 0 {
        s.push('_');
    }
    for mut t in &mut q {
        t.0 = s.clone();
    }
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuState>()
            .init_resource::<HighScore>()
            .add_systems(Startup, load_highscore)
            .add_systems(Update, cursor_control)
            .add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(OnExit(AppState::Menu), despawn_all::<MenuUi>)
            .add_systems(Update, menu_input.run_if(in_state(AppState::Menu)))
            .add_systems(OnEnter(AppState::Run), spawn_hud)
            .add_systems(
                OnExit(AppState::Run),
                (
                    despawn_all::<HudRoot>,
                    despawn_all::<PauseUi>,
                    despawn_all::<LevelUpUi>,
                    despawn_all::<DeadUi>,
                    despawn_all::<TransitionUi>,
                ),
            )
            .add_systems(
                Update,
                hud_update
                    .run_if(in_state(AppState::Run).and(resource_exists::<crate::level::Level>)),
            )
            .add_systems(OnEnter(Phase::Paused), spawn_pause)
            .add_systems(OnExit(Phase::Paused), despawn_all::<PauseUi>)
            .add_systems(Update, pause_input.run_if(in_state(Phase::Paused)))
            .add_systems(Update, pause_toggle.run_if(crate::core::playing))
            .add_systems(OnEnter(Phase::LevelUp), enter_levelup)
            .add_systems(OnExit(Phase::LevelUp), despawn_all::<LevelUpUi>)
            .add_systems(Update, levelup_input.run_if(in_state(Phase::LevelUp)))
            .add_systems(OnEnter(Phase::Dead), enter_dead)
            .add_systems(OnExit(Phase::Dead), despawn_all::<DeadUi>)
            .add_systems(Update, dead_input.run_if(in_state(Phase::Dead)))
            .add_systems(OnEnter(Phase::Transition), spawn_transition)
            .add_systems(OnExit(Phase::Transition), despawn_all::<TransitionUi>)
            .add_systems(Update, transition_text.run_if(in_state(Phase::Transition)));
        let _ = GenRequest::default;
    }
}
