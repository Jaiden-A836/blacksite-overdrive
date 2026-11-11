//! Detailed retro in-run HUD with framed panels and meters.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::audio::Sfx;
use crate::core::{horizontal, CameraFx, PlaySfx, Player, RunStats, Vitals};
use crate::director::FloorState;
use crate::enemy::{kind_name, Enemy};
use crate::level::THEMES;
use crate::progression::{Combo, Progress, Wallet};
use crate::weapons::{Arsenal, Chainsaw, GrenadeLoadout, MeleeState, WeaponFamily};

use super::minimap::{spawn_minimap_panel, Minimap};
use super::style::{
    button_chrome, hud_panel, just_clicked, label, BtnTone, AMBER, CYAN, DIM_GREEN, GREEN,
    HUD_PANEL, METER_TRACK, MUTED, RED,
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
    Alt,
    Dash,
    Banner,
    Arrow,
    Boosts,
    Hint,
    Hitmarker,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum HudBar {
    Hp,
    Armor,
    Xp,
    Ammo,
    Alt,
    Combo,
}

#[derive(Component)]
pub(super) struct HurtOverlay;

#[derive(Component, Clone, Copy)]
pub(super) struct HudFamilyBtn(WeaponFamily);

#[derive(Component)]
pub(super) struct HudArsenalPanel;

#[derive(SystemParam)]
pub(super) struct HudGear<'w> {
    arsenal: Res<'w, Arsenal>,
    melee: Res<'w, MeleeState>,
    saw: Res<'w, Chainsaw>,
    nades: Res<'w, GrenadeLoadout>,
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
        border: UiRect::all(Val::Px(2.0)),
        ..default()
    }
}

fn meter(parent: &mut ChildSpawnerCommands, title: &str, color: Color, bar: HudBar) {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(3.0),
            ..default()
        })
        .with_children(|col| {
            col.spawn(label(title, 11.0, MUTED));
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(12.0),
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
        });
}

