//! Shared menu chrome: colors, labels, panels, and clickable buttons.

use bevy::prelude::*;

pub const GREEN: Color = Color::srgb(0.35, 1.0, 0.45);
pub const DIM_GREEN: Color = Color::srgb(0.18, 0.55, 0.28);
pub const AMBER: Color = Color::srgb(1.0, 0.75, 0.2);
pub const RED: Color = Color::srgb(1.0, 0.28, 0.22);
pub const CYAN: Color = Color::srgb(0.3, 0.9, 1.0);
pub const MUTED: Color = Color::srgb(0.45, 0.55, 0.48);

pub const SCREEN_BG: Color = Color::srgb(0.02, 0.035, 0.03);
pub const PANEL_BG: Color = Color::srgba(0.04, 0.08, 0.06, 0.94);
pub const BUTTON_BG: Color = Color::srgb(0.05, 0.12, 0.08);
pub const BUTTON_HOVER: Color = Color::srgb(0.09, 0.24, 0.14);
pub const BUTTON_PRESS: Color = Color::srgb(0.14, 0.34, 0.18);
pub const DANGER_BG: Color = Color::srgb(0.16, 0.04, 0.04);
pub const DANGER_HOVER: Color = Color::srgb(0.28, 0.08, 0.08);
pub const DANGER_PRESS: Color = Color::srgb(0.38, 0.1, 0.1);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnTone {
    Primary,
    Danger,
}

#[derive(Component, Clone, Copy)]
pub struct MenuBtn {
    pub tone: BtnTone,
}

pub fn label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(color),
    )
}

pub fn full_screen(bg: Color) -> impl Bundle {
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
            row_gap: Val::Px(12.0),
            ..default()
        },
        BackgroundColor(bg),
    )
}

pub fn corner(
    left: Option<f32>,
    right: Option<f32>,
    top: Option<f32>,
    bottom: Option<f32>,
) -> Node {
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

pub fn panel(width: f32, max_width_pct: f32) -> impl Bundle {
    (
        Node {
            width: Val::Px(width),
            max_width: Val::Percent(max_width_pct),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            padding: UiRect::axes(Val::Px(28.0), Val::Px(24.0)),
            row_gap: Val::Px(14.0),
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BackgroundColor(PANEL_BG),
        BorderColor(DIM_GREEN),
    )
}

pub fn btn_colors(tone: BtnTone) -> (Color, Color) {
    match tone {
        BtnTone::Primary => (BUTTON_BG, GREEN),
        BtnTone::Danger => (DANGER_BG, RED),
    }
}

/// Interactive button chrome without layout. Caller supplies `Node`.
pub fn button_chrome(tone: BtnTone) -> impl Bundle {
    let (bg, border) = btn_colors(tone);
    (
        Button,
        MenuBtn { tone },
        BackgroundColor(bg),
        BorderColor(border),
    )
}

pub fn button_visuals(
    mut q: Query<
        (
            &Interaction,
            &MenuBtn,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        Changed<Interaction>,
    >,
) {
    for (interaction, btn, mut bg, mut border) in &mut q {
        let (idle, hover, press, edge) = match btn.tone {
            BtnTone::Primary => (BUTTON_BG, BUTTON_HOVER, BUTTON_PRESS, GREEN),
            BtnTone::Danger => (DANGER_BG, DANGER_HOVER, DANGER_PRESS, RED),
        };
        match *interaction {
            Interaction::Pressed => {
                bg.0 = press;
                border.0 = AMBER;
            }
            Interaction::Hovered => {
                bg.0 = hover;
                border.0 = AMBER;
            }
            Interaction::None => {
                bg.0 = idle;
                border.0 = edge;
            }
        }
    }
}

pub fn just_clicked(interaction: &Interaction) -> bool {
    matches!(*interaction, Interaction::Pressed)
}
