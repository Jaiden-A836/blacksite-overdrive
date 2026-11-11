//! HUD layout: the static node tree spawned when a run starts.

use bevy::prelude::*;

use super::{
    HudArsenalPanel, HudBar, HudBoostDmg, HudBoostSpd, HudFamilyBtn, HudNadeIcon, HudRoot, HudText,
    HudWeaponIcon, HurtOverlay,
};
use crate::item_sprites::{ItemIcon, ItemSprites};
use crate::ui::minimap::{spawn_minimap_panel, Minimap};
use crate::ui::style::{
    button_chrome, glow_label, hud_panel, label, BtnTone, AMBER, CYAN, DIM_GREEN, GREEN,
    METER_TRACK, MUTED, RED,
};
use crate::weapons::WeaponFamily;

fn frame(left: Option<f32>, right: Option<f32>, top: Option<f32>, bottom: Option<f32>) -> Node {
    let px = |v: Option<f32>| v.map_or(Val::Auto, Val::Px);
    Node {
        position_type: PositionType::Absolute,
        left: px(left),
        right: px(right),
        top: px(top),
        bottom: px(bottom),
        flex_direction: FlexDirection::Column,
        padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)),
        row_gap: Val::Px(6.0),
        border: UiRect::all(Val::Px(3.0)),
        ..default()
    }
}

fn icon_node(size: f32, handle: Handle<Image>) -> impl Bundle {
    (
        ImageNode {
            image: handle,
            color: Color::WHITE,
            ..default()
        },
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

#[allow(clippy::too_many_arguments)]
fn icon_stat_row(
    parent: &mut ChildSpawnerCommands,
    sprites: &ItemSprites,
    icon: ItemIcon,
    icon_size: f32,
    value: HudText,
    value_size: f32,
    value_color: Color,
    bar: Option<(Color, HudBar)>,
) {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn(icon_node(icon_size, sprites.image(icon)));
            row.spawn((
                label("0", value_size, value_color),
                value,
                Node {
                    min_width: Val::Px(52.0),
                    ..default()
                },
            ));
            if let Some((color, bar)) = bar {
                row_meter(row, color, bar, 14.0);
            }
        });
}

/// Bordered meter track whose fill bar is tagged with `bar`.
fn meter(parent: &mut ChildSpawnerCommands, color: Color, bar: HudBar, track: Node) {
    parent
        .spawn((
            Node {
                border: UiRect::all(Val::Px(1.0)),
                padding: UiRect::all(Val::Px(1.0)),
                ..track
            },
            BackgroundColor(METER_TRACK),
            BorderColor(DIM_GREEN),
        ))
        .with_children(|track| {
            track.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(color),
                bar,
            ));
        });
}

/// Full-width thin meter.
fn thin_meter(parent: &mut ChildSpawnerCommands, color: Color, bar: HudBar) {
    meter(
        parent,
        color,
        bar,
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(10.0),
            ..default()
        },
    );
}

/// Meter that fills the rest of a row.
fn row_meter(parent: &mut ChildSpawnerCommands, color: Color, bar: HudBar, height: f32) {
    meter(
        parent,
        color,
        bar,
        Node {
            flex_grow: 1.0,
            height: Val::Px(height),
            ..default()
        },
    );
}

fn chip(
    parent: &mut ChildSpawnerCommands,
    sprites: &ItemSprites,
    icon: ItemIcon,
    value: HudText,
    tint: Color,
) {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(4.0),
                padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.06, 0.04, 0.72)),
            BorderColor(DIM_GREEN),
            BorderRadius::ZERO,
        ))
        .with_children(|c| {
            c.spawn(icon_node(22.0, sprites.image(icon)));
            c.spawn((label("0", 14.0, tint), value));
        });
}

