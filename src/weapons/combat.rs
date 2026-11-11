//! Hitscan / projectile firing, secondary fires, melee, and glory-kill finishers.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use rand::Rng;

use super::arsenal::Arsenal;
use super::defs::{FireMode, SecondaryKind, WeaponKind};
use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{
    horizontal, CameraFx, Explode, Hit, HitKind, Noise, PlaySfx, Player, PlayerInput, Vitals,
};
use crate::doors::Door;
use crate::enemy::Enemy;
use crate::fx::{self, GoreBudget};
use crate::level::Level;
use crate::progression::Upgrades;
use crate::projectile::{
    spawn_bfg, spawn_grenade, spawn_micro_rocket, spawn_rocket, ProjectileSprites,
};
use crate::props::Prop;

#[derive(SystemParam)]
pub(super) struct FireEvents<'w> {
    sfx: EventWriter<'w, PlaySfx>,
    hits: EventWriter<'w, Hit>,
    noise: EventWriter<'w, Noise>,
    explosions: EventWriter<'w, Explode>,
    gore: ResMut<'w, GoreBudget>,
}

#[derive(SystemParam)]
pub(super) struct FireWorld<'w, 's> {
    enemies: Query<'w, 's, (Entity, &'static Transform, &'static Enemy)>,
    props: Query<'w, 's, (Entity, &'static Transform, &'static Prop), Without<Enemy>>,
    doors: Query<'w, 's, (Entity, &'static Transform, &'static Door)>,
}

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
        if dist <= wall_t + 0.4 {
            out.push((dist, t.entity, is_head));
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

fn collect_targets(
    enemies: &Query<(Entity, &Transform, &Enemy)>,
    props: &Query<(Entity, &Transform, &Prop), Without<Enemy>>,
    doors: &Query<(Entity, &Transform, &Door)>,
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
    targets.extend(doors.iter().map(|(entity, tf, d)| Target {
        entity,
        base: tf.translation - Vec3::Y * d.height * 0.5,
        radius: d.radius,
        height: d.height,
        head: None,
    }));
    targets
}

fn damage_mult(kind: WeaponKind, up: &Upgrades, vitals: &Vitals) -> f32 {
    let mut m = up.damage * if vitals.dmg_boost > 0.0 { 1.6 } else { 1.0 };
    match kind {
        WeaponKind::Shotgun | WeaponKind::SuperShotgun => m *= up.shotgun,
        WeaponKind::Smg | WeaponKind::Rifle | WeaponKind::Minigun | WeaponKind::Plasma => {
            m *= up.suppressor
        }
        WeaponKind::Flamethrower => m *= 1.15 * up.suppressor,
        WeaponKind::Revolver | WeaponKind::HandCannon | WeaponKind::Pistol => m *= up.sidearm,
        _ => {}
    }
    m
}

#[allow(clippy::too_many_arguments)]
fn fire_hitscan(
    commands: &mut Commands,
    fx: &mut crate::fx::FxPool,
    assets: &GameAssets,
    level: &Level,
    up: &Upgrades,
    vitals: &Vitals,
    hits: &mut EventWriter<Hit>,
    explosions: &mut EventWriter<Explode>,
    gore: &mut GoreBudget,
    targets: &[Target],
    kind: WeaponKind,
    origin: Vec3,
    forward: Vec3,
    rot: Quat,
    muzzle: Vec3,
    pellets: u32,
    spread: f32,
    dmg_scale: f32,
    pierce: u32,
    explosive: bool,
    blast_radius: f32,
) {
    let def = kind.def();
    let mult = damage_mult(kind, up, vitals) * dmg_scale;
    let mut rng = rand::thread_rng();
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
        let found = aim_ray(origin, dir, targets, wall_t);
        let mut end_t = wall_t;
        for (pierced, (t, entity, head)) in found.into_iter().enumerate() {
            let mut dmg = def.damage * mult;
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
            let point = origin + dir * t;
            hits.write(Hit {
                target: entity,
                damage: dmg,
                dir,
                knockback: def.knock,
                headshot: head,
                point,
                kind: HitKind::Bullet,
            });
            if explosive {
                explosions.write(Explode {
                    pos: point,
                    radius: blast_radius * up.explosive,
                    damage: dmg * 0.55 * up.explosive,
                    by_player: true,
                    force: 10.0,
                });
            }
            if pierced >= pierce as usize {
                end_t = t;
                break;
            }
        }
        let end = origin + dir * end_t;
        if n < 5 || pellets == 1 {
            let (width, mat) = match kind {
                WeaponKind::Sniper => (0.08, &assets.cyan),
                WeaponKind::Plasma => (0.06, &assets.cyan),
                WeaponKind::Flamethrower => (0.09, &assets.fire),
                WeaponKind::HandCannon | WeaponKind::Revolver => (0.045, &assets.gold),
                _ => (0.032, &assets.spark),
            };
            fx::spawn_tracer(commands, fx, assets, muzzle, end, width, mat);
        }
        if end_t >= wall_t - 0.01 && wall_t < def.range {
            let flame = def.mode == FireMode::Flame;
            fx::spawn_impact_decal(
                commands,
                fx,
                assets,
                level,
                gore,
                end,
                dir,
                flame || explosive,
            );
            fx::burst(
                commands,
                fx,
                assets,
                if flame { &assets.fire } else { &assets.spark },
                end,
                -dir,
                if flame { 3 } else { 5 },
                5.5,
                0.08,
                0.35,
                16.0,
                false,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn punch_feedback(
    pl: &mut Player,
    arsenal: &mut Arsenal,
    cam_fx: &mut CameraFx,
    sfx: &mut EventWriter<PlaySfx>,
    noise: &mut EventWriter<Noise>,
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
    sfx.write(PlaySfx::loud(def.sfx, 1.2 * juice.min(1.35)));
    noise.write(Noise {
        pos,
        radius: match def.mode {
            FireMode::Flame => 18.0,
            FireMode::Bfg => 55.0,
            _ => 38.0,
        },
    });

    let blast = match kind {
        WeaponKind::Shotgun => 7.5,
        WeaponKind::SuperShotgun => 12.0,
        WeaponKind::HandCannon | WeaponKind::Revolver => 4.5,
        WeaponKind::Launcher | WeaponKind::Bfg => 3.0,
        _ => 0.0,
    } * juice;
    if blast > 0.0 {
        let push = horizontal(-forward) * blast + Vec3::Y * (blast * 0.15);
        pl.vel += push;
        if !pl.grounded {
            pl.vel.y += blast * 0.08;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn weapon_fire(
    mut commands: Commands,
    mut fx: ResMut<crate::fx::FxPool>,
    mut bullets: ResMut<crate::projectile::ProjectilePool>,
    time: Res<Time>,
    input: Res<PlayerInput>,
    mut arsenal: ResMut<Arsenal>,
    up: Res<Upgrades>,
    vitals: Res<Vitals>,
    level: Res<Level>,
    assets: Res<GameAssets>,
    sprites: Res<ProjectileSprites>,
    mut cam_fx: ResMut<CameraFx>,
    mut events: FireEvents,
    mut player: Query<(&Transform, &mut Player)>,
    world: FireWorld,
) {
    let Ok((ptf, mut pl)) = player.single_mut() else {
        return;
    };
    let kind = arsenal.kind();
    let def = kind.def();
    let sec = &def.secondary;
    let dt = time.delta_secs();

    // Sniper zoom stays on RMB; other secondaries own RMB.
    cam_fx.zoom = sec.kind == SecondaryKind::Aim && input.secondary_held;

    let origin = pl.eye_pos(ptf.translation);
    let rot = Quat::from_euler(EulerRot::YXZ, pl.yaw, pl.pitch, 0.0);
    let forward = rot * Vec3::NEG_Z;
    let muzzle = origin + rot * super::viewmodel::gun_muzzle_local(kind);

    // Charge management for piercer / plasma ball.
    let charging = matches!(sec.kind, SecondaryKind::ChargePierce)
        && input.secondary_held
        && arsenal.alt_cd <= 0.0
        && arsenal.swap_t <= 0.0;
    if charging {
        arsenal.charge = (arsenal.charge + dt / 0.55).min(1.0);
        cam_fx.bloom_boost = cam_fx.bloom_boost.max(arsenal.charge * 0.55);
        cam_fx.muzzle = cam_fx.muzzle.max(arsenal.charge * 0.35);
    }
    let release_charge = matches!(sec.kind, SecondaryKind::ChargePierce)
        && !input.secondary_held
        && arsenal.charge >= 0.35;

    // ---- Secondary fire ----
    let want_alt = match sec.kind {
        SecondaryKind::Aim => false,
        SecondaryKind::ChargePierce => release_charge,
        SecondaryKind::Burst
        | SecondaryKind::ExplosiveShot
        | SecondaryKind::CoreEject
        | SecondaryKind::Overdrive
        | SecondaryKind::HeatBlast
        | SecondaryKind::Cluster => input.secondary_pressed,
    };

    let targets = if want_alt || input.fire_held || input.fire_pressed {
        collect_targets(&world.enemies, &world.props, &world.doors)
    } else {
        Vec::new()
    };

    if want_alt
        && arsenal.alt_cd <= 0.0
        && arsenal.swap_t <= 0.0
        && arsenal.slots[kind.index()].ammo >= sec.ammo
    {
        let slot = &mut arsenal.slots[kind.index()];
        slot.ammo -= sec.ammo;
        arsenal.alt_cd = sec.cooldown * up.secondary_cd;
        let charge = arsenal.charge;
        arsenal.charge = 0.0;

        punch_feedback(
            &mut pl,
            &mut arsenal,
            &mut cam_fx,
            &mut events.sfx,
            &mut events.noise,
            kind,
            forward,
            ptf.translation,
            1.15 + charge * 0.4,
        );
        cam_fx.say(sec.label);

        match sec.kind {
            SecondaryKind::Burst => {
                for i in 0..3u32 {
                    let yaw_j = (i as f32 - 1.0) * 0.012;
                    let dir = (Quat::from_rotation_y(yaw_j) * forward).normalize();
                    fire_hitscan(
                        &mut commands,
                        &mut fx,
                        &assets,
                        &level,
                        &up,
                        &vitals,
                        &mut events.hits,
                        &mut events.explosions,
                        &mut events.gore,
                        &targets,
                        kind,
                        origin,
                        dir,
                        rot,
                        muzzle,
                        1,
                        def.spread * 0.4,
                        sec.power,
                        def.pierce,
                        false,
                        0.0,
                    );
                }
            }
            SecondaryKind::ChargePierce => {
                let power = sec.power * (0.55 + charge * 0.7);
                let pierce = def.pierce + 2 + (charge * 3.0) as u32;
                fire_hitscan(
                    &mut commands,
                    &mut fx,
                    &assets,
                    &level,
                    &up,
                    &vitals,
                    &mut events.hits,
                    &mut events.explosions,
                    &mut events.gore,
                    &targets,
                    kind,
                    origin,
                    forward,
                    rot,
                    muzzle,
                    1,
                    0.0,
                    power,
                    pierce,
                    kind == WeaponKind::Plasma,
                    2.2,
                );
            }
            SecondaryKind::ExplosiveShot => {
                fire_hitscan(
                    &mut commands,
                    &mut fx,
                    &assets,
                    &level,
                    &up,
                    &vitals,
                    &mut events.hits,
                    &mut events.explosions,
                    &mut events.gore,
                    &targets,
                    kind,
                    origin,
                    forward,
                    rot,
                    muzzle,
                    1,
                    def.spread * 0.2,
                    sec.power,
                    def.pierce.max(1),
                    true,
                    if kind == WeaponKind::Bfg { 5.5 } else { 3.2 },
                );
            }
            SecondaryKind::CoreEject => {
                let dmg = def.damage * damage_mult(kind, &up, &vitals) * sec.power * up.explosive;
                spawn_grenade(
                    &mut commands,
                    &mut bullets,
                    &assets,
                    &sprites,
                    muzzle,
                    forward,
                    dmg,
                );
            }
            SecondaryKind::Cluster => {
                let base = def.damage * damage_mult(kind, &up, &vitals) * sec.power * up.explosive;
                for i in 0..5 {
                    let a = (i as f32 / 5.0) * std::f32::consts::TAU;
                    let offset = rot * Vec3::new(a.cos() * 0.12, a.sin() * 0.08, 0.0);
                    let dir = (forward + offset).normalize();
                    spawn_micro_rocket(
                        &mut commands,
                        &mut bullets,
                        &assets,
                        &sprites,
                        muzzle,
                        dir,
                        base,
                    );
                }
            }
            SecondaryKind::Overdrive => {
                arsenal.overdrive_t = 1.6;
                arsenal.spin = 1.0;
                arsenal.cooldown = 0.0;
            }
            SecondaryKind::HeatBlast => {
                let range = if kind == WeaponKind::SuperShotgun {
                    4.2
                } else {
                    7.5
                };
                let dmg = def.damage
                    * damage_mult(kind, &up, &vitals)
                    * sec.power
                    * def.pellets as f32
                    * 0.35;
                for (entity, tf, en) in &world.enemies {
                    let center = tf.translation + Vec3::Y * en.height * 0.5;
                    let to = center - origin;
                    let dist = to.length();
                    if dist > range + en.radius || to.normalize_or_zero().dot(forward) < 0.35 {
                        continue;
                    }
                    events.hits.write(Hit {
                        target: entity,
                        damage: dmg * (1.0 - dist / (range + 1.0)).max(0.35),
                        dir: to.normalize_or_zero(),
                        knockback: 18.0,
                        headshot: false,
                        point: center,
                        kind: HitKind::Explosion,
                    });
                }
                for (entity, tf, p) in &world.props {
                    let to = tf.translation - origin;
                    if to.length() > range + p.radius || to.normalize_or_zero().dot(forward) < 0.3 {
                        continue;
                    }
                    events.hits.write(Hit {
                        target: entity,
                        damage: dmg * 0.7,
                        dir: to.normalize_or_zero(),
                        knockback: 14.0,
                        headshot: false,
                        point: tf.translation,
                        kind: HitKind::Explosion,
                    });
                }
                for (entity, tf, d) in &world.doors {
                    let to = tf.translation - origin;
                    if to.length() > range + d.radius || to.normalize_or_zero().dot(forward) < 0.25
                    {
                        continue;
                    }
                    events.hits.write(Hit {
                        target: entity,
                        damage: dmg,
                        dir: to.normalize_or_zero(),
                        knockback: 10.0,
                        headshot: false,
                        point: tf.translation,
                        kind: HitKind::Explosion,
                    });
                }
                fx::burst(
                    &mut commands,
                    &mut fx,
                    &assets,
                    &assets.fire,
                    muzzle + forward * 1.2,
                    forward,
                    14,
                    9.0,
                    0.14,
                    0.45,
                    8.0,
                    false,
                );
                if kind == WeaponKind::SuperShotgun {
                    pl.vel += forward * 10.0 + Vec3::Y * 2.0;
                }
            }
            SecondaryKind::Aim => {}
        }
        return;
    }

    if !charging && arsenal.charge > 0.0 && !input.secondary_held {
        arsenal.charge = (arsenal.charge - dt * 1.5).max(0.0);
    }

    // ---- Primary fire ----
    let interval = if arsenal.overdrive_t > 0.0 {
        def.interval * 0.55
    } else {
        def.interval
    };
    let wants = if def.auto || arsenal.overdrive_t > 0.0 {
        input.fire_held || arsenal.overdrive_t > 0.0
    } else {
        input.fire_pressed
    };
    if !wants || arsenal.cooldown > 0.0 || arsenal.swap_t > 0.0 {
        return;
    }
    if (kind == WeaponKind::Minigun || kind == WeaponKind::Flamethrower) && arsenal.spin < 0.45 {
        return;
    }
    let slot = &mut arsenal.slots[kind.index()];
    if slot.ammo == 0 {
        if input.fire_pressed {
            events.sfx.write(PlaySfx::ui(Sfx::Empty));
        }
        return;
    }
    slot.ammo -= 1;
    arsenal.cooldown = interval / up.fire_rate;
    let juice = if arsenal.overdrive_t > 0.0 { 1.1 } else { 1.0 };

    punch_feedback(
        &mut pl,
        &mut arsenal,
        &mut cam_fx,
        &mut events.sfx,
        &mut events.noise,
        kind,
        forward,
        ptf.translation,
        juice,
    );

    match def.mode {
        FireMode::Rocket => {
            spawn_rocket(
                &mut commands,
                &mut bullets,
                &assets,
                &sprites,
                muzzle,
                forward,
                def.damage * damage_mult(kind, &up, &vitals),
            );
            return;
        }
        FireMode::Bfg => {
            spawn_bfg(
                &mut commands,
                &assets,
                &sprites,
                muzzle,
                forward,
                def.damage * damage_mult(kind, &up, &vitals) * up.explosive,
            );
            return;
        }
        _ => {}
    }

    let aiming = cam_fx.zoom;
    let pellets = def.pellets
        + if matches!(kind, WeaponKind::Shotgun | WeaponKind::SuperShotgun) {
            up.shotgun_pellets
        } else {
            0
        };
    let spread = if aiming {
        def.spread * 0.25
    } else if def.mode == FireMode::Flame {
        def.spread * (0.7 + arsenal.spin * 0.4)
    } else if arsenal.overdrive_t > 0.0 {
        def.spread * 1.35
    } else {
        def.spread
    };
    fire_hitscan(
        &mut commands,
        &mut fx,
        &assets,
        &level,
        &up,
        &vitals,
        &mut events.hits,
        &mut events.explosions,
        &mut events.gore,
        &targets,
        kind,
        origin,
        forward,
        rot,
        muzzle,
        pellets,
        spread,
        1.0,
        def.pierce,
        false,
        0.0,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn melee_attack(
    time: Res<Time>,
    input: Res<PlayerInput>,
    up: Res<Upgrades>,
    vitals: Res<Vitals>,
    mut melee: ResMut<super::melee::MeleeState>,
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
    let flat = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();

    // Glory kill on F press when a glowing / executable foe is in reach.
    if input.melee && pl.melee_cd <= 0.0 {
        let mut finisher: Option<(Entity, Vec3, f32)> = None;
        for (entity, tf, en) in &enemies {
            if !super::chainsaw::is_executable(en) {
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
            cam_fx.kill_hit(fx::KillFxKind::Finisher);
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
    let auto_heavy =
        melee.holding && melee.hold_t >= super::melee::HEAVY_HOLD + super::melee::HEAVY_AUTO_EXTRA;
    let release = input.melee_released || auto_heavy;
    if !release || pl.melee_cd > 0.0 {
        if melee.holding && melee.hold_t >= super::melee::HEAVY_HOLD {
            cam_fx.banner = "SHOTGUN BLAST READY".into();
            cam_fx.banner_t = cam_fx.banner_t.max(0.15);
        }
        return;
    }

    let heavy = melee.hold_t >= super::melee::HEAVY_HOLD || auto_heavy;
    melee.hold_t = 0.0;
    melee.holding = false;
    melee.last = if heavy {
        super::melee::PunchKind::Heavy
    } else {
        super::melee::PunchKind::Quick
    };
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
#[allow(clippy::too_many_arguments)]
pub(super) fn parry_projectiles(
    melee: Res<super::melee::MeleeState>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    player: Query<(&Transform, &Player)>,
    mut projectiles: Query<(&mut Transform, &mut crate::projectile::Projectile), Without<Player>>,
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
