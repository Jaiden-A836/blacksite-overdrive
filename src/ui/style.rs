//! Shared menu chrome: phosphor CRT colors, terminal panels, and clickable buttons.

use bevy::prelude::*;

pub const GREEN: Color = Color::srgb(0.42, 1.0, 0.48);
pub const DIM_GREEN: Color = Color::srgb(0.14, 0.48, 0.26);
pub const AMBER: Color = Color::srgb(1.0, 0.72, 0.18);
pub const RED: Color = Color::srgb(1.0, 0.32, 0.22);
pub const CYAN: Color = Color::srgb(0.35, 0.92, 1.0);
pub const MUTED: Color = Color::srgb(0.42, 0.58, 0.48);

pub const SCREEN_BG: Color = Color::srgb(0.015, 0.03, 0.022);
pub const PANEL_BG: Color = Color::srgba(0.03, 0.07, 0.045, 0.96);
pub const HUD_PANEL: Color = Color::srgba(0.012, 0.055, 0.03, 0.9);
pub const METER_TRACK: Color = Color::srgb(0.03, 0.08, 0.05);
pub const BUTTON_BG: Color = Color::srgb(0.04, 0.11, 0.07);
pub const BUTTON_HOVER: Color = Color::srgb(0.08, 0.22, 0.13);
pub const BUTTON_PRESS: Color = Color::srgb(0.12, 0.32, 0.17);
pub const DANGER_BG: Color = Color::srgb(0.15, 0.04, 0.04);
pub const DANGER_HOVER: Color = Color::srgb(0.26, 0.07, 0.07);
pub const DANGER_PRESS: Color = Color::srgb(0.36, 0.1, 0.1);
/// Soft outer CRT rim around panels.
pub const PANEL_OUTLINE: Color = Color::srgba(0.2, 0.75, 0.35, 0.4);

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

/// Slight phosphor glow for primary HUD / title readout text.
pub fn glow_label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(color),
        TextShadow {
            color: Color::srgba(0.2, 0.85, 0.35, 0.45),
            offset: Vec2::new(1.0, 1.0),
        },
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

pub fn panel(width: f32, max_width_pct: f32) -> impl Bundle {
    (
        Node {
            width: Val::Px(width),
            max_width: Val::Percent(max_width_pct),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            padding: UiRect::axes(Val::Px(26.0), Val::Px(22.0)),
            row_gap: Val::Px(14.0),
            border: UiRect::all(Val::Px(3.0)),
            ..default()
        },
        BackgroundColor(PANEL_BG),
        BorderColor(DIM_GREEN),
        BorderRadius::ZERO,
        Outline::new(Val::Px(1.0), Val::Px(2.0), PANEL_OUTLINE),
    )
}

/// Compact framed HUD block used by the in-run chrome.
pub fn hud_panel(node: Node) -> impl Bundle {
    (
        node,
        BackgroundColor(HUD_PANEL),
        BorderColor(DIM_GREEN),
        BorderRadius::ZERO,
        Outline::new(Val::Px(1.0), Val::Px(1.0), PANEL_OUTLINE),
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
        BorderRadius::ZERO,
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
