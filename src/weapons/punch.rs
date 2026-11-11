//! Fist attacks: glory kills, the quick stun punch, the charged fist blast, and parries.

use bevy::prelude::*;

use super::arsenal::Arsenal;
use super::chainsaw::is_executable;
use super::melee::{MeleeState, HEAVY_AUTO_EXTRA, HEAVY_HOLD};
use crate::audio::Sfx;
use crate::core::{horizontal, CameraFx, Hit, HitKind, PlaySfx, Player, PlayerInput, Vitals};
use crate::doors::Door;
use crate::enemy::Enemy;
use crate::fx::KillFxKind;
use crate::progression::Upgrades;
use crate::projectile::Projectile;
use crate::props::Prop;

#[allow(clippy::too_many_arguments)]
pub(super) fn melee_attack(
    time: Res<Time>,
    input: Res<PlayerInput>,
    up: Res<Upgrades>,
    vitals: Res<Vitals>,
    mut melee: ResMut<MeleeState>,
    mut arsenal: ResMut<Arsenal>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    mut hits: EventWriter<Hit>,
    mut player: Query<(&Transform, &mut Player)>,
    enemies: Query<(Entity, &Transform, &Enemy)>,
    props: Query<(Entity, &Transform, &Prop), Without<Enemy>>,
    doors: Query<(Entity, &Transform, &Door)>,
) {
    let dt = time.delta_secs();
    melee.tick(dt, &input);

    let Ok((ptf, mut pl)) = player.single_mut() else {
        return;
    };

    let origin = pl.eye_pos(ptf.translation);
    let forward = pl.look_dir();
    let flat = horizontal(forward).normalize_or_zero();

    // Glory kill on F press when a glowing / executable foe is in reach.
    if input.melee && pl.melee_cd <= 0.0 {
        let mut finisher: Option<(Entity, Vec3, f32)> = None;
        for (entity, tf, en) in &enemies {
            if !is_executable(en) {
                continue;
            }
            let center = tf.translation + Vec3::Y * en.height * 0.5;
            let to = center - origin;
            let dist = to.length();
            if dist > 3.9 + en.radius || to.normalize_or_zero().dot(forward) < 0.18 {
                continue;
            }
            let frac = en.hp / en.max_hp;
            let score = (1.0 - frac) * 10.0 + if en.stagger > 0.0 { 3.0 } else { 0.0 };
            if finisher.as_ref().is_none_or(|(_, _, s)| score > *s) {
                finisher = Some((entity, center, score));
            }
        }
        if let Some((entity, center, _)) = finisher {
            pl.melee_cd = 0.4;
            arsenal.melee_t = 0.32;
            arsenal.finisher_t = 0.55;
            melee.holding = false;
            melee.hold_t = 0.0;
            melee.open_parry();
            sfx.write(PlaySfx::loud(Sfx::Melee, 1.2));
            sfx.write(PlaySfx::loud(Sfx::Finisher, 1.3));
            cam_fx.kill_hit(KillFxKind::Finisher);
            cam_fx.say("GLORY KILL");
            hits.write(Hit {
                target: entity,
                damage: 9999.0,
                dir: (flat + Vec3::Y * 0.4).normalize_or_zero(),
                knockback: 28.0,
                headshot: true,
                point: center,
                kind: HitKind::Finisher,
            });
            return;
        }
    }

    // Auto-fire heavy once when fully charged (still requires a fresh F press after).
    let auto_heavy = melee.holding && melee.hold_t >= HEAVY_HOLD + HEAVY_AUTO_EXTRA;
    let release = input.melee_released || auto_heavy;
    if !release || pl.melee_cd > 0.0 {
        if melee.holding && melee.hold_t >= HEAVY_HOLD {
            cam_fx.banner = "SHOTGUN BLAST READY".into();
            cam_fx.banner_t = cam_fx.banner_t.max(0.15);
        }
        return;
    }

    let heavy = melee.hold_t >= HEAVY_HOLD || auto_heavy;
    melee.hold_t = 0.0;
    melee.holding = false;
    melee.anim_heavy = heavy;

    // Heavy: longer reach + wider arc. Quick: close stun.
    let range = if heavy { 6.6 } else { 3.5 };
    let cone = if heavy { 0.02 } else { 0.32 };

    if heavy {
        // Slow free shotgun blast — must release F before charging again.
        pl.melee_cd = 1.45;
        melee.needs_release = true;
        arsenal.melee_t = 0.55;
        arsenal.kick = arsenal.kick.max(0.7);
        sfx.write(PlaySfx::loud(Sfx::Shotgun, 0.9));
        sfx.write(PlaySfx::loud(Sfx::Melee, 1.05));
        cam_fx.punch(0.32, 5.2);
        cam_fx.say("FIST BLAST");
        let base = 58.0 * up.melee * if vitals.dmg_boost > 0.0 { 1.35 } else { 1.0 };
        // Wide fan — hit every foe in the blast cone once (no ammo).
        let mut hit_any = false;
        for (entity, tf, en) in &enemies {
            if en.hp <= 0.0 {
                continue;
            }
            let center = tf.translation + Vec3::Y * en.height * 0.5;
            let to = center - origin;
            let dist = to.length();
            if dist > range + en.radius || to.normalize_or_zero().dot(forward) < cone {
                continue;
            }
            hit_any = true;
            let falloff = (1.0 - (dist / (range + en.radius)).clamp(0.0, 1.0) * 0.35).max(0.55);
            hits.write(Hit {
                target: entity,
                damage: base * falloff,
                dir: (flat + Vec3::Y * 0.15).normalize_or_zero(),
                knockback: 14.0,
                headshot: false,
                point: center,
                kind: HitKind::Melee,
            });
        }
        for (entity, tf, p) in &props {
            let to = tf.translation - origin;
            if to.length() < range + p.radius && to.normalize_or_zero().dot(forward) > cone {
                hits.write(Hit {
                    target: entity,
                    damage: base * 1.1,
                    dir: flat,
                    knockback: 18.0,
                    headshot: false,
                    point: tf.translation,
                    kind: HitKind::Melee,
                });
            }
        }
        for (entity, tf, d) in &doors {
            let to = tf.translation - origin;
            if to.length() < range + d.radius && to.normalize_or_zero().dot(forward) > cone {
                hits.write(Hit {
                    target: entity,
                    damage: base * 0.85,
                    dir: flat,
                    knockback: 0.0,
                    headshot: false,
                    point: tf.translation,
                    kind: HitKind::Melee,
                });
            }
        }
        if hit_any {
            cam_fx.shake(0.28);
        }
        return;
    }

    // Quick punch — stun / stagger + brief parry window.
    pl.melee_cd = 0.28;
    arsenal.melee_t = 0.2;
    melee.open_parry();
    sfx.write(PlaySfx::ui(Sfx::Melee));
    let damage = 42.0 * up.melee * if vitals.dmg_boost > 0.0 { 1.5 } else { 1.0 };
    let mut connected = false;
    let candidates = enemies
        .iter()
        .map(|(e, tf, en)| (e, tf.translation + Vec3::Y * en.height * 0.5, en.radius))
        .chain(props.iter().map(|(e, tf, p)| (e, tf.translation, p.radius)))
        .chain(doors.iter().map(|(e, tf, d)| (e, tf.translation, d.radius)));
    for (entity, center, radius) in candidates {
        let to = center - origin;
        let dist = to.length();
        if dist > range + radius || to.normalize_or_zero().dot(forward) < cone {
            continue;
        }
        connected = true;
        hits.write(Hit {
            target: entity,
            damage,
            dir: (flat + Vec3::Y * 0.2).normalize_or_zero(),
            knockback: 16.0,
            headshot: false,
            point: center,
            kind: HitKind::Melee,
        });
        break;
    }
    if connected {
        cam_fx.shake(0.22);
        cam_fx.say("+ STUN");
    }
}

