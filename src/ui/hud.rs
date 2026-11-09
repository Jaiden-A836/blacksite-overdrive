//! In-run HUD overlays.

use bevy::prelude::*;

use crate::core::{horizontal, CameraFx, Player, RunStats, Vitals};
use crate::director::FloorState;
use crate::enemy::{kind_name, Enemy};
use crate::level::THEMES;
use crate::progression::{Combo, Progress, Wallet};
use crate::weapons::{Arsenal, WeaponFamily};

use super::style::{corner, label, AMBER, CYAN, GREEN, RED};

#[derive(Component)]
pub struct HudRoot;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hud {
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
pub(super) struct HurtOverlay;

pub fn spawn_hud(mut commands: Commands) {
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
pub fn hud_update(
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
