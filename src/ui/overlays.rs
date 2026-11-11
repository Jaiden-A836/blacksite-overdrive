//! Pause, level-up, death, and sector transition overlays.

use bevy::prelude::*;

use crate::audio::Sfx;
use crate::core::{AppState, BotMode, DebugCheats, Phase, PlaySfx, RunStats, Vitals};
use crate::director::FloorState;
use crate::level::THEMES;
use crate::progression::{
    apply_upgrade, roll_choices, LevelUpChoices, Progress, UpgradeId, Upgrades,
};
use crate::weapons::Arsenal;

use super::style::{
    button_chrome, full_screen, glow_label, just_clicked, label, panel, BtnTone, AMBER, BUTTON_BG,
    BUTTON_HOVER, BUTTON_PRESS, DIM_GREEN, GREEN, MUTED, RED,
};
use super::{HighScore, SCORE_FILE};

#[derive(Component)]
pub struct PauseUi;

#[derive(Component)]
pub struct LevelUpUi;

#[derive(Component)]
pub(super) struct UpgradeButton(usize);

#[derive(Component)]
pub(super) struct LevelUpAccept;

/// Currently highlighted upgrade card; applied only via Accept / Enter.
#[derive(Resource, Default)]
pub struct LevelUpPick(pub Option<usize>);

#[derive(Component)]
pub struct DeadUi;

#[derive(Component)]
pub struct TransitionUi;

#[derive(Component)]
pub(super) struct TransitionText;

#[derive(Component, Clone, Copy)]
pub(super) enum PauseAction {
    Resume,
    Abort,
}

#[derive(Component, Clone, Copy)]
pub(super) enum DeadAction {
    Restart,
    Menu,
}

pub fn spawn_pause(mut commands: Commands) {
    commands
        .spawn((full_screen(Color::srgba(0.0, 0.03, 0.0, 0.82)), PauseUi))
        .with_children(|root| {
            root.spawn(panel(420.0, 90.0)).with_children(|p| {
                p.spawn((
                    glow_label("PAUSED", 42.0, GREEN),
                    TextLayout::new_with_justify(JustifyText::Center),
                    Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        margin: UiRect::bottom(Val::Px(8.0)),
                        ..default()
                    },
                ));
                overlay_btn(p, PauseAction::Resume, "RESUME", BtnTone::Primary, GREEN);
                overlay_btn(p, PauseAction::Abort, "ABORT TO MENU", BtnTone::Danger, RED);
                p.spawn((
                    label("ESC resumes  ·  M returns to menu", 14.0, MUTED),
                    TextLayout::new_with_justify(JustifyText::Center),
                    Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        margin: UiRect::top(Val::Px(6.0)),
                        ..default()
                    },
                ));
            });
        });
}

fn overlay_btn<A: Component>(
    parent: &mut ChildSpawnerCommands,
    action: A,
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
                height: Val::Px(54.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(3.0)),
                ..default()
            },
        ))
        .with_children(|b| {
            b.spawn(label(title, 22.0, color));
        });
}

pub fn pause_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut next: ResMut<NextState<Phase>>,
    mut app: ResMut<NextState<AppState>>,
    mut sfx: EventWriter<PlaySfx>,
    actions: Query<(&Interaction, &PauseAction), Changed<Interaction>>,
) {
    for (interaction, action) in &actions {
        if !just_clicked(interaction) {
            continue;
        }
        sfx.write(PlaySfx::ui(Sfx::UiSelect));
        match *action {
            PauseAction::Resume => next.set(Phase::Playing),
            PauseAction::Abort => app.set(AppState::Menu),
        }
    }
    if keys.just_pressed(KeyCode::Escape) {
        next.set(Phase::Playing);
    }
    if keys.just_pressed(KeyCode::KeyM) {
        app.set(AppState::Menu);
    }
}

pub fn pause_toggle(
    keys: Res<ButtonInput<KeyCode>>,
    debug: Res<DebugCheats>,
    mut next: ResMut<NextState<Phase>>,
) {
    // Debug console owns Esc / backtick while open.
    if debug.open {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        next.set(Phase::Paused);
    }
}