/// Reflect large enemy projectiles during the quick-punch parry window.
pub(super) fn parry_projectiles(
    melee: Res<MeleeState>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    player: Query<(&Transform, &Player)>,
    mut projectiles: Query<(&mut Transform, &mut Projectile), Without<Player>>,
) {
    if !melee.parrying() {
        return;
    }
    let Ok((ptf, pl)) = player.single() else {
        return;
    };
    let origin = pl.eye_pos(ptf.translation);
    let forward = pl.look_dir();
    for (mut tf, mut proj) in &mut projectiles {
        if proj.life <= 0.0 || proj.from_player || !proj.parryable {
            continue;
        }
        let to = tf.translation - origin;
        let dist = to.length();
        if dist > 4.2 || to.normalize_or_zero().dot(forward) < 0.15 {
            continue;
        }
        let speed = proj.vel.length().max(18.0) * 1.45;
        proj.vel = forward * speed;
        proj.from_player = true;
        proj.parried = true;
        proj.parryable = false;
        proj.damage *= 2.4;
        proj.life = proj.life.max(2.5);
        tf.translation = origin + forward * 0.8;
        sfx.write(PlaySfx::loud(Sfx::Melee, 1.35));
        cam_fx.say("+ PARRY");
        cam_fx.punch(0.22, 5.0);
        cam_fx.kill_flash = cam_fx.kill_flash.max(0.45);
    }
}