pub fn spawn_hud(mut commands: Commands, map: Res<Minimap>) {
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

            // Mission / objective
            root.spawn(hud_panel(Node {
                width: Val::Px(320.0),
                max_width: Val::Percent(42.0),
                ..frame(Some(14.0), None, Some(12.0), None)
            }))
            .with_children(|p| {
                p.spawn(label("MISSION UPLINK", 11.0, DIM_GREEN));
                p.spawn((label("", 16.0, GREEN), HudText::Sector));
                p.spawn((label("", 14.0, AMBER), HudText::Objective));
                p.spawn((label("", 13.0, CYAN), HudText::Arrow));
            });

            // Score / combo
            root.spawn((Node {
                position_type: PositionType::Absolute,
                top: Val::Px(10.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },))
                .with_children(|wrap| {
                    wrap.spawn(hud_panel(Node {
                        width: Val::Px(260.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                        row_gap: Val::Px(4.0),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    }))
                    .with_children(|p| {
                        p.spawn(label("SCORE", 11.0, DIM_GREEN));
                        p.spawn((
                            label("00000000", 28.0, GREEN),
                            HudText::Score,
                            TextLayout::new_with_justify(JustifyText::Center),
                        ));
                        p.spawn((label("", 14.0, AMBER), HudText::Combo));
                        meter(p, "COMBO HEAT", AMBER, HudBar::Combo);
                    });
                });

            // Run stats
            root.spawn(hud_panel(Node {
                width: Val::Px(170.0),
                ..frame(None, Some(14.0), Some(12.0), None)
            }))
            .with_children(|p| {
                p.spawn(label("OPS LOG", 11.0, DIM_GREEN));
                p.spawn((label("", 14.0, GREEN), HudText::Kills));
                p.spawn((label("", 14.0, GREEN), HudText::Time));
                p.spawn((label("", 14.0, CYAN), HudText::Level));
                p.spawn((label("", 14.0, AMBER), HudText::Coins));
            });

            // Vitals
            root.spawn(hud_panel(Node {
                width: Val::Px(280.0),
                max_width: Val::Percent(40.0),
                ..frame(Some(14.0), None, None, Some(14.0))
            }))
            .with_children(|p| {
                p.spawn(label("VITALS", 11.0, DIM_GREEN));
                meter(p, "INTEGRITY", GREEN, HudBar::Hp);
                meter(p, "ARMOR", CYAN, HudBar::Armor);
                meter(p, "XP", AMBER, HudBar::Xp);
                p.spawn((label("", 13.0, CYAN), HudText::Boosts));
            });

            // Weapon (hidden on shop floors so the catalog cannot ghost over it)
            root.spawn((
                hud_panel(Node {
                    width: Val::Px(300.0),
                    max_width: Val::Percent(42.0),
                    ..frame(None, Some(14.0), None, Some(14.0))
                }),
                HudArsenalPanel,
            ))
            .with_children(|p| {
                p.spawn(label("ARSENAL", 11.0, DIM_GREEN));
                p.spawn((label("", 20.0, AMBER), HudText::WeaponName));
                p.spawn((label("", 14.0, GREEN), HudText::Ammo));
                meter(p, "MAG", AMBER, HudBar::Ammo);
                p.spawn((label("", 13.0, CYAN), HudText::Alt));
                meter(p, "ALT CHARGE", CYAN, HudBar::Alt);
                p.spawn((label("", 12.0, MUTED), HudText::Dash));
                p.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(6.0),
                    margin: UiRect::top(Val::Px(4.0)),
                    ..default()
                })
                .with_children(|row| {
                    for family in WeaponFamily::ALL {
                        row.spawn((
                            button_chrome(BtnTone::Primary),
                            HudFamilyBtn(family),
                            Node {
                                flex_grow: 1.0,
                                height: Val::Px(34.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                        ))
                        .with_children(|b| {
                            b.spawn(label(format!("{}", family.key() + 1), 16.0, GREEN));
                        });
                    }
                });
                p.spawn((
                    label("TAB: pointer mode  ·  click 1-4 chips", 11.0, MUTED),
                    HudText::Hint,
                ));
            });

            // Banner
            root.spawn((
                label("", 36.0, AMBER),
                HudText::Banner,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Percent(22.0),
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
                        width: Val::Px(22.0),
                        height: Val::Px(22.0),
                        border: UiRect::all(Val::Px(1.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor(Color::srgba(0.4, 1.0, 0.5, 0.55)),
                ))
                .with_children(|box_| {
                    box_.spawn(label("+", 18.0, Color::srgba(0.45, 1.0, 0.55, 0.95)));
                });
                c.spawn((
                    label("X", 34.0, Color::srgba(1.0, 1.0, 1.0, 0.0)),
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

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn hud_update(
    stats: Res<RunStats>,
    vitals: Res<Vitals>,
    progress: Res<Progress>,
    combo: Res<Combo>,
    gear: HudGear,
    wallet: Res<Wallet>,
    cam_fx: Res<CameraFx>,
    floor: Res<FloorState>,
    level: Option<Res<crate::level::Level>>,
    player: Query<(&Transform, &Player)>,
    enemies: Query<(&Transform, &Enemy)>,
    goods: Query<(&Transform, &crate::shop::ShopGood)>,
    mut texts: Query<(&HudText, &mut Text, &mut TextColor)>,
    mut bars: Query<(&HudBar, &mut Node, &mut BackgroundColor)>,
    mut hurt: Query<&mut BackgroundColor, (With<HurtOverlay>, Without<HudBar>)>,
    mut arsenal_panel: Query<&mut Visibility, With<HudArsenalPanel>>,
) {
    let Ok((ptf, pl)) = player.single() else {
        return;
    };
    let arsenal_vis = if floor.is_shop {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    for mut vis in &mut arsenal_panel {
        if *vis != arsenal_vis {
            *vis = arsenal_vis;
        }
    }
    let needed = (floor.total as f32 * 0.55).ceil() as u32;
    let theme = level.as_ref().map_or("", |l| THEMES[l.theme].name);
    let kind = gear.arsenal.kind();
    let def = kind.def();
    let slot = gear.arsenal.slots[kind.index()];
    let family = kind.family();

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
    let dead = floor.total.saturating_sub(alive);
    let near_good = goods
        .iter()
        .find(|(tf, _)| horizontal(tf.translation - ptf.translation).length() < 3.5);
    let (target, label_text) = if floor.is_shop {
        if let Some((tf, g)) = near_good {
            (
                Some(horizontal(tf.translation - ptf.translation)),
                format!("{}  {}c", g.offer.label(), g.cost),
            )
        } else {
            (
                Some(horizontal(floor.exit_pos - ptf.translation)),
                "BLACK MARKET OPEN".to_string(),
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
            "<<<"
        } else if rel < -0.4 {
            ">>>"
        } else {
            "^^^"
        };
        format!("{dir}  {label_text}  {:.0}m", d.length())
    });

    let boosts = {
        let mut s = String::new();
        if vitals.dmg_boost > 0.0 {
            s += &format!("DMG x1.5 {:.0}s  ", vitals.dmg_boost);
        }
        if vitals.speed_boost > 0.0 {
            s += &format!("SPD+ {:.0}s  ", vitals.speed_boost);
        }
        if s.is_empty() {
            s.push_str("NO ACTIVE BOOSTS");
        }
        s
    };

    let ammo_cap = Arsenal::cap(kind, 1.0);
    let ammo_line = if slot.ammo == 0 {
        "NO AMMO".to_string()
    } else {
        format!("AMMO  {:>3} / {:<3}", slot.ammo, ammo_cap)
    };
    let alt_line = if gear.arsenal.charge > 0.05 {
        format!("ALT {}  CHARGING", def.secondary.label)
    } else if gear.arsenal.alt_cd > 0.0 {
        format!("ALT CD {:.1}s", gear.arsenal.alt_cd)
    } else {
        format!("ALT  {}", def.secondary.label)
    };
    let dash = if pl.dash_cd <= 0.0 {
        "DASH READY".to_string()
    } else {
        format!("DASH  {:.1}s", pl.dash_cd)
    };
    let mins = (stats.time / 60.0) as u32;
    let secs = (stats.time % 60.0) as u32;
    let mag_ratio = if ammo_cap > 0 {
        slot.ammo as f32 / ammo_cap as f32
    } else {
        1.0
    };
    let combo_ratio = if combo.count > 1 {
        (combo.multiplier() / 5.0).clamp(0.05, 1.0)
    } else {
        0.0
    };

    for (hud, mut text, mut color) in &mut texts {
        match *hud {
            HudText::Sector => {
                write_text(&mut text, format!("SECTOR {:02} // {theme}", stats.floor))
            }
            HudText::Objective => {
                if floor.is_shop {
                    write_text(
                        &mut text,
                        format!("BLACK MARKET  ·  {}c wallet", wallet.coins),
                    );
                    write_text_color(&mut color, AMBER);
                } else if floor.exit_open {
                    write_text(&mut text, format!("EXIT OPEN  ·  hostiles left {alive}"));
                    write_text_color(&mut color, GREEN);
                } else {
                    write_text(
                        &mut text,
                        format!("NEUTRALIZE  {dead}/{needed}  ·  remain {alive}"),
                    );
                    write_text_color(&mut color, AMBER);
                }
            }
            HudText::Score => {
                write_text(&mut text, format!("{:08}", stats.score));
                write_text_color(&mut color, if combo.count > 4 { AMBER } else { GREEN });
            }
            HudText::Combo => {
                write_text(
                    &mut text,
                    if combo.count > 1 {
                        format!("COMBO x{:.1}  ({})", combo.multiplier(), combo.count)
                    } else {
                        "COMBO IDLE".to_string()
                    },
                );
            }
            HudText::Kills => write_text(&mut text, format!("KILLS   {}", stats.kills)),
            HudText::Time => write_text(&mut text, format!("TIME    {mins:02}:{secs:02}")),
            HudText::Level => write_text(&mut text, format!("LEVEL   {}", progress.level)),
            HudText::Coins => write_text(&mut text, format!("COINS   {}", wallet.coins)),
            HudText::WeaponName => {
                let nade = gear.nades.kind();
                let nade_count = gear.nades.slots[nade.index()].count;
                let punch = if gear.melee.charge_ratio() >= 1.0 {
                    "HEAVY"
                } else if gear.melee.holding {
                    "CHARGING"
                } else {
                    "STUN"
                };
                let saw = if gear.saw.sawing {
                    format!("SAW {:.0}", gear.saw.fuel)
                } else {
                    format!("FUEL {:.0}", gear.saw.fuel)
                };
                write_text(
                    &mut text,
                    format!(
                        "{}  [{}]\n{}  ·  {}  ·  {} x{}",
                        def.name,
                        family.name(),
                        punch,
                        saw,
                        nade.name(),
                        nade_count
                    ),
                );
            }
            HudText::Ammo => {
                write_text(&mut text, ammo_line.clone());
                write_text_color(&mut color, if slot.ammo == 0 { RED } else { GREEN });
            }
            HudText::Alt => write_text(&mut text, alt_line.clone()),
            HudText::Dash => write_text(&mut text, dash.clone()),
            HudText::Banner => {
                write_text(&mut text, cam_fx.banner.clone());
                write_text_color(
                    &mut color,
                    AMBER.with_alpha((cam_fx.banner_t * 2.0).clamp(0.0, 1.0)),
                );
            }
            HudText::Arrow => write_text(&mut text, arrow.clone()),
            HudText::Boosts => write_text(&mut text, boosts.clone()),
            HudText::Hint => {
                write_text(
                    &mut text,
                    if floor.is_shop {
                        "SHOP  ·  LMB terminal for catalog  ·  aim + LMB buys stock".to_string()
                    } else {
                        "hold R chainsaw  ·  F stun/glory  ·  hold F heavy  ·  G nade".to_string()
                    },
                );
            }
            HudText::Hitmarker => {
                write_text_color(
                    &mut color,
                    if cam_fx.hitmarker_head {
                        RED
                    } else {
                        Color::WHITE
                    }
                    .with_alpha(cam_fx.hitmarker.clamp(0.0, 1.0)),
                );
            }
        }
    }

    for (bar, mut node, mut bg) in &mut bars {
        match *bar {
            HudBar::Hp => {
                set_bar(&mut node, vitals.hp / vitals.max_hp.max(1.0));
                write_bg(
                    &mut bg,
                    if vitals.hp < vitals.max_hp * 0.3 {
                        RED
                    } else {
                        GREEN
                    },
                );
            }
            HudBar::Armor => set_bar(&mut node, vitals.armor / vitals.max_armor.max(1.0)),
            HudBar::Xp => set_bar(&mut node, progress.xp / progress.next.max(1.0)),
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
        }
    }

    for mut bg in &mut hurt {
        let low = if vitals.hp < vitals.max_hp * 0.3 {
            0.12
        } else {
            0.0
        };
        let next = if cam_fx.kill_flash > 0.0 {
            Color::srgba(1.0, 0.75, 0.25, cam_fx.kill_flash * 0.32)
        } else if cam_fx.heal > 0.0 {
            Color::srgba(0.1, 1.0, 0.3, cam_fx.heal * 0.18)
        } else {
            Color::srgba(1.0, 0.0, 0.0, cam_fx.hurt * 0.4 + low)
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
