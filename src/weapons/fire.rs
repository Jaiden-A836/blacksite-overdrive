//! Primary and secondary weapon fire.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::arsenal::Arsenal;
use super::defs::{FireMode, SecondaryKind, WeaponKind};
use super::hitscan::{collect_targets, damage_mult, in_cone, Shooter, Volley};
use super::viewmodel::gun_muzzle_local;
use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{
    horizontal, CameraFx, Explode, Hit, HitKind, Noise, PlaySfx, Player, PlayerInput, Vitals,
};
use crate::doors::Door;
use crate::enemy::Enemy;
use crate::fx::Fx;
use crate::level::Level;
use crate::progression::Upgrades;
use crate::projectile::Projectiles;
use crate::props::Prop;

#[derive(SystemParam)]
pub(super) struct FireEvents<'w> {
    sfx: EventWriter<'w, PlaySfx>,
    hits: EventWriter<'w, Hit>,
    noise: EventWriter<'w, Noise>,
    explosions: EventWriter<'w, Explode>,
}

#[derive(SystemParam)]
pub(super) struct FireWorld<'w, 's> {
    enemies: Query<'w, 's, (Entity, &'static Transform, &'static Enemy)>,
    props: Query<'w, 's, (Entity, &'static Transform, &'static Prop), Without<Enemy>>,
    doors: Query<'w, 's, (Entity, &'static Transform, &'static Door)>,
}

#[derive(SystemParam)]
pub(super) struct FireState<'w> {
    time: Res<'w, Time>,
    input: Res<'w, PlayerInput>,
    arsenal: ResMut<'w, Arsenal>,
    up: Res<'w, Upgrades>,
    vitals: Res<'w, Vitals>,
    level: Res<'w, Level>,
    assets: Res<'w, GameAssets>,
    cam_fx: ResMut<'w, CameraFx>,
}

/// Recoil, shake, sound, noise and self-knockback for one shot.
/// `juice` scales the whole response (charged and overdrive shots hit harder).
#[allow(clippy::too_many_arguments)]
fn shot_feedback(
    pl: &mut Player,
    arsenal: &mut Arsenal,
    cam_fx: &mut CameraFx,
    events: &mut FireEvents,
    kind: WeaponKind,
    forward: Vec3,
    pos: Vec3,
    juice: f32,
) {
    let def = kind.def();
    arsenal.kick = (arsenal.kick + 0.65 + def.recoil * 0.09 * juice).min(2.0);
    cam_fx.recoil += def.recoil * juice;
    pl.pitch = (pl.pitch + def.recoil.to_radians() * 0.24 * juice).min(1.5);
    cam_fx.shake(def.shake * 1.25 * juice);
    cam_fx.muzzle = 1.0;
    cam_fx.bloom_boost = cam_fx.bloom_boost.max(0.2 + def.shake * 0.4 * juice);
    events
        .sfx
        .write(PlaySfx::loud(def.sfx, 1.2 * juice.min(1.35)));
    events.noise.write(Noise {
        pos,
        radius: match def.mode {
            FireMode::Flame => 18.0,
            FireMode::Bfg => 55.0,
            _ => 38.0,
        },
    });

    // Heavy weapons shove the player back (and slightly up when airborne).
    let blast = match kind {
        WeaponKind::Shotgun => 7.5,
        WeaponKind::SuperShotgun => 12.0,
        WeaponKind::HandCannon | WeaponKind::Revolver => 4.5,
        WeaponKind::Launcher | WeaponKind::Bfg => 3.0,
        _ => 0.0,
    } * juice;
    if blast > 0.0 {
        pl.vel += horizontal(-forward) * blast + Vec3::Y * (blast * 0.15);
        if !pl.grounded {
            pl.vel.y += blast * 0.08;
        }
    }
}

