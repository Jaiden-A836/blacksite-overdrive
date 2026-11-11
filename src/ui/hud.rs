//! Icon-first retro in-run HUD — readable vitals / arsenal docks.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::audio::Sfx;
use crate::core::{horizontal, CameraFx, PlaySfx, Player, RunStats, Vitals};
use crate::director::FloorState;
use crate::enemy::{kind_name, Enemy};
use crate::item_sprites::{ItemIcon, ItemSprites};
use crate::level::THEMES;
use crate::progression::{Combo, Progress, Wallet};
use crate::weapons::{Arsenal, Chainsaw, GrenadeLoadout, MeleeState, WeaponFamily};

use super::minimap::{spawn_minimap_panel, Minimap};
use super::style::{
    button_chrome, glow_label, hud_panel, just_clicked, label, BtnTone, AMBER, CYAN, DIM_GREEN,
    GREEN, HUD_PANEL, METER_TRACK, MUTED, RED,
};

#[derive(Component)]
pub struct HudRoot;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum HudText {
    Sector,
    Objective,
    Score,
    Combo,
    Kills,
    Time,
    Level,
    Coins,
    WeaponName,
    Ammo,
    Hp,
    Armor,
    Fuel,
    Nades,
    Alt,
    Dash,
    Banner,
    Arrow,
    Boosts,
    Hint,
    Hitmarker,
    Punch,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum HudBar {
    Hp,
    Armor,
    Xp,
    Ammo,
    Alt,
    Combo,
    Fuel,
}

#[derive(Component)]
pub(super) struct HurtOverlay;

#[derive(Component, Clone, Copy)]
pub(super) struct HudFamilyBtn(WeaponFamily);

#[derive(Component)]
pub(super) struct HudArsenalPanel;

#[derive(Component)]
pub(super) struct HudWeaponIcon;

#[derive(Component)]
pub(super) struct HudNadeIcon;

#[derive(Component)]
pub(super) struct HudBoostDmg;

#[derive(Component)]
pub(super) struct HudBoostSpd;

#[derive(SystemParam)]
pub(super) struct HudGear<'w> {
    arsenal: Res<'w, Arsenal>,
    melee: Res<'w, MeleeState>,
    saw: Res<'w, Chainsaw>,
    nades: Res<'w, GrenadeLoadout>,
}

#[derive(SystemParam)]
pub(super) struct HudRun<'w> {
    stats: Res<'w, RunStats>,
    vitals: Res<'w, Vitals>,
    progress: Res<'w, Progress>,
    combo: Res<'w, Combo>,
    wallet: Res<'w, Wallet>,
    cam_fx: Res<'w, CameraFx>,
    floor: Res<'w, FloorState>,
    sprites: Res<'w, ItemSprites>,
}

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
            if let Some((color, kind)) = bar {
                row.spawn((
                    Node {
                        flex_grow: 1.0,
                        height: Val::Px(14.0),
                        border: UiRect::all(Val::Px(1.0)),
                        padding: UiRect::all(Val::Px(1.0)),
                        ..default()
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
                        kind,
                    ));
                });
            }
        });
}

fn thin_meter(parent: &mut ChildSpawnerCommands, color: Color, bar: HudBar) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(10.0),
                border: UiRect::all(Val::Px(1.0)),
                padding: UiRect::all(Val::Px(1.0)),
                ..default()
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

pub fn spawn_hud(mut commands: Commands, map: Res<Minimap>, sprites: Res<ItemSprites>) {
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
                    row.spawn((
                        Node {
                            flex_grow: 1.0,
                            height: Val::Px(10.0),
                            border: UiRect::all(Val::Px(1.0)),
                            padding: UiRect::all(Val::Px(1.0)),
                            ..default()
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
                            BackgroundColor(AMBER),
                            HudBar::Xp,
                        ));
                    });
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
                    width: Val::Px(340.0),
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
                    row.spawn((
                        Node {
                            flex_grow: 1.0,
                            height: Val::Px(10.0),
                            border: UiRect::all(Val::Px(1.0)),
                            padding: UiRect::all(Val::Px(1.0)),
                            ..default()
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
                            BackgroundColor(GREEN),
                            HudBar::Fuel,
                        ));
                    });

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
                        "TAB pointer  ·  R saw  ·  F stun/glory  ·  hold F blast  ·  G nade",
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

fn set_bar(node: &mut Mut<Node>, ratio: f32) {
    let width = Val::Percent((ratio.clamp(0.0, 1.0) * 100.0).round());
    if node.width != width {
        node.width = width;
    }
}

