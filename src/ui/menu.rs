//! Mouse-first main menu and settings screens.

use bevy::app::AppExit;
use bevy::prelude::*;

use crate::audio::Sfx;
use crate::core::{AppState, PlaySfx, Settings};

use super::style::{
    button_chrome, full_screen, glow_label, just_clicked, label, panel, BtnTone, AMBER, CYAN,
    DIM_GREEN, GREEN, MUTED, RED, SCREEN_BG,
};
use super::HighScore;

#[derive(Component)]
pub struct MenuUi;

#[derive(Component, Clone, Copy)]
pub(super) enum MenuAction {
    NewRun,
    OpenSettings,
    Quit,
    Back,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum SettingField {
    Sensitivity,
    Music,
    Sfx,
    Fov,
}

#[derive(Component, Clone, Copy)]
pub(super) struct SettingAdj {
    field: SettingField,
    delta: f32,
}

#[derive(Component)]
pub(super) struct SettingValue(SettingField);

pub fn spawn_menu(mut commands: Commands, high: Res<HighScore>) {
    build_main(&mut commands, high.0);
}

fn build_main(commands: &mut Commands, high: u64) {
    commands
        .spawn((full_screen(SCREEN_BG), MenuUi))
        .with_children(|root| {
            root.spawn(panel(520.0, 92.0)).with_children(|p| {
                title_block(p);
                menu_btn(p, MenuAction::NewRun, "NEW RUN", BtnTone::Primary, 64.0);
                menu_btn(
                    p,
                    MenuAction::OpenSettings,
                    "SETTINGS",
                    BtnTone::Primary,
                    52.0,
                );
                menu_btn(p, MenuAction::Quit, "QUIT", BtnTone::Danger, 52.0);
                p.spawn((
                    label(format!("HIGH SCORE  {high:08}"), 18.0, CYAN),
                    centered(),
                    Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        margin: UiRect::top(Val::Px(10.0)),
                        ..default()
                    },
                ));
                p.spawn((
                    label(
                        "WASD move  ·  mouse aim  ·  LMB fire  ·  RMB alt  ·  1-4 weapons  ·  ESC pause",
                        13.0,
                        MUTED,
                    ),
                    centered(),
                    Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        margin: UiRect::top(Val::Px(4.0)),
                        ..default()
                    },
                ));
            });
        });
}

fn title_block(p: &mut ChildSpawnerCommands) {
    p.spawn((
        glow_label("BLACKSITE", 52.0, GREEN),
        centered(),
        Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
    ));
    p.spawn((
        glow_label("OVERDRIVE", 34.0, AMBER),
        centered(),
        Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            margin: UiRect::bottom(Val::Px(4.0)),
            ..default()
        },
    ));
    p.spawn((
        label("// DEEP COVER OPERATIVE PROTOCOL //", 14.0, DIM_GREEN),
        centered(),
        Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            margin: UiRect::bottom(Val::Px(10.0)),
            ..default()
        },
    ));
}

fn centered() -> TextLayout {
    TextLayout::new_with_justify(JustifyText::Center)
}

fn menu_btn(
    parent: &mut ChildSpawnerCommands,
    action: MenuAction,
    title: &str,
    tone: BtnTone,
    height: f32,
) {
    let color = match tone {
        BtnTone::Primary => GREEN,
        BtnTone::Danger => RED,
    };
    parent
        .spawn((
            button_chrome(tone),
            action,
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(height),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(3.0)),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                ..default()
            },
        ))
        .with_children(|b| {
            b.spawn(label(title, 24.0, color));
        });
}

fn build_settings(commands: &mut Commands, settings: &Settings) {
    commands
        .spawn((full_screen(SCREEN_BG), MenuUi))
        .with_children(|root| {
            root.spawn(panel(560.0, 94.0)).with_children(|p| {
                p.spawn((
                    label("SETTINGS", 36.0, AMBER),
                    centered(),
                    Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        margin: UiRect::bottom(Val::Px(8.0)),
                        ..default()
                    },
                ));
                setting_row(
                    p,
                    "MOUSE SENSITIVITY",
                    SettingField::Sensitivity,
                    format_setting(SettingField::Sensitivity, settings),
                );
                setting_row(
                    p,
                    "MUSIC VOLUME",
                    SettingField::Music,
                    format_setting(SettingField::Music, settings),
                );
                setting_row(
                    p,
                    "SFX VOLUME",
                    SettingField::Sfx,
                    format_setting(SettingField::Sfx, settings),
                );
                setting_row(
                    p,
                    "FIELD OF VIEW",
                    SettingField::Fov,
                    format_setting(SettingField::Fov, settings),
                );
                p.spawn((
                    button_chrome(BtnTone::Primary),
                    MenuAction::Back,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(52.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(2.0)),
                        margin: UiRect::top(Val::Px(8.0)),
                        ..default()
                    },
                ))
                .with_children(|b| {
                    b.spawn(label("BACK", 22.0, GREEN));
                });
            });
        });
}

