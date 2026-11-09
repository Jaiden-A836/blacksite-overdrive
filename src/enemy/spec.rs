//! Enemy archetypes, names, and procedural variant rolls.

use bevy::prelude::*;
use rand::Rng;

use crate::core::EnemyKind;

pub struct Spec {
    pub radius: f32,
    pub height: f32,
    pub hp: f32,
    pub speed: f32,
    pub color: Color,
    pub scale: f32,
    pub resist: f32,
}

/// Procedural per-spawn mutation layered on top of a base archetype.
#[derive(Clone, Copy)]
pub struct Variant {
    pub size: f32,
    pub hp: f32,
    pub speed: f32,
    pub dmg: f32,
    pub tint: Color,
}

pub fn spec(kind: EnemyKind) -> Spec {
    match kind {
        EnemyKind::Grunt => Spec {
            radius: 0.42,
            height: 1.85,
            hp: 58.0,
            speed: 5.2,
            color: Color::srgb(0.77, 0.36, 0.21),
            scale: 1.0,
            resist: 1.0,
        },
        EnemyKind::Rusher => Spec {
            radius: 0.36,
            height: 1.6,
            hp: 36.0,
            speed: 9.2,
            color: Color::srgb(0.86, 0.27, 0.19),
            scale: 0.88,
            resist: 1.25,
        },
        EnemyKind::Heavy => Spec {
            radius: 0.78,
            height: 2.8,
            hp: 280.0,
            speed: 3.0,
            color: Color::srgb(0.27, 0.43, 0.66),
            scale: 1.5,
            resist: 0.35,
        },
        EnemyKind::Marksman => Spec {
            radius: 0.38,
            height: 2.0,
            hp: 52.0,
            speed: 4.5,
            color: Color::srgb(0.22, 0.59, 0.43),
            scale: 1.08,
            resist: 1.0,
        },
        EnemyKind::Bomber => Spec {
            radius: 0.45,
            height: 1.7,
            hp: 42.0,
            speed: 7.6,
            color: Color::srgb(0.82, 0.59, 0.16),
            scale: 0.95,
            resist: 1.0,
        },
        EnemyKind::Swarm => Spec {
            radius: 0.28,
            height: 1.1,
            hp: 18.0,
            speed: 10.5,
            color: Color::srgb(0.78, 0.27, 0.59),
            scale: 0.65,
            resist: 1.4,
        },
        EnemyKind::Spitter => Spec {
            radius: 0.44,
            height: 1.75,
            hp: 64.0,
            speed: 4.8,
            color: Color::srgb(0.35, 0.71, 0.24),
            scale: 1.0,
            resist: 1.0,
        },
        EnemyKind::Stalker => Spec {
            radius: 0.34,
            height: 1.9,
            hp: 48.0,
            speed: 7.8,
            color: Color::srgb(0.43, 0.31, 0.63),
            scale: 0.95,
            resist: 1.15,
        },
        EnemyKind::Berserker => Spec {
            radius: 0.48,
            height: 2.1,
            hp: 110.0,
            speed: 6.2,
            color: Color::srgb(0.78, 0.2, 0.16),
            scale: 1.15,
            resist: 0.85,
        },
        EnemyKind::Shield => Spec {
            radius: 0.6,
            height: 2.2,
            hp: 190.0,
            speed: 3.4,
            color: Color::srgb(0.35, 0.47, 0.63),
            scale: 1.25,
            resist: 0.45,
        },
        EnemyKind::Drone => Spec {
            radius: 0.4,
            height: 1.4,
            hp: 44.0,
            speed: 6.8,
            color: Color::srgb(0.27, 0.59, 0.78),
            scale: 0.9,
            resist: 1.1,
        },
        EnemyKind::Bruiser => Spec {
            radius: 0.7,
            height: 2.5,
            hp: 210.0,
            speed: 4.2,
            color: Color::srgb(0.71, 0.39, 0.2),
            scale: 1.35,
            resist: 0.5,
        },
        EnemyKind::Cannon => Spec {
            radius: 0.85,
            height: 2.4,
            hp: 240.0,
            speed: 2.2,
            color: Color::srgb(0.75, 0.27, 0.27),
            scale: 1.55,
            resist: 0.4,
        },
        EnemyKind::Leaper => Spec {
            radius: 0.4,
            height: 1.55,
            hp: 46.0,
            speed: 8.4,
            color: Color::srgb(0.2, 0.71, 0.51),
            scale: 0.92,
            resist: 1.2,
        },
        EnemyKind::Warden => Spec {
            radius: 0.95,
            height: 3.1,
            hp: 420.0,
            speed: 2.6,
            color: Color::srgb(0.59, 0.24, 0.71),
            scale: 1.7,
            resist: 0.3,
        },
        EnemyKind::Phantom => Spec {
            radius: 0.32,
            height: 1.85,
            hp: 40.0,
            speed: 8.6,
            color: Color::srgb(0.35, 0.47, 0.71),
            scale: 0.9,
            resist: 1.3,
        },
        EnemyKind::Virt => Spec {
            radius: 0.5,
            height: 2.2,
            hp: 72.0,
            speed: 3.8,
            color: Color::srgb(0.94, 0.9, 0.7),
            scale: 1.15,
            resist: 0.95,
        },
        EnemyKind::Crawler => Spec {
            radius: 0.36,
            height: 1.7,
            hp: 54.0,
            speed: 7.2,
            color: Color::srgb(0.67, 0.55, 0.39),
            scale: 0.95,
            resist: 1.1,
        },
        EnemyKind::Sentry => Spec {
            radius: 0.55,
            height: 2.0,
            hp: 95.0,
            speed: 1.4,
            color: Color::srgb(0.51, 0.55, 0.47),
            scale: 1.1,
            resist: 0.7,
        },
        EnemyKind::Flayer => Spec {
            radius: 0.42,
            height: 1.7,
            hp: 68.0,
            speed: 7.4,
            color: Color::srgb(0.71, 0.31, 0.78),
            scale: 1.0,
            resist: 1.05,
        },
        EnemyKind::Goliath => Spec {
            radius: 1.35,
            height: 4.2,
            hp: 720.0,
            speed: 2.1,
            color: Color::srgb(0.59, 0.35, 0.24),
            scale: 2.35,
            resist: 0.22,
        },
    }
}