fn spawn_levelup_ui(commands: &mut Commands, choices: &[UpgradeId], up: &Upgrades, level: u32) {
    commands
        .spawn((full_screen(Color::srgba(0.0, 0.02, 0.0, 0.84)), LevelUpUi))
        .with_children(|root| {
            root.spawn((
                label(format!("LEVEL {level}"), 44.0, AMBER),
                TextLayout::new_with_justify(JustifyText::Center),
            ));
            root.spawn((
                label("SELECT AN UPGRADE", 18.0, DIM_GREEN),
                TextLayout::new_with_justify(JustifyText::Center),
                Node {
                    margin: UiRect::bottom(Val::Px(8.0)),
                    ..default()
                },
            ));
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(18.0),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|row| {
                for (i, id) in choices.iter().enumerate() {
                    let stacks = up.stacks(*id);
                    row.spawn((
                        Button,
                        Node {
                            width: Val::Px(280.0),
                            min_height: Val::Px(180.0),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            padding: UiRect::all(Val::Px(16.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            row_gap: Val::Px(10.0),
                            ..default()
                        },
                        BackgroundColor(BUTTON_BG),
                        BorderColor(GREEN),
                        UpgradeButton(i),
                    ))
                    .with_children(|b| {
                        b.spawn(label(format!("[{}] {}", i + 1, id.name()), 22.0, AMBER));
                        b.spawn((
                            label(id.desc(), 16.0, GREEN),
                            TextLayout::new_with_justify(JustifyText::Center),
                        ));
                        if stacks > 0 {
                            b.spawn(label(format!("owned x{stacks}"), 14.0, MUTED));
                        }
                    });
                }
            });
            root.spawn((
                button_chrome(BtnTone::Primary),
                LevelUpAccept,
                Node {
                    width: Val::Px(280.0),
                    height: Val::Px(54.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.0)),
                    margin: UiRect::top(Val::Px(6.0)),
                    ..default()
                },
            ))
            .with_children(|b| {
                b.spawn(label("ACCEPT  [ENTER]", 22.0, GREEN));
            });
            root.spawn((
                label(
                    "click a card  |  1 / 2 / 3 to select  |  ENTER to confirm",
                    14.0,
                    MUTED,
                ),
                TextLayout::new_with_justify(JustifyText::Center),
                Node {
                    margin: UiRect::top(Val::Px(4.0)),
                    ..default()
                },
            ));
        });
}

pub fn enter_levelup(
    mut commands: Commands,
    choices: Res<LevelUpChoices>,
    up: Res<Upgrades>,
    progress: Res<Progress>,
    mut pick: ResMut<LevelUpPick>,
) {
    pick.0 = None;
    spawn_levelup_ui(&mut commands, &choices.0, &up, progress.level);
}

