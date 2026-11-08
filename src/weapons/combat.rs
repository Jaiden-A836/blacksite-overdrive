//! Hitscan / projectile firing, melee, and glory-kill finishers.

use bevy::prelude::*;
use rand::Rng;

use super::arsenal::Arsenal;
use super::defs::{FireMode, WeaponKind};
use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{
    horizontal, CameraFx, Hit, HitKind, Noise, PlaySfx, Player, PlayerInput, Vitals,
};
use crate::enemy::Enemy;
use crate::fx;
use crate::level::Level;
use crate::progression::Upgrades;
use crate::projectile::{spawn_bfg, spawn_rocket};
use crate::props::Prop;

struct Target {
    entity: Entity,
    base: Vec3,
    radius: f32,
    height: f32,
    head: Option<(Vec3, f32)>,
}

fn ray_sphere(o: Vec3, d: Vec3, c: Vec3, r: f32) -> Option<f32> {
    let oc = o - c;
    let b = oc.dot(d);
    let disc = b * b - (oc.dot(oc) - r * r);
    if disc < 0.0 {
        return None;
    }
    let t = -b - disc.sqrt();
    if t >= 0.0 {
        Some(t)
    } else {
        let t2 = -b + disc.sqrt();
        (t2 >= 0.0).then_some(0.0)
    }
}

fn ray_cylinder(o: Vec3, d: Vec3, base: Vec3, r: f32, h: f32) -> Option<f32> {
    let ox = o.x - base.x;
    let oz = o.z - base.z;
    let a = d.x * d.x + d.z * d.z;
    if a < 1e-6 {
        return None;
    }
    let b = 2.0 * (ox * d.x + oz * d.z);
    let c = ox * ox + oz * oz - r * r;
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return None;
    }
    let sq = disc.sqrt();
    for t in [(-b - sq) / (2.0 * a), (-b + sq) / (2.0 * a)] {
        if t < 0.0 {
            continue;
        }
        let y = o.y + d.y * t;
        if y >= base.y && y <= base.y + h {
            return Some(t);
        }
    }
    None
}