/// Short-range cone blast that hits everything in front of the muzzle.
fn heat_blast(
    hits: &mut EventWriter<Hit>,
    world: &FireWorld,
    origin: Vec3,
    forward: Vec3,
    range: f32,
    damage: f32,
) {
    let mut hit = |target, dir, point, damage, knockback| {
        hits.write(Hit {
            target,
            damage,
            dir,
            knockback,
            headshot: false,
            point,
            kind: HitKind::Explosion,
        });
    };
    for (entity, tf, en) in &world.enemies {
        let center = tf.translation + Vec3::Y * en.height * 0.5;
        if let Some((dir, dist)) = in_cone(origin, forward, center, range + en.radius, 0.35) {
            let falloff = (1.0 - dist / (range + 1.0)).max(0.35);
            hit(entity, dir, center, damage * falloff, 18.0);
        }
    }
    for (entity, tf, p) in &world.props {
        if let Some((dir, _)) = in_cone(origin, forward, tf.translation, range + p.radius, 0.3) {
            hit(entity, dir, tf.translation, damage * 0.7, 14.0);
        }
    }
    for (entity, tf, d) in &world.doors {
        if let Some((dir, _)) = in_cone(origin, forward, tf.translation, range + d.radius, 0.25) {
            hit(entity, dir, tf.translation, damage, 10.0);
        }
    }
}