fn paint_levelup_cards(
    pick: &LevelUpPick,
    buttons: &mut Query<(
        &Interaction,
        &UpgradeButton,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    for (interaction, button, mut bg, mut border) in buttons.iter_mut() {
        let selected = pick.0 == Some(button.0);
        match *interaction {
            Interaction::Pressed | Interaction::Hovered => {
                bg.0 = BUTTON_HOVER;
                border.0 = AMBER;
            }
            Interaction::None if selected => {
                bg.0 = BUTTON_PRESS;
                border.0 = AMBER;
            }
            Interaction::None => {
                bg.0 = BUTTON_BG;
                border.0 = GREEN;
            }
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn levelup_input(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    bot: Option<Res<BotMode>>,
    mut choices: ResMut<LevelUpChoices>,
    mut up: ResMut<Upgrades>,
    mut vitals: ResMut<Vitals>,
    mut arsenal: ResMut<Arsenal>,
    mut saw: ResMut<crate::weapons::Chainsaw>,
    mut nades: ResMut<crate::weapons::GrenadeLoadout>,
    mut progress: ResMut<Progress>,
    mut next: ResMut<NextState<Phase>>,
    mut pick: ResMut<LevelUpPick>,
    mut sfx: EventWriter<PlaySfx>,
    ui: Query<Entity, With<LevelUpUi>>,
    mut cards: Query<(
        &Interaction,
        &UpgradeButton,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    accept: Query<&Interaction, (With<LevelUpAccept>, Changed<Interaction>)>,
) {
    let mut selected = pick.0;
    for (interaction, button, _, _) in &cards {
        if just_clicked(interaction) {
            selected = Some(button.0);
        }
    }
    for (i, key) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3]
        .into_iter()
        .enumerate()
    {
        if keys.just_pressed(key) {
            selected = Some(i);
        }
    }
    if selected != pick.0 {
        pick.0 = selected;
        if selected.is_some() {
            sfx.write(PlaySfx::ui(Sfx::UiSelect));
        }
    }
    paint_levelup_cards(&pick, &mut cards);

    let accept_click = accept.iter().any(just_clicked);
    let confirm = accept_click
        || keys.just_pressed(KeyCode::Enter)
        || keys.just_pressed(KeyCode::NumpadEnter)
        || bot.is_some();
    if !confirm {
        return;
    }
    let i = if bot.is_some() {
        pick.0.unwrap_or(0)
    } else {
        let Some(i) = pick.0 else {
            return;
        };
        i
    };
    let Some(id) = choices.0.get(i).copied() else {
        return;
    };
    apply_upgrade(id, &mut up, &mut vitals, &mut arsenal, &mut saw, &mut nades);
    sfx.write(PlaySfx::ui(Sfx::UiSelect));
    progress.pending = progress.pending.saturating_sub(1);
    pick.0 = None;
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

pub fn enter_dead(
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
        .spawn((full_screen(Color::srgba(0.1, 0.0, 0.0, 0.88)), DeadUi))
        .with_children(|root| {
            root.spawn(panel(560.0, 94.0)).with_children(|p| {
                p.spawn((
                    label("OPERATIVE DOWN", 40.0, RED),
                    TextLayout::new_with_justify(JustifyText::Center),
                    Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                ));
                if new_best {
                    p.spawn((
                        label("** NEW HIGH SCORE **", 20.0, AMBER),
                        TextLayout::new_with_justify(JustifyText::Center),
                        Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                    ));
                }
                p.spawn((
                    label(
                        format!(
                            "FINAL SCORE       {:08}\nSECTOR REACHED    {:02} ({theme})\nENEMIES ELIMINATED {}\n{accuracy_line}\nEXECUTIONS        {}\nHIGHEST LEVEL     {}\nBEST COMBO        {}\nTIME SURVIVED     {mins:02}:{secs:02}\nDAMAGE TAKEN      {:.0}\nHIGH SCORE        {:08}",
                            stats.score,
                            stats.floor,
                            stats.kills,
                            stats.executions,
                            progress.level,
                            stats.best_combo,
                            stats.damage_taken,
                            high.0,
                        ),
                        18.0,
                        GREEN,
                    ),
                    Node {
                        margin: UiRect::vertical(Val::Px(8.0)),
                        ..default()
                    },
                ));
                overlay_btn(p, DeadAction::Restart, "RESTART RUN", BtnTone::Primary, GREEN);
                overlay_btn(p, DeadAction::Menu, "MAIN MENU", BtnTone::Danger, RED);
            });
        });
}

pub fn dead_input(
    keys: Res<ButtonInput<KeyCode>>,
    bot: Option<Res<BotMode>>,
    mut next: ResMut<NextState<AppState>>,
    mut sfx: EventWriter<PlaySfx>,
    actions: Query<(&Interaction, &DeadAction), Changed<Interaction>>,
) {
    for (interaction, action) in &actions {
        if !just_clicked(interaction) {
            continue;
        }
        sfx.write(PlaySfx::ui(Sfx::UiSelect));
        match *action {
            DeadAction::Restart => next.set(AppState::Restart),
            DeadAction::Menu => next.set(AppState::Menu),
        }
    }
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::KeyR) || bot.is_some() {
        next.set(AppState::Restart);
    }
    if keys.just_pressed(KeyCode::KeyM) {
        next.set(AppState::Menu);
    }
}

pub fn spawn_transition(mut commands: Commands) {
    commands
        .spawn((full_screen(Color::srgba(0.0, 0.0, 0.0, 0.92)), TransitionUi))
        .with_children(|p| {
            p.spawn(panel(520.0, 90.0)).with_children(|box_| {
                box_.spawn((
                    label("SECTOR CLEAR", 28.0, AMBER),
                    TextLayout::new_with_justify(JustifyText::Center),
                    Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        margin: UiRect::bottom(Val::Px(10.0)),
                        ..default()
                    },
                ));
                box_.spawn((label("", 18.0, GREEN), TransitionText));
            });
        });
}

pub fn transition_text(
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
