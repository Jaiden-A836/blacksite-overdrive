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
            color: Color::srgb(0.92, 0.55, 0.32),
            scale: 1.0,
            resist: 1.0,
        },
        EnemyKind::Rusher => Spec {
            radius: 0.38,
            height: 1.75,
            hp: 36.0,
            speed: 9.2,
            color: Color::srgb(0.95, 0.38, 0.28),
            scale: 1.0,
            resist: 1.25,
        },
        EnemyKind::Heavy => Spec {
            radius: 0.78,
            height: 2.8,
            hp: 280.0,
            speed: 3.0,
            color: Color::srgb(0.45, 0.62, 0.9),
            scale: 1.12,
            resist: 0.35,
        },
        EnemyKind::Marksman => Spec {
            radius: 0.4,
            height: 2.05,
            hp: 52.0,
            speed: 4.5,
            color: Color::srgb(0.35, 0.78, 0.55),
            scale: 1.0,
            resist: 1.0,
        },
        EnemyKind::Bomber => Spec {
            radius: 0.48,
            height: 1.85,
            hp: 42.0,
            speed: 7.6,
            color: Color::srgb(0.95, 0.72, 0.28),
            scale: 1.0,
            resist: 1.0,
        },
        EnemyKind::Swarm => Spec {
            radius: 0.34,
            height: 1.35,
            hp: 18.0,
            speed: 10.5,
            color: Color::srgb(0.95, 0.4, 0.72),
            scale: 0.92,
            resist: 1.4,
        },
        EnemyKind::Spitter => Spec {
            radius: 0.46,
            height: 1.85,
            hp: 64.0,
            speed: 4.8,
            color: Color::srgb(0.48, 0.88, 0.32),
            scale: 1.0,
            resist: 1.0,
        },
        EnemyKind::Stalker => Spec {
            radius: 0.38,
            height: 2.0,
            hp: 48.0,
            speed: 7.8,
            color: Color::srgb(0.62, 0.42, 0.88),
            scale: 1.0,
            resist: 1.15,
        },
        EnemyKind::Berserker => Spec {
            radius: 0.5,
            height: 2.15,
            hp: 110.0,
            speed: 6.2,
            color: Color::srgb(0.95, 0.28, 0.22),
            scale: 1.05,
            resist: 0.85,
        },
        EnemyKind::Shield => Spec {
            radius: 0.62,
            height: 2.3,
            hp: 190.0,
            speed: 3.4,
            color: Color::srgb(0.5, 0.68, 0.9),
            scale: 1.08,
            resist: 0.45,
        },
        EnemyKind::Drone => Spec {
            radius: 0.44,
            height: 1.5,
            hp: 44.0,
            speed: 6.8,
            color: Color::srgb(0.4, 0.78, 0.95),
            scale: 1.0,
            resist: 1.1,
        },
        EnemyKind::Bruiser => Spec {
            radius: 0.72,
            height: 2.55,
            hp: 210.0,
            speed: 4.2,
            color: Color::srgb(0.9, 0.55, 0.3),
            scale: 1.1,
            resist: 0.5,
        },
        EnemyKind::Cannon => Spec {
            radius: 0.85,
            height: 2.4,
            hp: 240.0,
            speed: 2.2,
            color: Color::srgb(0.95, 0.42, 0.35),
            scale: 1.1,
            resist: 0.4,
        },
        EnemyKind::Leaper => Spec {
            radius: 0.42,
            height: 1.7,
            hp: 46.0,
            speed: 8.4,
            color: Color::srgb(0.28, 0.88, 0.62),
            scale: 1.0,
            resist: 1.2,
        },
        EnemyKind::Warden => Spec {
            radius: 0.95,
            height: 3.1,
            hp: 420.0,
            speed: 2.6,
            color: Color::srgb(0.78, 0.4, 0.95),
            scale: 1.18,
            resist: 0.3,
        },
        EnemyKind::Phantom => Spec {
            radius: 0.36,
            height: 1.95,
            hp: 40.0,
            speed: 8.6,
            color: Color::srgb(0.55, 0.7, 0.95),
            scale: 1.0,
            resist: 1.3,
        },
        EnemyKind::Virt => Spec {
            radius: 0.52,
            height: 2.25,
            hp: 72.0,
            speed: 3.8,
            color: Color::srgb(0.98, 0.94, 0.72),
            scale: 1.05,
            resist: 0.95,
        },
        EnemyKind::Crawler => Spec {
            radius: 0.42,
            height: 1.45,
            hp: 54.0,
            speed: 7.2,
            color: Color::srgb(0.85, 0.7, 0.45),
            scale: 1.0,
            resist: 1.1,
        },
        EnemyKind::Sentry => Spec {
            radius: 0.62,
            height: 2.15,
            hp: 120.0,
            speed: 0.0,
            color: Color::srgb(0.72, 0.55, 0.78),
            scale: 1.12,
            resist: 0.55,
        },
        EnemyKind::Flayer => Spec {
            radius: 0.45,
            height: 1.8,
            hp: 68.0,
            speed: 7.4,
            color: Color::srgb(0.9, 0.45, 0.95),
            scale: 1.0,
            resist: 1.05,
        },
        EnemyKind::Goliath => Spec {
            radius: 1.35,
            height: 4.2,
            hp: 720.0,
            speed: 2.1,
            color: Color::srgb(0.82, 0.52, 0.35),
            scale: 1.35,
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
        EnemyKind::Sentry => "TURRET",
        EnemyKind::Flayer => "FLAYER",
        EnemyKind::Goliath => "GOLIATH",
    }
}

pub fn roll_variant(rng: &mut impl Rng, kind: EnemyKind) -> Variant {
    // Keep size variance mild so no kind collapses into unreadably tiny sprites.
    let size = match kind {
        EnemyKind::Swarm => rng.gen_range(0.95..1.12),
        EnemyKind::Goliath => rng.gen_range(0.95..1.15),
        EnemyKind::Heavy | EnemyKind::Warden | EnemyKind::Bruiser | EnemyKind::Cannon => {
            if rng.gen_bool(0.16) {
                rng.gen_range(1.2..1.45)
            } else {
                rng.gen_range(0.96..1.14)
            }
        }
        _ if rng.gen_bool(0.08) => rng.gen_range(1.25..1.55),
        _ => rng.gen_range(0.94..1.14),
    };
    let hp = rng.gen_range(0.85..1.25);
    let speed = rng.gen_range(0.88..1.22);
    let dmg = rng.gen_range(0.9..1.15);
    // Mild tint so palette differences between kinds stay visible.
    let tint = Color::srgb(
        rng.gen_range(0.92..1.06),
        rng.gen_range(0.92..1.06),
        rng.gen_range(0.92..1.06),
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