pub(super) fn weapon_fire(
    mut fx: Fx,
    mut shots: Projectiles,
    mut state: FireState,
    mut events: FireEvents,
    mut player: Query<(&Transform, &mut Player)>,
    world: FireWorld,
) {
    let Ok((ptf, mut pl)) = player.single_mut() else {
        return;
    };
    let FireState {
        time,
        input,
        arsenal,
        up,
        vitals,
        level,
        assets,
        cam_fx,
    } = &mut state;
    let kind = arsenal.kind();
    let def = kind.def();
    let sec = &def.secondary;
    let dt = time.delta_secs();
    let ready = arsenal.swap_t <= 0.0;

    // The sniper scope is the one secondary that is a held state, not a shot.
    cam_fx.zoom = sec.kind == SecondaryKind::Aim && input.secondary_held;

    let origin = pl.eye_pos(ptf.translation);
    let rot = Quat::from_euler(EulerRot::YXZ, pl.yaw, pl.pitch, 0.0);
    let forward = rot * Vec3::NEG_Z;
    let muzzle = origin + rot * gun_muzzle_local(kind);

    // Charge secondaries build while held and fire on release.
    let charges = sec.kind == SecondaryKind::ChargePierce;
    let charging = charges && input.secondary_held && arsenal.alt_cd <= 0.0 && ready;
    if charging {
        arsenal.charge = (arsenal.charge + dt / 0.55).min(1.0);
        cam_fx.bloom_boost = cam_fx.bloom_boost.max(arsenal.charge * 0.55);
        cam_fx.muzzle = cam_fx.muzzle.max(arsenal.charge * 0.35);
    }
    let want_alt = match sec.kind {
        SecondaryKind::Aim => false,
        SecondaryKind::ChargePierce => !input.secondary_held && arsenal.charge >= 0.35,
        _ => input.secondary_pressed,
    };

    let targets = if want_alt || input.fire_held || input.fire_pressed {
        collect_targets(&world.enemies, &world.props, &world.doors)
    } else {
        Vec::new()
    };
    let shooter = Shooter {
        assets,
        level,
        up,
        vitals,
        targets: &targets,
        kind,
        origin,
        rot,
        muzzle,
    };
    let base_damage = def.damage * damage_mult(kind, up, vitals);

    if want_alt && arsenal.alt_cd <= 0.0 && ready && arsenal.ammo() >= sec.ammo {
        *arsenal.ammo_mut() -= sec.ammo;
        arsenal.alt_cd = sec.cooldown * up.secondary_cd;
        let charge = std::mem::take(&mut arsenal.charge);
        shot_feedback(
            &mut pl,
            arsenal,
            cam_fx,
            &mut events,
            kind,
            forward,
            ptf.translation,
            1.15 + charge * 0.4,
        );
        cam_fx.say(sec.label);

        let mut fire =
            |volley| shooter.fire(&mut fx, &mut events.hits, &mut events.explosions, volley);
        match sec.kind {
            SecondaryKind::Aim => {}
            SecondaryKind::Burst => {
                for i in -1..=1 {
                    fire(Volley {
                        dir: (Quat::from_rotation_y(i as f32 * 0.012) * forward).normalize(),
                        pellets: 1,
                        spread: def.spread * 0.4,
                        dmg_scale: sec.power,
                        pierce: def.pierce,
                        blast: None,
                    });
                }
            }
            SecondaryKind::ChargePierce => fire(Volley {
                dir: forward,
                pellets: 1,
                spread: 0.0,
                dmg_scale: sec.power * (0.55 + charge * 0.7),
                pierce: def.pierce + 2 + (charge * 3.0) as u32,
                blast: (kind == WeaponKind::Plasma).then_some(2.2),
            }),
            SecondaryKind::ExplosiveShot => fire(Volley {
                dir: forward,
                pellets: 1,
                spread: def.spread * 0.2,
                dmg_scale: sec.power,
                pierce: def.pierce.max(1),
                blast: Some(if kind == WeaponKind::Bfg { 5.5 } else { 3.2 }),
            }),
            SecondaryKind::CoreEject => {
                shots.grenade(muzzle, forward, base_damage * sec.power * up.explosive);
            }
            SecondaryKind::Cluster => {
                let damage = base_damage * sec.power * up.explosive;
                for i in 0..5 {
                    let a = (i as f32 / 5.0) * std::f32::consts::TAU;
                    let offset = rot * Vec3::new(a.cos() * 0.12, a.sin() * 0.08, 0.0);
                    shots.micro_rocket(muzzle, (forward + offset).normalize(), damage);
                }
            }
            SecondaryKind::Overdrive => {
                arsenal.overdrive_t = 1.6;
                arsenal.spin = 1.0;
                arsenal.cooldown = 0.0;
            }
            SecondaryKind::HeatBlast => {
                let hook = kind == WeaponKind::SuperShotgun;
                let range = if hook { 4.2 } else { 7.5 };
                let damage = base_damage * sec.power * def.pellets as f32 * 0.35;
                heat_blast(&mut events.hits, &world, origin, forward, range, damage);
                let at = muzzle + forward * 1.2;
                fx.burst(&assets.fire, at, forward, 14, 9.0, 0.14, 0.45, 8.0, false);
                if hook {
                    pl.vel += forward * 10.0 + Vec3::Y * 2.0;
                }
            }
        }
        return;
    }

    if !charging && !input.secondary_held {
        arsenal.charge = (arsenal.charge - dt * 1.5).max(0.0);
    }

    // Primary fire.
    let overdrive = arsenal.overdrive_t > 0.0;
    let wants = if def.auto || overdrive {
        input.fire_held || overdrive
    } else {
        input.fire_pressed
    };
    if !wants || arsenal.cooldown > 0.0 || !ready {
        return;
    }
    let spins_up = matches!(kind, WeaponKind::Minigun | WeaponKind::Flamethrower);
    if spins_up && arsenal.spin < 0.45 {
        return;
    }
    if arsenal.ammo() == 0 {
        if input.fire_pressed {
            events.sfx.write(PlaySfx::ui(Sfx::Empty));
        }
        return;
    }
    *arsenal.ammo_mut() -= 1;
    let interval = def.interval * if overdrive { 0.55 } else { 1.0 };
    let rapid = if vitals.rapid_boost > 0.0 { 1.45 } else { 1.0 };
    arsenal.cooldown = interval / (up.fire_rate * rapid);
    shot_feedback(
        &mut pl,
        arsenal,
        cam_fx,
        &mut events,
        kind,
        forward,
        ptf.translation,
        if overdrive { 1.1 } else { 1.0 },
    );

    match def.mode {
        FireMode::Rocket => shots.rocket(muzzle, forward, base_damage),
        FireMode::Bfg => shots.bfg(muzzle, forward, base_damage * up.explosive),
        FireMode::Hitscan | FireMode::Flame => {
            let shotgun = matches!(kind, WeaponKind::Shotgun | WeaponKind::SuperShotgun);
            let spread = if cam_fx.zoom {
                0.25
            } else if def.mode == FireMode::Flame {
                0.7 + arsenal.spin * 0.4
            } else if overdrive {
                1.35
            } else {
                1.0
            };
            shooter.fire(
                &mut fx,
                &mut events.hits,
                &mut events.explosions,
                Volley {
                    dir: forward,
                    pellets: def.pellets + if shotgun { up.shotgun_pellets } else { 0 },
                    spread: def.spread * spread,
                    dmg_scale: 1.0,
                    pierce: def.pierce,
                    blast: None,
                },
            );
        }
    }
}
