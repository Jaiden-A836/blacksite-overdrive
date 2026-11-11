//! Fuel-limited chainsaw (hold R). Primary ammo recovery tool.

use bevy::prelude::*;

use crate::audio::Sfx;
use crate::core::{CameraFx, Hit, HitKind, PlaySfx, Player, PlayerInput, Vitals};
use crate::doors::Door;
use crate::enemy::Enemy;
use crate::progression::Upgrades;
use crate::props::Prop;

use super::arsenal::Arsenal;

pub const BASE_MAX_FUEL: f32 = 100.0;
const DRAIN_PER_SEC: f32 = 26.0;
const TICK: f32 = 0.11;
const RANGE: f32 = 2.55;
const BASE_DAMAGE: f32 = 32.0;

#[derive(Resource)]
pub struct Chainsaw {
    pub fuel: f32,
    pub max_fuel: f32,
    pub tick: f32,
    pub anim_t: f32,
    pub sawing: bool,
}

impl Default for Chainsaw {
    fn default() -> Self {
        Self {
            fuel: BASE_MAX_FUEL,
            max_fuel: BASE_MAX_FUEL,
            tick: 0.0,
            anim_t: 0.0,
            sawing: false,
        }
    }
}

impl Chainsaw {
    pub fn refill_frac(&mut self, frac: f32) {
        self.fuel = (self.fuel + self.max_fuel * frac).min(self.max_fuel);
    }

    pub fn grow_tank(&mut self, add: f32, refill_frac: f32) {
        self.max_fuel += add;
        self.refill_frac(refill_frac);
    }
}

/// Executable / glory-kill threshold (HP fraction).
pub const EXEC_FRAC: f32 = 0.38;

pub fn is_executable(en: &Enemy) -> bool {
    en.hp > 0.0 && (en.hp / en.max_hp <= EXEC_FRAC || en.stagger > 0.15)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn chainsaw_attack(
    time: Res<Time>,
    input: Res<PlayerInput>,
    up: Res<Upgrades>,
    vitals: Res<Vitals>,
    mut saw: ResMut<Chainsaw>,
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
    saw.anim_t = (saw.anim_t - dt).max(0.0);
    saw.tick = (saw.tick - dt).max(0.0);

    let Ok((ptf, mut pl)) = player.single_mut() else {
        saw.sawing = false;
        return;
    };

    let want = input.chainsaw_held && saw.fuel > 0.5 && arsenal.finisher_t <= 0.0;
    if !want {
        saw.sawing = false;
        return;
    }

    saw.sawing = true;
    saw.fuel = (saw.fuel - DRAIN_PER_SEC * dt / up.chainsaw.max(0.5)).max(0.0);
    saw.anim_t = saw.anim_t.max(0.12);
    arsenal.melee_t = arsenal.melee_t.max(0.12);
    cam_fx.muzzle = cam_fx.muzzle.max(0.25);
    cam_fx.shake(0.08);

    if saw.tick > 0.0 {
        return;
    }
    saw.tick = TICK;

    let origin = pl.eye_pos(ptf.translation);
    let forward = pl.look_dir();
    let flat = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
    let dmg = BASE_DAMAGE * up.melee * if vitals.dmg_boost > 0.0 { 1.35 } else { 1.0 };

    let mut best: Option<(Entity, Vec3, f32)> = None;
    for (entity, tf, en) in &enemies {
        if en.hp <= 0.0 {
            continue;
        }
        let center = tf.translation + Vec3::Y * en.height * 0.45;
        let to = center - origin;
        let dist = to.length();
        if dist > RANGE + en.radius || to.normalize_or_zero().dot(forward) < 0.28 {
            continue;
        }
        if best.is_none_or(|(_, _, d)| dist < d) {
            best = Some((entity, center, dist));
        }
    }

    if let Some((entity, center, _)) = best {
        sfx.write(PlaySfx::loud(Sfx::Melee, 0.85));
        cam_fx.say("CHAINSAW");
        hits.write(Hit {
            target: entity,
            damage: dmg,
            dir: (flat + Vec3::Y * 0.1).normalize_or_zero(),
            knockback: 4.5,
            headshot: false,
            point: center,
            kind: HitKind::Chainsaw,
        });
        pl.melee_cd = pl.melee_cd.max(0.05);
        return;
    }

    for (entity, tf, p) in &props {
        let to = tf.translation - origin;
        if to.length() < RANGE + p.radius && to.normalize_or_zero().dot(forward) > 0.25 {
            hits.write(Hit {
                target: entity,
                damage: dmg * 0.9,
                dir: flat,
                knockback: 8.0,
                headshot: false,
                point: tf.translation,
                kind: HitKind::Chainsaw,
            });
            sfx.write(PlaySfx::ui(Sfx::Melee));
            return;
        }
    }
    for (entity, tf, d) in &doors {
        let to = tf.translation - origin;
        if to.length() < RANGE + d.radius && to.normalize_or_zero().dot(forward) > 0.25 {
            hits.write(Hit {
                target: entity,
                damage: dmg,
                dir: flat,
                knockback: 0.0,
                headshot: false,
                point: tf.translation,
                kind: HitKind::Chainsaw,
            });
            sfx.write(PlaySfx::ui(Sfx::Melee));
            return;
        }
    }
}