fn setting_row(parent: &mut ChildSpawnerCommands, title: &str, field: SettingField, value: String) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(52.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(12.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.03, 0.07, 0.05)),
            BorderColor(DIM_GREEN),
        ))
        .with_children(|row| {
            row.spawn((
                label(title, 16.0, DIM_GREEN),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
            ));
            row.spawn((
                label(value, 20.0, AMBER),
                SettingValue(field),
                Node {
                    min_width: Val::Px(84.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                centered(),
            ));
            row.spawn((
                button_chrome(BtnTone::Primary),
                SettingAdj { field, delta: -1.0 },
                Node {
                    width: Val::Px(40.0),
                    height: Val::Px(40.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
            ))
            .with_children(|b| {
                b.spawn(label("-", 26.0, GREEN));
            });
            row.spawn((
                button_chrome(BtnTone::Primary),
                SettingAdj { field, delta: 1.0 },
                Node {
                    width: Val::Px(40.0),
                    height: Val::Px(40.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
            ))
            .with_children(|b| {
                b.spawn(label("+", 26.0, GREEN));
            });
        });
}

fn format_setting(field: SettingField, settings: &Settings) -> String {
    match field {
        SettingField::Sensitivity => format!("{:.1}", settings.sensitivity),
        SettingField::Music => format!("{:.0}%", settings.music * 100.0),
        SettingField::Sfx => format!("{:.0}%", settings.sfx * 100.0),
        SettingField::Fov => format!("{:.0}", settings.fov),
    }
}

fn apply_delta(field: SettingField, settings: &mut Settings, delta: f32) {
    match field {
        SettingField::Sensitivity => {
            settings.sensitivity = (settings.sensitivity + delta * 0.1).clamp(0.2, 3.0);
        }
        SettingField::Music => {
            settings.music = (settings.music + delta * 0.1).clamp(0.0, 1.0);
        }
        SettingField::Sfx => {
            settings.sfx = (settings.sfx + delta * 0.1).clamp(0.0, 1.0);
        }
        SettingField::Fov => {
            settings.fov = (settings.fov + delta * 5.0).clamp(80.0, 110.0);
        }
    }
}

fn clear_menu(commands: &mut Commands, ui: &Query<Entity, With<MenuUi>>) {
    for e in ui {
        commands.entity(e).despawn();
    }
}

#[allow(clippy::too_many_arguments)]
pub fn menu_actions(
    mut commands: Commands,
    mut next: ResMut<NextState<AppState>>,
    mut exit: EventWriter<AppExit>,
    mut sfx: EventWriter<PlaySfx>,
    mut settings: ResMut<Settings>,
    high: Res<HighScore>,
    ui: Query<Entity, With<MenuUi>>,
    actions: Query<(&Interaction, &MenuAction), Changed<Interaction>>,
    adjusts: Query<(&Interaction, &SettingAdj), Changed<Interaction>>,
    mut values: Query<(&SettingValue, &mut Text)>,
) {
    for (interaction, adj) in &adjusts {
        if !just_clicked(interaction) {
            continue;
        }
        apply_delta(adj.field, &mut settings, adj.delta);
        sfx.write(PlaySfx::ui(Sfx::UiMove));
        for (sv, mut text) in &mut values {
            if sv.0 == adj.field {
                text.0 = format_setting(adj.field, &settings);
            }
        }
    }

    for (interaction, action) in &actions {
        if !just_clicked(interaction) {
            continue;
        }
        sfx.write(PlaySfx::ui(Sfx::UiSelect));
        match *action {
            MenuAction::NewRun => next.set(AppState::Run),
            MenuAction::Quit => {
                exit.write(AppExit::Success);
            }
            MenuAction::OpenSettings => {
                clear_menu(&mut commands, &ui);
                build_settings(&mut commands, &settings);
            }
            MenuAction::Back => {
                clear_menu(&mut commands, &ui);
                build_main(&mut commands, high.0);
            }
        }
    }
}