pub(in crate::ui) fn spawn_hud(
    mut commands: Commands,
    map: Res<Minimap>,
    sprites: Res<ItemSprites>,
) {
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
        .with_children(|root| {
            spawn_minimap_panel(root, &map);
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 0.0, 0.0, 0.0)),
                HurtOverlay,
            ));

            // Top-left: mission
            root.spawn(hud_panel(Node {
                width: Val::Px(300.0),
                max_width: Val::Percent(38.0),
                ..frame(Some(12.0), None, Some(10.0), None)
            }))
            .with_children(|p| {
                p.spawn((label("", 15.0, GREEN), HudText::Sector));
                p.spawn((label("", 13.0, AMBER), HudText::Objective));
                p.spawn((label("", 12.0, CYAN), HudText::Arrow));
            });

            // Top-center: score
            root.spawn((Node {
                position_type: PositionType::Absolute,
                top: Val::Px(8.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },))
                .with_children(|wrap| {
                    wrap.spawn(hud_panel(Node {
                        width: Val::Px(220.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                        row_gap: Val::Px(3.0),
                        border: UiRect::all(Val::Px(3.0)),
                        ..default()
                    }))
                    .with_children(|p| {
                        p.spawn((
                            glow_label("00000000", 26.0, GREEN),
                            HudText::Score,
                            TextLayout::new_with_justify(JustifyText::Center),
                        ));
                        p.spawn((label("", 12.0, AMBER), HudText::Combo));
                        thin_meter(p, AMBER, HudBar::Combo);
                    });
                });

            // Top-right: ops chips (minimap sits below)
            root.spawn(hud_panel(Node {
                width: Val::Px(178.0),
                ..frame(None, Some(12.0), Some(10.0), None)
            }))
            .with_children(|p| {
                p.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(6.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    chip(row, &sprites, ItemIcon::Skull, HudText::Kills, GREEN);
                    chip(row, &sprites, ItemIcon::Clock, HudText::Time, GREEN);
                    chip(row, &sprites, ItemIcon::Xp, HudText::Level, CYAN);
                    chip(row, &sprites, ItemIcon::Coin, HudText::Coins, AMBER);
                    chip(row, &sprites, ItemIcon::Life, HudText::Lives, RED);
                });
            });

            // Bottom-left: vitals dock
            root.spawn(hud_panel(Node {
                width: Val::Px(320.0),
                max_width: Val::Percent(44.0),
                ..frame(Some(12.0), None, None, Some(12.0))
            }))
            .with_children(|p| {
                icon_stat_row(
                    p,
                    &sprites,
                    ItemIcon::Medkit,
                    40.0,
                    HudText::Hp,
                    30.0,
                    GREEN,
                    Some((GREEN, HudBar::Hp)),
                );
                icon_stat_row(
                    p,
                    &sprites,
                    ItemIcon::Armor,
                    32.0,
                    HudText::Armor,
                    22.0,
                    CYAN,
                    Some((CYAN, HudBar::Armor)),
                );
                p.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(icon_node(22.0, sprites.image(ItemIcon::Xp)));
                    row_meter(row, AMBER, HudBar::Xp, 10.0);
                });
                p.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    min_height: Val::Px(22.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        icon_node(20.0, sprites.image(ItemIcon::Damage)),
                        HudBoostDmg,
                        Visibility::Hidden,
                    ));
                    row.spawn((
                        icon_node(20.0, sprites.image(ItemIcon::Speed)),
                        HudBoostSpd,
                        Visibility::Hidden,
                    ));
                    row.spawn((label("", 12.0, CYAN), HudText::Boosts));
                });
            });

            // Bottom-right: arsenal dock
            root.spawn((
                hud_panel(Node {
                    width: Val::Px(400.0),
                    max_width: Val::Percent(46.0),
                    ..frame(None, Some(12.0), None, Some(12.0))
                }),
                HudArsenalPanel,
            ))
            .with_children(|p| {
                p.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        icon_node(44.0, sprites.image(ItemIcon::Sidearm)),
                        HudWeaponIcon,
                    ));
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(2.0),
                        flex_grow: 1.0,
                        ..default()
                    })
                    .with_children(|col| {
                        col.spawn((label("", 18.0, AMBER), HudText::WeaponName));
                        col.spawn((label("", 12.0, MUTED), HudText::Punch));
                    });
                });

                icon_stat_row(
                    p,
                    &sprites,
                    ItemIcon::Ammo,
                    32.0,
                    HudText::Ammo,
                    26.0,
                    GREEN,
                    Some((AMBER, HudBar::Ammo)),
                );

                p.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.0),
                    ..default()
                })
                .with_children(|col| {
                    col.spawn((label("", 12.0, CYAN), HudText::Alt));
                    thin_meter(col, CYAN, HudBar::Alt);
                });

                p.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(icon_node(24.0, sprites.image(ItemIcon::Chainsaw)));
                    row.spawn((
                        label("100", 14.0, GREEN),
                        HudText::Fuel,
                        Node {
                            min_width: Val::Px(36.0),
                            ..default()
                        },
                    ));
                    row_meter(row, GREEN, HudBar::Fuel, 10.0);

                    row.spawn((
                        icon_node(22.0, sprites.image(ItemIcon::NadeFrag)),
                        HudNadeIcon,
                    ));
                    row.spawn((label("0", 14.0, AMBER), HudText::Nades));

                    row.spawn(icon_node(20.0, sprites.image(ItemIcon::Dash)));
                    row.spawn((label("", 12.0, CYAN), HudText::Dash));
                });

                p.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(6.0),
                    margin: UiRect::top(Val::Px(2.0)),
                    ..default()
                })
                .with_children(|row| {
                    for family in WeaponFamily::ALL {
                        row.spawn((
                            button_chrome(BtnTone::Primary),
                            HudFamilyBtn(family),
                            Node {
                                flex_grow: 1.0,
                                height: Val::Px(40.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(2.0)),
                                column_gap: Val::Px(4.0),
                                flex_direction: FlexDirection::Row,
                                ..default()
                            },
                        ))
                        .with_children(|b| {
                            b.spawn(icon_node(
                                22.0,
                                sprites.image(ItemIcon::from_family(family)),
                            ));
                            b.spawn(label(format!("{}", family.key() + 1), 12.0, GREEN));
                        });
                    }
                });
                p.spawn((
                    label(
                        "TAB pointer  |  R saw  |  F stun/glory  |  hold F blast  |  G nade (hold=charge)",
                        10.0,
                        MUTED,
                    ),
                    HudText::Hint,
                ));
            });

            // Banner
            root.spawn((
                label("", 34.0, AMBER),
                HudText::Banner,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Percent(20.0),
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                TextLayout::new_with_justify(JustifyText::Center),
            ));

            // Crosshair
            root.spawn(Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|c| {
                c.spawn((
                    Node {
                        width: Val::Px(18.0),
                        height: Val::Px(18.0),
                        border: UiRect::all(Val::Px(1.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor(Color::srgba(0.4, 1.0, 0.5, 0.55)),
                ))
                .with_children(|box_| {
                    box_.spawn(label("+", 16.0, Color::srgba(0.45, 1.0, 0.55, 0.95)));
                });
                c.spawn((
                    label("X", 30.0, Color::srgba(1.0, 1.0, 1.0, 0.0)),
                    HudText::Hitmarker,
                    Node {
                        position_type: PositionType::Absolute,
                        ..default()
                    },
                ));
            });
        });
}
