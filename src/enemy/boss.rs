//! Procedural boss kits: depth-weighted mutators layered on Warden / Goliath.

use bevy::prelude::*;
use rand::Rng;

use crate::core::EnemyKind;
use crate::projectile::Bolt;

/// Spawn-time profile that reshapes a boss fight without new EnemyKinds.
#[derive(Component, Clone)]
pub struct BossKit {
    /// Flavor prefix shown when the boss wakes (e.g. "QUAKE").
    pub epithet: &'static str,
    /// Rough power band from depth (0 = fresh unlock, 5 = deep run).
    pub tier: u8,
    pub hp_mult: f32,
    pub speed_mult: f32,
    pub dmg_mult: f32,
    pub slam_range: f32,
    pub slam_cd: f32,
    pub slam_windup: f32,
    pub slam_hit: f32,
    pub slam_knock: f32,
    pub slam_radius: f32,
    pub slam_aoe: f32,
    pub has_bolt: bool,
    pub bolt_dmg: f32,
    pub bolt_speed: f32,
    pub bolt_cd_min: f32,
    pub bolt_cd_max: f32,
    pub bolt_size: f32,
    pub bolt: Bolt,
    /// Below 40% HP: fight faster and slam more often.
    pub enrage: bool,
    /// Second slam pulse after the first lands.
    pub twin_pulse: bool,
}

fn base_kit(kind: EnemyKind) -> BossKit {
    match kind {
        EnemyKind::Warden => BossKit {
            epithet: "WARDEN",
            tier: 0,
            hp_mult: 1.0,
            speed_mult: 1.0,
            dmg_mult: 1.0,
            slam_range: 5.5,
            slam_cd: 2.2,
            slam_windup: 0.4,
            slam_hit: 22.0,
            slam_knock: 18.0,
            slam_radius: 3.6,
            slam_aoe: 10.0,
            has_bolt: false,
            bolt_dmg: 10.0,
            bolt_speed: 12.0,
            bolt_cd_min: 2.6,
            bolt_cd_max: 3.6,
            bolt_size: 0.3,
            bolt: Bolt::Magenta,
            enrage: false,
            twin_pulse: false,
        },
        _ => BossKit {
            epithet: "GOLIATH",
            tier: 0,
            hp_mult: 1.0,
            speed_mult: 1.0,
            dmg_mult: 1.0,
            slam_range: 8.0,
            slam_cd: 2.6,
            slam_windup: 0.55,
            slam_hit: 26.0,
            slam_knock: 22.0,
            slam_radius: 4.4,
            slam_aoe: 14.0,
            has_bolt: true,
            bolt_dmg: 14.0,
            bolt_speed: 11.0,
            bolt_cd_min: 2.4,
            bolt_cd_max: 3.4,
            bolt_size: 0.36,
            bolt: Bolt::Fire,
            enrage: false,
            twin_pulse: false,
        },
    }
}

