//! Icon-first retro in-run HUD: vitals and arsenal docks, mission readout, crosshair.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::audio::Sfx;
use crate::core::{horizontal, CameraFx, PlaySfx, Player, RunStats, Vitals};
use crate::director::FloorState;
use crate::enemy::{kind_name, Enemy};
use crate::item_sprites::{ItemIcon, ItemSprites};
use crate::level::{Level, THEMES};
use crate::progression::{Combo, Progress, Upgrades, Wallet};
use crate::weapons::{Arsenal, Chainsaw, GrenadeLoadout, MeleeState, WeaponFamily};

use super::style::{just_clicked, AMBER, CYAN, DIM_GREEN, GREEN, HUD_PANEL, MUTED, RED};

mod layout;

pub(super) use layout::spawn_hud;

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
    Lives,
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
    up: Res<'w, Upgrades>,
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
    level: Option<Res<Level>>,
    player: Query<(&Transform, &Player)>,
    enemies: Query<(&Transform, &Enemy)>,
    terminals: Query<&Transform, With<crate::shop::ShopTerminal>>,
    mut texts: Query<(&HudText, &mut Text, &mut TextColor)>,
    mut bars: Query<(&HudBar, &mut Node, &mut BackgroundColor)>,
    mut hurt: Query<&mut BackgroundColor, (With<HurtOverlay>, Without<HudBar>)>,
    mut weapon_icon: Query<&mut ImageNode, (With<HudWeaponIcon>, Without<HudNadeIcon>)>,
    mut nade_icon: Query<&mut ImageNode, (With<HudNadeIcon>, Without<HudWeaponIcon>)>,
    mut boost_dmg: Query<&mut Visibility, (With<HudBoostDmg>, Without<HudBoostSpd>)>,
    mut boost_spd: Query<&mut Visibility, (With<HudBoostSpd>, Without<HudBoostDmg>)>,
) {
    let Ok((ptf, pl)) = player.single() else {
        return;
    };
    let needed = run.floor.kills_needed();
    let theme = level.as_ref().map_or("", |l| THEMES[l.theme].name);
    let kind = gear.arsenal.kind();
    let def = kind.def();
    let ammo = gear.arsenal.ammo();
    let family = kind.family();
    let nade_count = gear.nades.count;

    for mut img in &mut weapon_icon {
        let next = run.sprites.image(ItemIcon::from_family(family));
        if img.image != next {
            img.image = next;
        }
    }
    for mut img in &mut nade_icon {
        let next = run.sprites.image(ItemIcon::NadeFrag);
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
    let (target, label_text) = if run.floor.is_shop {
        if let Some(tf) = terminals.iter().next() {
            (
                Some(horizontal(tf.translation - ptf.translation)),
                "TERMINAL  |  LMB TO SHOP".to_string(),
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
        let mut parts = Vec::new();
        if run.vitals.dmg_boost > 0.0 {
            parts.push(format!("DMG {:.0}", run.vitals.dmg_boost));
        }
        if run.vitals.speed_boost > 0.0 {
            parts.push(format!("SPD {:.0}", run.vitals.speed_boost));
        }
        if run.vitals.rapid_boost > 0.0 {
            parts.push(format!("RPD {:.0}", run.vitals.rapid_boost));
        }
        if run.vitals.resist_boost > 0.0 {
            parts.push(format!("RES {:.0}", run.vitals.resist_boost));
        }
        if run.vitals.jump_boost > 0.0 {
            parts.push(format!("JMP {:.0}", run.vitals.jump_boost));
        }
        if run.vitals.magnet_boost > 0.0 {
            parts.push(format!("MAG {:.0}", run.vitals.magnet_boost));
        }
        if run.vitals.coin_boost > 0.0 {
            parts.push(format!("$$$ {:.0}", run.vitals.coin_boost));
        }
        parts.join("  ")
    };

    let ammo_cap = gear.arsenal.family_cap(family, gear.up.ammo);
    let ammo_line = if ammo == 0 {
        "---".to_string()
    } else {
        format!("{ammo}")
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
        ammo as f32 / ammo_cap as f32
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
                    write_text(&mut text, format!("MARKET  |  {}c", run.wallet.coins));
                    write_text_color(&mut color, AMBER);
                } else if run.floor.exit_open {
                    write_text(&mut text, format!("EXIT OPEN  |  {alive} left"));
                    write_text_color(&mut color, GREEN);
                } else {
                    write_text(
                        &mut text,
                        format!("CLEAR  {dead}/{needed}  |  {alive} live"),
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
            HudText::Lives => write_text(&mut text, format!("{}", run.vitals.lives)),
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
                write_text_color(&mut color, if ammo == 0 { RED } else { GREEN });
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
                        "LMB terminal to open | LMB catalog rows to buy".to_string()
                    } else {
                        "R saw | F stun/glory | hold F blast | G nade (hold=charge)".to_string()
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

/// Family chips: restyle every frame, select a family on a fresh click.
pub fn hud_family_clicks(
    mut arsenal: ResMut<Arsenal>,
    mut sfx: EventWriter<PlaySfx>,
    mut buttons: Query<(
        Ref<Interaction>,
        &HudFamilyBtn,
        &mut BorderColor,
        &mut BackgroundColor,
    )>,
) {
    let active = arsenal.kind().family();
    for (interaction, btn, mut border, mut bg) in &mut buttons {
        let family = btn.0;
        let owned = family
            .variants()
            .iter()
            .any(|k| arsenal.slots[k.index()].owned);
        (bg.0, border.0) = if !owned {
            (Color::srgb(0.03, 0.05, 0.04), MUTED)
        } else if family == active {
            (Color::srgb(0.12, 0.28, 0.16), AMBER)
        } else {
            (HUD_PANEL, DIM_GREEN)
        };
        // Only the press edge counts; a held button must not cycle every frame.
        if interaction.is_changed() && just_clicked(&interaction) && arsenal.select_family(family) {
            sfx.write(PlaySfx::ui(Sfx::Switch));
        }
    }
}
