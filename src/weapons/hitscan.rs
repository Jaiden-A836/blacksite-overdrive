//! Hitscan resolution: ray tests against enemies, props and doors, damage
//! scaling, and the tracer / impact effects for each pellet.

use bevy::prelude::*;
use rand::Rng;

use super::defs::{FireMode, WeaponKind};
use crate::assets::GameAssets;
use crate::core::{Explode, Hit, HitKind, Vitals};
use crate::doors::Door;
use crate::enemy::Enemy;
use crate::fx::Fx;
use crate::level::Level;
use crate::progression::Upgrades;
use crate::props::Prop;

/// Anything a bullet can strike, reduced to an upright cylinder plus optional head sphere.
pub(super) struct Target {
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

pub(super) fn collect_targets(
    enemies: &Query<(Entity, &Transform, &Enemy)>,
    props: &Query<(Entity, &Transform, &Prop), Without<Enemy>>,
    doors: &Query<(Entity, &Transform, &Door)>,
) -> Vec<Target> {
    // Head size and offset scale with body height (tuned on a 1.85 m grunt).
    let enemies = enemies.iter().map(|(entity, tf, e)| {
        let k = e.height / 1.85;
        Target {
            entity,
            base: tf.translation,
            radius: e.radius,
            height: e.height,
            head: Some((tf.translation + Vec3::Y * (e.height - 0.28 * k), 0.27 * k)),
        }
    });
    // Props and doors are centred on their transform rather than standing on it.
    let centred = |entity, center: Vec3, radius, height: f32| Target {
        entity,
        base: center - Vec3::Y * height * 0.5,
        radius,
        height,
        head: None,
    };
    enemies
        .chain(
            props
                .iter()
                .map(|(e, tf, p)| centred(e, tf.translation, p.radius, p.height)),
        )
        .chain(
            doors
                .iter()
                .map(|(e, tf, d)| centred(e, tf.translation, d.radius, d.height)),
        )
        .collect()
}

/// Direction and distance to `point` if it lies within `reach` and inside the
/// aim cone (`min_dot` is the cosine of the half-angle).
pub(super) fn in_cone(
    origin: Vec3,
    forward: Vec3,
    point: Vec3,
    reach: f32,
    min_dot: f32,
) -> Option<(Vec3, f32)> {
    let to = point - origin;
    let dist = to.length();
    let dir = to.normalize_or_zero();
    (dist <= reach && dir.dot(forward) >= min_dot).then_some((dir, dist))
}

pub(super) fn damage_mult(kind: WeaponKind, up: &Upgrades, vitals: &Vitals) -> f32 {
    let mut m = up.damage * if vitals.dmg_boost > 0.0 { 1.6 } else { 1.0 };
    if up.last_stand && vitals.hp < vitals.max_hp * 0.35 {
        m *= 1.25;
    }
    match kind.family() {
        crate::weapons::WeaponFamily::Heavy => m *= up.heavy,
        crate::weapons::WeaponFamily::Special => m *= up.special,
        _ => {}
    }
    match kind {
        WeaponKind::Shotgun | WeaponKind::SuperShotgun => m *= up.shotgun,
        WeaponKind::Smg | WeaponKind::Rifle | WeaponKind::Minigun | WeaponKind::Plasma => {
            m *= up.suppressor
        }
        WeaponKind::Flamethrower => m *= 1.15 * up.suppressor,
        WeaponKind::Revolver | WeaponKind::HandCannon | WeaponKind::Pistol => m *= up.sidearm,
        WeaponKind::Nailgun | WeaponKind::ArcCaster => m *= up.special,
        _ => {}
    }
    m
}

/// Shared state for every hitscan volley fired this frame.
pub(super) struct Shooter<'a> {
    pub assets: &'a GameAssets,
    pub level: &'a Level,
    pub up: &'a Upgrades,
    pub vitals: &'a Vitals,
    pub targets: &'a [Target],
    pub kind: WeaponKind,
    pub origin: Vec3,
    pub rot: Quat,
    pub muzzle: Vec3,
}

/// One trigger pull worth of pellets.
pub(super) struct Volley {
    pub dir: Vec3,
    pub pellets: u32,
    /// Cone half-angle in degrees.
    pub spread: f32,
    pub dmg_scale: f32,
    pub pierce: u32,
    /// Radius of the explosion each hit sets off, if any.
    pub blast: Option<f32>,
}

impl Shooter<'_> {
    pub(super) fn fire(
        &self,
        fx: &mut Fx,
        hits: &mut EventWriter<Hit>,
        explosions: &mut EventWriter<Explode>,
        volley: Volley,
    ) {
        let Self {
            assets,
            level,
            up,
            kind,
            origin,
            ..
        } = *self;
        let def = kind.def();
        let mult = damage_mult(kind, up, self.vitals) * volley.dmg_scale;
        let falls_off = matches!(
            kind,
            WeaponKind::Shotgun
                | WeaponKind::SuperShotgun
                | WeaponKind::Smg
                | WeaponKind::Flamethrower
        );
        let (tracer_width, tracer_mat) = match kind {
            WeaponKind::Sniper => (0.08, &assets.cyan),
            WeaponKind::Plasma => (0.06, &assets.cyan),
            WeaponKind::Flamethrower => (0.09, &assets.fire),
            WeaponKind::HandCannon | WeaponKind::Revolver => (0.045, &assets.gold),
            _ => (0.032, &assets.spark),
        };
        let flame = def.mode == FireMode::Flame;
        let mut rng = rand::thread_rng();
        for n in 0..volley.pellets {
            let dir = if volley.spread > 0.0 {
                let angle = rng.gen_range(0.0..std::f32::consts::TAU);
                let radius = (rng.gen::<f32>().sqrt() * volley.spread.to_radians()).tan();
                let offset = self.rot * Vec3::new(angle.cos() * radius, angle.sin() * radius, 0.0);
                (volley.dir + offset).normalize()
            } else {
                volley.dir
            };
            let wall_t = level.ray(origin, dir, def.range);
            let mut end_t = wall_t;
            let struck = aim_ray(origin, dir, self.targets, wall_t);
            for (pierced, (t, entity, head)) in struck.into_iter().enumerate() {
                let mut damage = def.damage * mult;
                if falls_off {
                    damage *= (1.0 - 0.45 * t / def.range).max(0.4);
                }
                if head {
                    damage *= 2.0 * up.headshot;
                }
                if rng.gen::<f32>() < up.crit {
                    damage *= 2.0;
                }
                let point = origin + dir * t;
                hits.write(Hit {
                    target: entity,
                    damage,
                    dir,
                    knockback: def.knock,
                    headshot: head,
                    point,
                    kind: HitKind::Bullet,
                });
                if let Some(radius) = volley.blast {
                    explosions.write(Explode {
                        pos: point,
                        radius: radius * up.explosive,
                        damage: damage * 0.55 * up.explosive,
                        by_player: true,
                        force: 10.0,
                    });
                }
                if pierced >= volley.pierce as usize {
                    end_t = t;
                    break;
                }
            }
            let end = origin + dir * end_t;
            // Tracers are capped so a 20-pellet blast does not drain the pool.
            if n < 5 {
                fx.tracer(self.muzzle, end, tracer_width, tracer_mat);
            }
            if end_t >= wall_t - 0.01 && wall_t < def.range {
                fx.impact_decal(level, end, dir, flame || volley.blast.is_some());
                let (material, count) = if flame {
                    (&assets.fire, 3)
                } else {
                    (&assets.spark, 5)
                };
                fx.burst(material, end, -dir, count, 5.5, 0.08, 0.35, 16.0, false);
            }
        }
    }
}