pub fn kind_name(kind: EnemyKind) -> &'static str {
    match kind {
        EnemyKind::Grunt => "GRUNT",
        EnemyKind::Rusher => "RUSHER",
        EnemyKind::Heavy => "HEAVY",
        EnemyKind::Marksman => "MARKSMAN",
        EnemyKind::Bomber => "BOMBER",
        EnemyKind::Swarm => "SWARM",
        EnemyKind::Spitter => "SPITTER",
        EnemyKind::Stalker => "STALKER",
        EnemyKind::Berserker => "BERSERKER",
        EnemyKind::Shield => "SHIELD",
        EnemyKind::Drone => "DRONE",
        EnemyKind::Bruiser => "BRUISER",
        EnemyKind::Cannon => "CANNON",
        EnemyKind::Leaper => "LEAPER",
        EnemyKind::Warden => "WARDEN",
        EnemyKind::Phantom => "PHANTOM",
        EnemyKind::Virt => "VIRT",
        EnemyKind::Crawler => "CRAWLER",
        EnemyKind::Sentry => "SENTRY",
        EnemyKind::Flayer => "FLAYER",
        EnemyKind::Goliath => "GOLIATH",
    }
}

pub fn roll_variant(rng: &mut impl Rng, kind: EnemyKind) -> Variant {
    let size = match kind {
        EnemyKind::Swarm => rng.gen_range(0.72..1.08),
        EnemyKind::Goliath => rng.gen_range(0.92..1.18),
        EnemyKind::Heavy | EnemyKind::Warden | EnemyKind::Bruiser | EnemyKind::Cannon => {
            if rng.gen_bool(0.18) {
                rng.gen_range(1.35..1.85)
            } else {
                rng.gen_range(0.95..1.22)
            }
        }
        _ if rng.gen_bool(0.1) => rng.gen_range(1.55..2.15),
        _ => rng.gen_range(0.78..1.32),
    };
    let hp = rng.gen_range(0.85..1.25);
    let speed = rng.gen_range(0.88..1.22);
    let dmg = rng.gen_range(0.9..1.15);
    let tint = Color::srgb(
        rng.gen_range(0.85..1.12),
        rng.gen_range(0.85..1.12),
        rng.gen_range(0.85..1.12),
    );
    Variant {
        size,
        hp,
        speed,
        dmg,
        tint,
    }
}

pub fn tint_color(base: Color, tint: Color) -> Color {
    let b = base.to_srgba();
    let t = tint.to_srgba();
    Color::srgb(
        (b.red * t.red).min(1.0),
        (b.green * t.green).min(1.0),
        (b.blue * t.blue).min(1.0),
    )
}
