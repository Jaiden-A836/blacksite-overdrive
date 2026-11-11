//! Charge-limited chainsaw (hold R to rev; spends one charge on contact).

use bevy::prelude::*;

use crate::audio::Sfx;
use crate::core::{CameraFx, EnemyKind, Hit, HitKind, PlaySfx, Player, PlayerInput};
use crate::enemy::Enemy;
use crate::progression::Upgrades;

use super::arsenal::Arsenal;

/// Starting / base fuel charges (Doom-style uses).
pub const BASE_CHARGES: u32 = 3;
const RANGE: f32 = 2.85;
/// Non-bosses die instantly; bosses take a chunk of max HP.
const BOSS_HP_FRAC: f32 = 0.22;
const BOSS_FLAT: f32 = 160.0;
const ATTACK_CD: f32 = 0.55;

#[derive(Resource)]
pub struct Chainsaw {
    pub charges: u32,
    pub max_charges: u32,
    pub anim_t: f32,
    pub attack_cd: f32,
    /// True while R is held and at least one charge remains (viewmodel revving).
    pub sawing: bool,
}

impl Default for Chainsaw {
    fn default() -> Self {
        Self {
            charges: BASE_CHARGES,
            max_charges: BASE_CHARGES,
            anim_t: 0.0,
            attack_cd: 0.0,
            sawing: false,
        }
    }
}

impl Chainsaw {
    pub fn add_charges(&mut self, n: u32) {
        self.charges = (self.charges + n).min(self.max_charges);
    }

    pub fn grow_max(&mut self, add: u32, refill: u32) {
        self.max_charges = self.max_charges.saturating_add(add);
        self.add_charges(refill);
    }

    pub fn ratio(&self) -> f32 {
        self.charges as f32 / self.max_charges.max(1) as f32
    }
}

/// Executable / glory-kill threshold (HP fraction).
pub const EXEC_FRAC: f32 = 0.38;

pub fn is_executable(en: &Enemy) -> bool {
    en.hp > 0.0 && (en.hp / en.max_hp <= EXEC_FRAC || en.stagger > 0.15)
}

pub fn is_boss_kind(kind: EnemyKind) -> bool {
    matches!(kind, EnemyKind::Warden | EnemyKind::Goliath)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn chainsaw_attack(
    time: Res<Time>,
    input: Res<PlayerInput>,
    up: Res<Upgrades>,
    mut saw: ResMut<Chainsaw>,
    mut arsenal: ResMut<Arsenal>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    mut hits: EventWriter<Hit>,
    mut player: Query<(&Transform, &mut Player)>,
    enemies: Query<(Entity, &Transform, &Enemy)>,
) {
    let dt = time.delta_secs();
    saw.anim_t = (saw.anim_t - dt).max(0.0);
    saw.attack_cd = (saw.attack_cd - dt).max(0.0);

    let Ok((ptf, mut pl)) = player.single_mut() else {
        saw.sawing = false;
        return;
    };

    if arsenal.finisher_t > 0.0 {
        saw.sawing = false;
        return;
    }

    if !input.chainsaw_held {
        saw.sawing = false;
        return;
    }
    if saw.charges == 0 {
        saw.sawing = false;
        return;
    }

    // Hold R: keep the saw up/running until an enemy is in range.
    saw.sawing = true;
    saw.anim_t = saw.anim_t.max(0.12);
    arsenal.melee_t = arsenal.melee_t.max(0.12);
    cam_fx.muzzle = cam_fx.muzzle.max(0.18);
    cam_fx.shake(0.04);

    if saw.attack_cd > 0.0 {
        return;
    }

    let origin = pl.eye_pos(ptf.translation);
    let forward = pl.look_dir();
    let flat = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();

    let mut best: Option<(Entity, Vec3, f32, bool, f32)> = None;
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
        if best.is_none_or(|(_, _, d, _, _)| dist < d) {
            best = Some((
                entity,
                center,
                dist,
                is_boss_kind(en.kind),
                en.hp.max(en.max_hp),
            ));
        }
    }

    let Some((entity, center, _, boss, hp)) = best else {
        return;
    };

    // Spend one charge on contact (Doom-style use).
    saw.charges = saw.charges.saturating_sub(1);
    saw.attack_cd = ATTACK_CD;
    saw.anim_t = saw.anim_t.max(0.45);
    arsenal.melee_t = arsenal.melee_t.max(0.35);
    cam_fx.shake(0.22);
    cam_fx.punch(0.28, 4.5);

    let damage = if boss {
        (hp * BOSS_HP_FRAC + BOSS_FLAT) * up.melee.max(0.5)
    } else {
        // Instant kill for standard fodder.
        hp * 20.0 + 9_999.0
    };

    sfx.write(PlaySfx::loud(Sfx::Melee, 1.0));
    cam_fx.say(if boss { "SAW HIT" } else { "CHAINSAW" });
    hits.write(Hit {
        target: entity,
        damage,
        dir: (flat + Vec3::Y * 0.12).normalize_or_zero(),
        knockback: if boss { 7.0 } else { 11.0 },
        headshot: false,
        point: center,
        kind: HitKind::Chainsaw,
    });
    pl.melee_cd = pl.melee_cd.max(0.12);
}