fn aim_ray(origin: Vec3, dir: Vec3, targets: &[Target], wall_t: f32) -> Vec<(f32, Entity, bool)> {
    let mut out = Vec::new();
    for t in targets {
        let head = t.head.and_then(|(c, r)| ray_sphere(origin, dir, c, r));
        let body = ray_cylinder(origin, dir, t.base, t.radius, t.height);
        let (dist, is_head) = match (head, body) {
            (Some(h), Some(b)) => (h.min(b), h <= b + 0.1),
            (Some(h), None) => (h, true),
            (None, Some(b)) => (b, false),
            (None, None) => continue,
        };
        if dist < wall_t {
            out.push((dist, t.entity, is_head));
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

fn collect_targets(
    enemies: &Query<(Entity, &Transform, &Enemy)>,
    props: &Query<(Entity, &Transform, &Prop), Without<Enemy>>,
) -> Vec<Target> {
    let mut targets: Vec<Target> = enemies
        .iter()
        .map(|(entity, tf, e)| Target {
            entity,
            base: tf.translation,
            radius: e.radius,
            height: e.height,
            head: Some((
                tf.translation + Vec3::Y * (e.height - 0.28 * (e.height / 1.85)),
                0.27 * (e.height / 1.85),
            )),
        })
        .collect();
    targets.extend(props.iter().map(|(entity, tf, p)| Target {
        entity,
        base: tf.translation - Vec3::Y * p.height * 0.5,
        radius: p.radius,
        height: p.height,
        head: None,
    }));
    targets
}

#[allow(clippy::too_many_arguments)]
pub(super) fn weapon_fire(
    mut commands: Commands,
    input: Res<PlayerInput>,
    mut arsenal: ResMut<Arsenal>,
    up: Res<Upgrades>,
    vitals: Res<Vitals>,
    level: Res<Level>,
    assets: Res<GameAssets>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    mut hits: EventWriter<Hit>,
    mut noise: EventWriter<Noise>,
    mut player: Query<(&Transform, &mut Player)>,
    enemies: Query<(Entity, &Transform, &Enemy)>,
    props: Query<(Entity, &Transform, &Prop), Without<Enemy>>,
) {
    let Ok((ptf, mut pl)) = player.single_mut() else {
        return;
    };
    let kind = arsenal.kind();
    let def = kind.def();
    let wants = if def.auto {
        input.fire_held
    } else {
        input.fire_pressed
    };
    cam_fx.zoom = kind == WeaponKind::Sniper && input.aim_held;
    if !wants || arsenal.cooldown > 0.0 || arsenal.swap_t > 0.0 || arsenal.reload_left > 0.0 {
        return;
    }
    if (kind == WeaponKind::Minigun || kind == WeaponKind::Flamethrower) && arsenal.spin < 0.45 {
        return;
    }
    let slot = &mut arsenal.slots[kind.index()];
    if slot.mag == 0 {
        if input.fire_pressed {
            sfx.write(PlaySfx::ui(Sfx::Empty));
        }
        return;
    }
    slot.mag -= 1;
    arsenal.cooldown = def.interval / up.fire_rate;
    arsenal.kick = (arsenal.kick + 0.6 + def.recoil * 0.08).min(1.8);

    let mut rng = rand::thread_rng();
    let origin = pl.eye_pos(ptf.translation);
    let rot = Quat::from_euler(EulerRot::YXZ, pl.yaw, pl.pitch, 0.0);
    let forward = rot * Vec3::NEG_Z;
    let muzzle = origin + rot * Vec3::new(0.22, -0.18, -0.9);

    let aiming = cam_fx.zoom;
    cam_fx.recoil += def.recoil * if aiming { 0.5 } else { 1.0 };
    pl.pitch = (pl.pitch + def.recoil.to_radians() * 0.22).min(1.5);
    cam_fx.shake(def.shake * 1.15);
    cam_fx.muzzle = 1.0;
    cam_fx.bloom_boost = cam_fx.bloom_boost.max(0.15 + def.shake * 0.35);
    sfx.write(PlaySfx::loud(def.sfx, 1.15));
    noise.write(Noise {
        pos: ptf.translation,
        radius: match def.mode {
            FireMode::Flame => 18.0,
            FireMode::Bfg => 55.0,
            _ => 36.0,
        },
    });

    // Point-blank blast propulsion (Ultrakill-style shotgun surfing).
    let blast = match kind {
        WeaponKind::Shotgun => 7.5,
        WeaponKind::SuperShotgun => 12.0,
        WeaponKind::HandCannon => 4.5,
        WeaponKind::Launcher | WeaponKind::Bfg => 3.0,
        _ => 0.0,
    };
    if blast > 0.0 {
        let push = horizontal(-forward) * blast + Vec3::Y * (blast * 0.15);
        pl.vel += push;
        if !pl.grounded {
            pl.vel.y += blast * 0.08;
        }
    }

    let mut damage_mult = up.damage * if vitals.dmg_boost > 0.0 { 1.6 } else { 1.0 };
    match kind {
        WeaponKind::Shotgun | WeaponKind::SuperShotgun => damage_mult *= up.shotgun,
        WeaponKind::Smg | WeaponKind::Rifle | WeaponKind::Minigun | WeaponKind::Plasma => {
            damage_mult *= up.suppressor
        }
        WeaponKind::Flamethrower => damage_mult *= 1.15 * up.suppressor,
        _ => {}
    }

    match def.mode {
        FireMode::Rocket => {
            spawn_rocket(
                &mut commands,
                &assets,
                muzzle,
                forward,
                def.damage * damage_mult,
            );
            return;
        }
        FireMode::Bfg => {
            spawn_bfg(
                &mut commands,
                &assets,
                muzzle,
                forward,
                def.damage * damage_mult * up.explosive,
            );
            return;
        }
        _ => {}
    }

    let targets = collect_targets(&enemies, &props);
    let pellets = def.pellets
        + if matches!(kind, WeaponKind::Shotgun | WeaponKind::SuperShotgun) {
            up.shotgun_pellets
        } else {
            0
        };
    let spread = if aiming {
        def.spread * 0.3
    } else if def.mode == FireMode::Flame {
        def.spread * (0.7 + arsenal.spin * 0.4)
    } else {
        def.spread
    };
    for n in 0..pellets {
        let dir = if spread > 0.0 {
            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
            let radius = rng.gen::<f32>().sqrt() * spread.to_radians();
            let offset =
                rot * Vec3::new(angle.cos() * radius.tan(), angle.sin() * radius.tan(), 0.0);
            (forward + offset).normalize()
        } else {
            forward
        };
        let wall_t = level.ray(origin, dir, def.range);
        let found = aim_ray(origin, dir, &targets, wall_t);
        let mut end_t = wall_t;
        for (pierced, (t, entity, head)) in found.into_iter().enumerate() {
            let mut dmg = def.damage * damage_mult;
            if matches!(
                kind,
                WeaponKind::Shotgun
                    | WeaponKind::SuperShotgun
                    | WeaponKind::Smg
                    | WeaponKind::Flamethrower
            ) {
                dmg *= (1.0 - 0.45 * t / def.range).max(0.4);
            }
            if head {
                dmg *= 2.0 * up.headshot;
            }
            if rng.gen::<f32>() < up.crit {
                dmg *= 2.0;
            }
            hits.write(Hit {
                target: entity,
                damage: dmg,
                dir,
                knockback: def.knock,
                headshot: head,
                point: origin + dir * t,
                kind: HitKind::Bullet,
            });
            if pierced >= def.pierce as usize {
                end_t = t;
                break;
            }
        }
        let end = origin + dir * end_t;
        if n < 5 || pellets == 1 {
            let (width, mat) = match kind {
                WeaponKind::Sniper => (0.07, &assets.cyan),
                WeaponKind::Plasma => (0.05, &assets.cyan),
                WeaponKind::Flamethrower => (0.08, &assets.fire),
                WeaponKind::HandCannon => (0.04, &assets.gold),
                _ => (0.028, &assets.spark),
            };
            fx::spawn_tracer(&mut commands, &assets, muzzle, end, width, mat);
        }
        if end_t >= wall_t - 0.01 && wall_t < def.range {
            let normal = -dir;
            fx::burst(
                &mut commands,
                &assets,
                if def.mode == FireMode::Flame {
                    &assets.fire
                } else {
                    &assets.spark
                },
                end,
                normal,
                if def.mode == FireMode::Flame { 2 } else { 3 },
                5.0,
                0.07,
                0.3,
                14.0,
                false,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn melee_attack(
    input: Res<PlayerInput>,
    up: Res<Upgrades>,
    vitals: Res<Vitals>,
    mut arsenal: ResMut<Arsenal>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    mut hits: EventWriter<Hit>,
    mut player: Query<(&Transform, &mut Player)>,
    enemies: Query<(Entity, &Transform, &Enemy)>,
    props: Query<(Entity, &Transform, &Prop), Without<Enemy>>,
) {
    let Ok((ptf, mut pl)) = player.single_mut() else {
        return;
    };
    if !input.melee || pl.melee_cd > 0.0 {
        return;
    }

    let origin = pl.eye_pos(ptf.translation);
    let forward = pl.look_dir();
    let flat = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();

    let mut finisher: Option<(Entity, Vec3, f32)> = None;
    for (entity, tf, en) in &enemies {
        if en.hp <= 0.0 {
            continue;
        }
        let center = tf.translation + Vec3::Y * en.height * 0.5;
        let to = center - origin;
        let dist = to.length();
        if dist > 3.8 + en.radius || to.normalize_or_zero().dot(forward) < 0.25 {
            continue;
        }
        let frac = en.hp / en.max_hp;
        if frac <= 0.4 || en.stagger > 0.0 {
            let score = (1.0 - frac) * 10.0 + if en.stagger > 0.0 { 2.0 } else { 0.0 };
            if finisher.as_ref().is_none_or(|(_, _, s)| score > *s) {
                finisher = Some((entity, center, score));
            }
        }
    }

    if let Some((entity, center, _)) = finisher {
        pl.melee_cd = 0.35;
        arsenal.melee_t = 0.32;
        arsenal.finisher_t = 0.55;
        sfx.write(PlaySfx::loud(Sfx::Melee, 1.2));
        sfx.write(PlaySfx::loud(Sfx::Finisher, 1.3));
        cam_fx.kill_hit(fx::KillFxKind::Finisher);
        cam_fx.say("FINISH HIM");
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

    pl.melee_cd = 0.4;
    arsenal.melee_t = 0.25;
    sfx.write(PlaySfx::ui(Sfx::Melee));
    let damage = 85.0 * up.melee * if vitals.dmg_boost > 0.0 { 1.6 } else { 1.0 };
    let mut connected = false;
    let candidates = enemies
        .iter()
        .map(|(e, tf, en)| (e, tf.translation + Vec3::Y * en.height * 0.5, en.radius))
        .chain(props.iter().map(|(e, tf, p)| (e, tf.translation, p.radius)));
    for (entity, center, radius) in candidates {
        let to = center - origin;
        let dist = to.length();
        if dist > 3.6 + radius || to.normalize_or_zero().dot(forward) < 0.3 {
            continue;
        }
        connected = true;
        hits.write(Hit {
            target: entity,
            damage,
            dir: (flat + Vec3::Y * 0.2).normalize_or_zero(),
            knockback: 22.0,
            headshot: false,
            point: center,
            kind: HitKind::Melee,
        });
    }
    if connected {
        cam_fx.shake(0.35);
    }
}