fn write_text(text: &mut Mut<Text>, next: String) {
    if text.0 != next {
        text.0 = next;
    }
}

fn write_text_color(color: &mut Mut<TextColor>, next: Color) {
    if color.0 != next {
        color.0 = next;
    }
}

fn write_bg(color: &mut Mut<BackgroundColor>, next: Color) {
    if color.0 != next {
        color.0 = next;
    }
}

fn set_vis(vis: &mut Visibility, show: bool) {
    let next = if show {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    if *vis != next {
        *vis = next;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn hud_update(
    run: HudRun,
    gear: HudGear,
    level: Option<Res<crate::level::Level>>,
    player: Query<(&Transform, &Player)>,
    enemies: Query<(&Transform, &Enemy)>,
    goods: Query<(&Transform, &crate::shop::ShopGood)>,
    mut texts: Query<(&HudText, &mut Text, &mut TextColor)>,
    mut bars: Query<(&HudBar, &mut Node, &mut BackgroundColor)>,
    mut hurt: Query<&mut BackgroundColor, (With<HurtOverlay>, Without<HudBar>)>,
    mut arsenal_panel: Query<&mut Visibility, With<HudArsenalPanel>>,
    mut weapon_icon: Query<&mut ImageNode, (With<HudWeaponIcon>, Without<HudNadeIcon>)>,
    mut nade_icon: Query<&mut ImageNode, (With<HudNadeIcon>, Without<HudWeaponIcon>)>,
    mut boost_dmg: Query<
        &mut Visibility,
        (
            With<HudBoostDmg>,
            Without<HudArsenalPanel>,
            Without<HudBoostSpd>,
        ),
    >,
    mut boost_spd: Query<
        &mut Visibility,
        (
            With<HudBoostSpd>,
            Without<HudArsenalPanel>,
            Without<HudBoostDmg>,
        ),
    >,
) {
    let Ok((ptf, pl)) = player.single() else {
        return;
    };
    let arsenal_vis = if run.floor.is_shop {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    for mut vis in &mut arsenal_panel {
        if *vis != arsenal_vis {
            *vis = arsenal_vis;
        }
    }
    let needed = (run.floor.total as f32 * 0.55).ceil() as u32;
    let theme = level.as_ref().map_or("", |l| THEMES[l.theme].name);
    let kind = gear.arsenal.kind();
    let def = kind.def();
    let slot = gear.arsenal.slots[kind.index()];
    let family = kind.family();
    let nade = gear.nades.kind();
    let nade_count = gear.nades.slots[nade.index()].count;

    for mut img in &mut weapon_icon {
        let next = run.sprites.image(ItemIcon::from_family(family));
        if img.image != next {
            img.image = next;
        }
    }
    for mut img in &mut nade_icon {
        let next = run.sprites.image(ItemIcon::from_nade(nade));
        if img.image != next {
            img.image = next;
        }
    }
    for mut vis in &mut boost_dmg {
        set_vis(&mut vis, run.vitals.dmg_boost > 0.0);
    }
    for mut vis in &mut boost_spd {
        set_vis(&mut vis, run.vitals.speed_boost > 0.0);
    }

    let mut alive = 0u32;
    let mut nearest: Option<(Vec3, crate::core::EnemyKind)> = None;
    let mut nearest_d = f32::MAX;
    for (t, e) in &enemies {
        alive += 1;
        let d = horizontal(t.translation - ptf.translation);
        let len = d.length_squared();
        if len < nearest_d {
            nearest_d = len;
            nearest = Some((d, e.kind));
        }
    }
    let dead = run.floor.total.saturating_sub(alive);
    let near_good = goods
        .iter()
        .find(|(tf, _)| horizontal(tf.translation - ptf.translation).length() < 3.5);
    let (target, label_text) = if run.floor.is_shop {
        if let Some((tf, g)) = near_good {
            (
                Some(horizontal(tf.translation - ptf.translation)),
                format!("{}  {}c", g.offer.label(), g.cost),
            )
        } else {
            (
                Some(horizontal(run.floor.exit_pos - ptf.translation)),
                "BLACK MARKET OPEN".to_string(),
            )
        }
    } else if run.floor.exit_open {
        (
            Some(horizontal(run.floor.exit_pos - ptf.translation)),
            "EXIT".to_string(),
        )
    } else if let Some((d, k)) = nearest {
        (Some(d), kind_name(k).to_string())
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
            "<<"
        } else if rel < -0.4 {
            ">>"
        } else {
            "^^"
        };
        format!("{dir}  {label_text}  {:.0}m", d.length())
    });

    let boosts = {
        let mut s = String::new();
        if run.vitals.dmg_boost > 0.0 {
            s += &format!("{:.0}s  ", run.vitals.dmg_boost);
        }
        if run.vitals.speed_boost > 0.0 {
            s += &format!("{:.0}s", run.vitals.speed_boost);
        }
        s
    };

    let ammo_cap = Arsenal::cap(kind, 1.0);
    let ammo_line = if slot.ammo == 0 {
        "---".to_string()
    } else {
        format!("{}", slot.ammo)
    };
    let alt_line = if gear.arsenal.charge > 0.05 {
        format!("{}  CHARGING", def.secondary.label)
    } else if gear.arsenal.alt_cd > 0.0 {
        format!("ALT  {:.1}s", gear.arsenal.alt_cd)
    } else {
        format!("ALT  {}", def.secondary.label)
    };
    let dash = if pl.dash_cd <= 0.0 {
        "RDY".to_string()
    } else {
        format!("{:.1}", pl.dash_cd)
    };
    let mins = (run.stats.time / 60.0) as u32;
    let secs = (run.stats.time % 60.0) as u32;
    let mag_ratio = if ammo_cap > 0 {
        slot.ammo as f32 / ammo_cap as f32
    } else {
        1.0
    };
    let combo_ratio = if run.combo.count > 1 {
        (run.combo.multiplier() / 5.0).clamp(0.05, 1.0)
    } else {
        0.0
    };
    let fuel_ratio = gear.saw.ratio();
    let punch = if gear.melee.charge_ratio() >= 1.0 {
        "FIST BLAST READY"
    } else if gear.melee.holding {
        "CHARGING BLAST"
    } else {
        "STUN / GLORY"
    };

    for (hud, mut text, mut color) in &mut texts {
        match *hud {
            HudText::Sector => {
                write_text(&mut text, format!("S{:02}  {theme}", run.stats.floor));
            }
            HudText::Objective => {
                if run.floor.is_shop {
                    write_text(&mut text, format!("MARKET  ·  {}c", run.wallet.coins));
                    write_text_color(&mut color, AMBER);
                } else if run.floor.exit_open {
                    write_text(&mut text, format!("EXIT OPEN  ·  {alive} left"));
                    write_text_color(&mut color, GREEN);
                } else {
                    write_text(
                        &mut text,
                        format!("CLEAR  {dead}/{needed}  ·  {alive} live"),
                    );
                    write_text_color(&mut color, AMBER);
                }
            }
            HudText::Score => {
                write_text(&mut text, format!("{:08}", run.stats.score));
                write_text_color(&mut color, if run.combo.count > 4 { AMBER } else { GREEN });
            }
            HudText::Combo => {
                write_text(
                    &mut text,
                    if run.combo.count > 1 {
                        format!("x{:.1}  ({})", run.combo.multiplier(), run.combo.count)
                    } else {
                        String::new()
                    },
                );
            }
            HudText::Kills => write_text(&mut text, format!("{}", run.stats.kills)),
            HudText::Time => write_text(&mut text, format!("{mins:02}:{secs:02}")),
            HudText::Level => write_text(&mut text, format!("{}", run.progress.level)),
            HudText::Coins => write_text(&mut text, format!("{}", run.wallet.coins)),
            HudText::WeaponName => {
                write_text(&mut text, format!("{}  [{}]", def.name, family.name()));
            }
            HudText::Punch => write_text(&mut text, punch.to_string()),
            HudText::Hp => {
                write_text(&mut text, format!("{:.0}", run.vitals.hp));
                write_text_color(
                    &mut color,
                    if run.vitals.hp < run.vitals.max_hp * 0.3 {
                        RED
                    } else {
                        GREEN
                    },
                );
            }
            HudText::Armor => write_text(&mut text, format!("{:.0}", run.vitals.armor)),
            HudText::Ammo => {
                write_text(&mut text, ammo_line.clone());
                write_text_color(&mut color, if slot.ammo == 0 { RED } else { GREEN });
            }
            HudText::Fuel => {
                write_text(&mut text, format!("{}", gear.saw.charges));
                write_text_color(
                    &mut color,
                    if gear.saw.sawing {
                        AMBER
                    } else if fuel_ratio < 0.2 {
                        RED
                    } else {
                        GREEN
                    },
                );
            }
            HudText::Nades => write_text(&mut text, format!("x{nade_count}")),
            HudText::Alt => write_text(&mut text, alt_line.clone()),
            HudText::Dash => {
                write_text(&mut text, dash.clone());
                write_text_color(&mut color, if pl.dash_cd <= 0.0 { CYAN } else { MUTED });
            }
            HudText::Banner => {
                write_text(&mut text, run.cam_fx.banner.clone());
                write_text_color(
                    &mut color,
                    AMBER.with_alpha((run.cam_fx.banner_t * 2.0).clamp(0.0, 1.0)),
                );
            }
            HudText::Arrow => write_text(&mut text, arrow.clone()),
            HudText::Boosts => write_text(&mut text, boosts.clone()),
            HudText::Hint => {
                write_text(
                    &mut text,
                    if run.floor.is_shop {
                        "LMB terminal · aim + LMB buys".to_string()
                    } else {
                        "R saw · F stun/glory · hold F blast · G nade".to_string()
                    },
                );
            }
            HudText::Hitmarker => {
                write_text_color(
                    &mut color,
                    if run.cam_fx.hitmarker_head {
                        RED
                    } else {
                        Color::WHITE
                    }
                    .with_alpha(run.cam_fx.hitmarker.clamp(0.0, 1.0)),
                );
            }
        }
    }

    for (bar, mut node, mut bg) in &mut bars {
        match *bar {
            HudBar::Hp => {
                set_bar(&mut node, run.vitals.hp / run.vitals.max_hp.max(1.0));
                write_bg(
                    &mut bg,
                    if run.vitals.hp < run.vitals.max_hp * 0.3 {
                        RED
                    } else {
                        GREEN
                    },
                );
            }
            HudBar::Armor => {
                set_bar(&mut node, run.vitals.armor / run.vitals.max_armor.max(1.0));
            }
            HudBar::Xp => set_bar(&mut node, run.progress.xp / run.progress.next.max(1.0)),
            HudBar::Ammo => {
                set_bar(&mut node, mag_ratio);
                write_bg(&mut bg, if mag_ratio < 0.25 { RED } else { AMBER });
            }
            HudBar::Alt => set_bar(
                &mut node,
                if gear.arsenal.charge > 0.05 {
                    gear.arsenal.charge
                } else if gear.arsenal.alt_cd > 0.0 {
                    0.0
                } else {
                    1.0
                },
            ),
            HudBar::Combo => set_bar(&mut node, combo_ratio),
            HudBar::Fuel => {
                set_bar(&mut node, fuel_ratio);
                write_bg(
                    &mut bg,
                    if gear.saw.sawing {
                        AMBER
                    } else if fuel_ratio < 0.2 {
                        RED
                    } else {
                        GREEN
                    },
                );
            }
        }
    }

    for mut bg in &mut hurt {
        let low = if run.vitals.hp < run.vitals.max_hp * 0.3 {
            0.12
        } else {
            0.0
        };
        let next = if run.cam_fx.kill_flash > 0.0 {
            Color::srgba(1.0, 0.75, 0.25, run.cam_fx.kill_flash * 0.32)
        } else if run.cam_fx.heal > 0.0 {
            Color::srgba(0.1, 1.0, 0.3, run.cam_fx.heal * 0.18)
        } else {
            Color::srgba(1.0, 0.0, 0.0, run.cam_fx.hurt * 0.4 + low)
        };
        if bg.0 != next {
            bg.0 = next;
        }
    }
}

pub fn hud_family_clicks(
    mut arsenal: ResMut<Arsenal>,
    mut sfx: EventWriter<PlaySfx>,
    mut q: Query<(
        &Interaction,
        &HudFamilyBtn,
        &mut BorderColor,
        &mut BackgroundColor,
    )>,
) {
    let active = arsenal.kind().family();
    for (interaction, btn, mut border, mut bg) in &mut q {
        let owned = btn
            .0
            .variants()
            .iter()
            .any(|k| arsenal.slots[k.index()].owned);
        if !owned {
            bg.0 = Color::srgb(0.03, 0.05, 0.04);
            border.0 = MUTED;
        } else if btn.0 == active {
            bg.0 = Color::srgb(0.12, 0.28, 0.16);
            border.0 = AMBER;
        } else {
            bg.0 = HUD_PANEL;
            border.0 = DIM_GREEN;
        }
        if just_clicked(interaction) && arsenal.select_family(btn.0) {
            sfx.write(PlaySfx::ui(Sfx::Switch));
        }
    }
}