/// Roll a depth-scaled kit. Higher `difficulty` stacks more mutators.
pub fn roll_boss_kit(
    rng: &mut impl Rng,
    kind: EnemyKind,
    difficulty: f32,
    elite: bool,
) -> BossKit {
    let mut kit = base_kit(kind);
    // Tier climbs with depth; elite starts one step higher.
    let tier = ((difficulty - 2.5) * 0.7).floor().clamp(0.0, 5.0) as u8 + u8::from(elite);
    kit.tier = tier.min(5);

    // Baseline depth pressure so late floors always feel heavier.
    let depth = 1.0 + difficulty * 0.045;
    kit.hp_mult *= depth * (1.0 + tier as f32 * 0.06);
    kit.dmg_mult *= (1.0 + difficulty * 0.02).min(1.55);
    kit.speed_mult *= 1.0 + tier as f32 * 0.025;

    let mut tags: Vec<&'static str> = Vec::new();

    // Mutator rolls — chance rises with tier.
    let mutator_chance = 0.35 + tier as f32 * 0.1;
    let rolls = 1 + tier as usize / 2;

    for _ in 0..rolls {
        if !rng.gen_bool(mutator_chance as f64) {
            continue;
        }
        match rng.gen_range(0..8) {
            0 => {
                // Armored husk
                kit.hp_mult *= 1.22;
                kit.speed_mult *= 0.9;
                kit.slam_cd *= 1.1;
                tags.push("IRON");
            }
            1 => {
                // Frenzy
                kit.speed_mult *= 1.18;
                kit.slam_cd *= 0.78;
                kit.slam_windup *= 0.85;
                tags.push("FRENZY");
            }
            2 => {
                // Quake / bigger slam
                kit.slam_range *= 1.2;
                kit.slam_radius *= 1.28;
                kit.slam_aoe *= 1.25;
                kit.slam_knock *= 1.15;
                tags.push("QUAKE");
            }
            3 => {
                // Artillery
                kit.has_bolt = true;
                kit.bolt_dmg *= 1.25;
                kit.bolt_speed *= 1.15;
                kit.bolt_cd_min *= 0.85;
                kit.bolt_cd_max *= 0.85;
                kit.bolt_size *= 1.1;
                kit.bolt = match rng.gen_range(0..4) {
                    0 => Bolt::Fire,
                    1 => Bolt::Magenta,
                    2 => Bolt::Gold,
                    _ => Bolt::Cyan,
                };
                tags.push("SIEGE");
            }
            4 => {
                kit.enrage = true;
                kit.dmg_mult *= 1.08;
                tags.push("RAGE");
            }
            5 => {
                kit.twin_pulse = true;
                kit.slam_hit *= 0.92;
                tags.push("TWIN");
            }
            6 => {
                // Overcharged strikes
                kit.slam_hit *= 1.2;
                kit.slam_knock *= 1.2;
                kit.dmg_mult *= 1.1;
                tags.push("VOLT");
            }
            _ => {
                // Skirmisher — closes faster, shorter reach
                kit.speed_mult *= 1.22;
                kit.slam_range *= 0.9;
                kit.slam_cd *= 0.85;
                tags.push("HUNT");
            }
        }
    }

    // Deep-run guarantees so kits don't stay vanilla forever.
    if tier >= 2 && !kit.has_bolt && kind == EnemyKind::Warden && rng.gen_bool(0.55) {
        kit.has_bolt = true;
        kit.bolt = Bolt::Magenta;
        tags.push("SIEGE");
    }
    if tier >= 3 {
        kit.enrage = true;
        if !tags.iter().any(|t| *t == "RAGE") {
            tags.push("RAGE");
        }
    }
    if tier >= 4 && rng.gen_bool(0.5) {
        kit.twin_pulse = true;
        if !tags.iter().any(|t| *t == "TWIN") {
            tags.push("TWIN");
        }
    }
    if elite {
        kit.hp_mult *= 1.1;
        kit.dmg_mult *= 1.08;
    }

    kit.epithet = if let Some(tag) = tags.first() {
        tag
    } else if kind == EnemyKind::Warden {
        "WARDEN"
    } else {
        "GOLIATH"
    };

    // Keep values in a sane band.
    kit.hp_mult = kit.hp_mult.clamp(0.9, 2.4);
    kit.speed_mult = kit.speed_mult.clamp(0.75, 1.55);
    kit.dmg_mult = kit.dmg_mult.clamp(0.9, 1.9);
    kit.slam_cd = kit.slam_cd.clamp(1.1, 3.4);
    kit.slam_windup = kit.slam_windup.clamp(0.22, 0.75);
    kit
}

impl BossKit {
    pub fn announce(&self, kind: EnemyKind) -> String {
        let name = match kind {
            EnemyKind::Warden => "WARDEN",
            EnemyKind::Goliath => "GOLIATH",
            _ => "BOSS",
        };
        if self.epithet == name {
            format!("{name} ENGAGED")
        } else {
            format!("{} {} ENGAGED", self.epithet, name)
        }
    }

    pub fn enraged(&self, hp: f32, max_hp: f32) -> bool {
        self.enrage && max_hp > 0.0 && hp / max_hp < 0.4
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn deep_kits_scale_harder_than_shallow() {
        let mut rng = StdRng::seed_from_u64(7);
        let shallow = roll_boss_kit(&mut rng, EnemyKind::Warden, 2.0, false);
        let mut rng = StdRng::seed_from_u64(7);
        let deep = roll_boss_kit(&mut rng, EnemyKind::Warden, 8.0, true);
        assert!(deep.tier > shallow.tier);
        assert!(deep.hp_mult >= shallow.hp_mult);
        assert!(deep.dmg_mult >= shallow.dmg_mult);
    }

    #[test]
    fn goliath_keeps_baseline_bolts() {
        let mut rng = StdRng::seed_from_u64(3);
        let kit = roll_boss_kit(&mut rng, EnemyKind::Goliath, 3.0, false);
        assert!(kit.has_bolt);
    }
}
