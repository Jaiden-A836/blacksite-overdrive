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
    pub eye: Color,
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
            color: Color::srgb(0.23, 0.04, 0.04),
            eye: Color::srgb(1.0, 0.55, 0.08),
            scale: 1.0,
            resist: 1.0,
        },
        EnemyKind::Rusher => Spec {
            radius: 0.36,
            height: 1.6,
            hp: 36.0,
            speed: 9.2,
            color: Color::srgb(0.32, 0.09, 0.03),
            eye: Color::srgb(1.0, 0.05, 0.05),
            scale: 0.88,
            resist: 1.25,
        },
        EnemyKind::Heavy => Spec {
            radius: 0.78,
            height: 2.8,
            hp: 280.0,
            speed: 3.0,
            color: Color::srgb(0.07, 0.09, 0.16),
            eye: Color::srgb(0.15, 0.85, 1.0),
            scale: 1.5,
            resist: 0.35,
        },
        EnemyKind::Marksman => Spec {
            radius: 0.38,
            height: 2.0,
            hp: 52.0,
            speed: 4.5,
            color: Color::srgb(0.04, 0.20, 0.14),
            eye: Color::srgb(1.0, 0.05, 0.15),
            scale: 1.08,
            resist: 1.0,
        },
        EnemyKind::Bomber => Spec {
            radius: 0.45,
            height: 1.7,
            hp: 42.0,
            speed: 7.6,
            color: Color::srgb(0.30, 0.20, 0.03),
            eye: Color::srgb(1.0, 0.25, 0.0),
            scale: 0.95,
            resist: 1.0,
        },
        EnemyKind::Swarm => Spec {
            radius: 0.28,
            height: 1.1,
            hp: 18.0,
            speed: 10.5,
            color: Color::srgb(0.25, 0.04, 0.16),
            eye: Color::srgb(1.0, 0.25, 0.7),
            scale: 0.65,
            resist: 1.4,
        },
        EnemyKind::Spitter => Spec {
            radius: 0.44,
            height: 1.75,
            hp: 64.0,
            speed: 4.8,
            color: Color::srgb(0.07, 0.23, 0.04),
            eye: Color::srgb(0.45, 1.0, 0.1),
            scale: 1.0,
            resist: 1.0,
        },
        EnemyKind::Stalker => Spec {
            radius: 0.34,
            height: 1.9,
            hp: 48.0,
            speed: 7.8,
            color: Color::srgb(0.03, 0.03, 0.04),
            eye: Color::srgb(0.85, 0.05, 1.0),
            scale: 0.95,
            resist: 1.15,
        },
        EnemyKind::Berserker => Spec {
            radius: 0.48,
            height: 2.1,
            hp: 110.0,
            speed: 6.2,
            color: Color::srgb(0.30, 0.01, 0.01),
            eye: Color::srgb(1.0, 0.7, 0.05),
            scale: 1.15,
            resist: 0.85,
        },
        EnemyKind::Shield => Spec {
            radius: 0.6,
            height: 2.2,
            hp: 190.0,
            speed: 3.4,
            color: Color::srgb(0.10, 0.12, 0.17),
            eye: Color::srgb(0.25, 0.7, 1.0),
            scale: 1.25,
            resist: 0.45,
        },
        EnemyKind::Drone => Spec {
            radius: 0.4,
            height: 1.4,
            hp: 44.0,
            speed: 6.8,
            color: Color::srgb(0.04, 0.13, 0.23),
            eye: Color::srgb(0.1, 1.0, 1.0),
            scale: 0.9,
            resist: 1.1,
        },
        EnemyKind::Bruiser => Spec {
            radius: 0.7,
            height: 2.5,
            hp: 210.0,
            speed: 4.2,
            color: Color::srgb(0.16, 0.06, 0.03),
            eye: Color::srgb(1.0, 0.35, 0.05),
            scale: 1.35,
            resist: 0.5,
        },
        EnemyKind::Cannon => Spec {
            radius: 0.85,
            height: 2.4,
            hp: 240.0,
            speed: 2.2,
            color: Color::srgb(0.20, 0.04, 0.06),
            eye: Color::srgb(1.0, 0.25, 0.05),
            scale: 1.55,
            resist: 0.4,
        },
        EnemyKind::Leaper => Spec {
            radius: 0.4,
            height: 1.55,
            hp: 46.0,
            speed: 8.4,
            color: Color::srgb(0.04, 0.23, 0.14),
            eye: Color::srgb(0.05, 1.0, 0.45),
            scale: 0.92,
            resist: 1.2,
        },
        EnemyKind::Warden => Spec {
            radius: 0.95,
            height: 3.1,
            hp: 420.0,
            speed: 2.6,
            color: Color::srgb(0.13, 0.02, 0.17),
            eye: Color::srgb(1.0, 0.1, 0.75),
            scale: 1.7,
            resist: 0.3,
        },
        EnemyKind::Phantom => Spec {
            radius: 0.32,
            height: 1.85,
            hp: 40.0,
            speed: 8.6,
            color: Color::srgb(0.04, 0.05, 0.10),
            eye: Color::srgb(0.25, 0.85, 1.0),
            scale: 0.9,
            resist: 1.3,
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
    }
}

pub fn roll_variant(rng: &mut impl Rng, kind: EnemyKind) -> Variant {
    // Swarm stays small; heavies stay chunky. Everything else gets wild mutations.
    let wild = !matches!(
        kind,
        EnemyKind::Swarm
            | EnemyKind::Heavy
            | EnemyKind::Shield
            | EnemyKind::Bruiser
            | EnemyKind::Cannon
            | EnemyKind::Warden
    );
    let size = if wild {
        rng.gen_range(0.82..1.28)
    } else {
        rng.gen_range(0.92..1.12)
    };
    let hp = rng.gen_range(0.85..1.25);
    let speed = rng.gen_range(0.88..1.22);
    let dmg = rng.gen_range(0.9..1.15);
    let tint = Color::srgb(
        rng.gen_range(0.7..1.15),
        rng.gen_range(0.7..1.15),
        rng.gen_range(0.7..1.15),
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
