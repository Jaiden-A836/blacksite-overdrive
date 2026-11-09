//! Enemy entity construction from composed mesh parts.

use bevy::prelude::*;
use rand::Rng;

use super::model::{assemble, ModelMats};
use super::spec::{roll_variant, spec, tint_color};
use super::{Enemy, Model};
use crate::assets::{glow, matte, GameAssets};
use crate::core::{EnemyKind, LevelEntity};

#[allow(clippy::too_many_arguments)]
pub fn spawn_enemy(
    commands: &mut Commands,
    assets: &GameAssets,
    materials: &mut Assets<StandardMaterial>,
    kind: EnemyKind,
    elite: bool,
    pos: Vec3,
    room: usize,
    hp_scale: f32,
    dmg_scale: f32,
    awake: bool,
) {
    let mut rng = rand::thread_rng();
    let s = spec(kind);
    let variant = roll_variant(&mut rng, kind);
    let elite_k = if elite { 1.25 } else { 1.0 };
    let scale = s.scale * elite_k * variant.size;
    let color = if elite {
        Color::srgb(0.85, 0.55, 0.08)
    } else {
        tint_color(s.color, variant.tint)
    };
    let mat = matte(materials, color);
    let eye = glow(materials, s.eye);
    let hp = s.hp * hp_scale * variant.hp * if elite { 2.4 } else { 1.0 };
    let dark = matte(materials, Color::srgb(0.12, 0.12, 0.14));
    let accent = match kind {
        EnemyKind::Shield => glow(materials, Color::srgb(0.25, 0.65, 1.0)),
        EnemyKind::Spitter => glow(materials, Color::srgb(0.35, 0.95, 0.15)),
        EnemyKind::Drone | EnemyKind::Phantom => glow(materials, Color::srgb(0.15, 0.85, 0.95)),
        EnemyKind::Berserker | EnemyKind::Cannon => glow(materials, Color::srgb(1.0, 0.15, 0.04)),
        EnemyKind::Warden => glow(materials, Color::srgb(0.95, 0.15, 0.85)),
        EnemyKind::Leaper => glow(materials, Color::srgb(0.15, 0.95, 0.5)),
        EnemyKind::Stalker => glow(materials, Color::srgb(0.7, 0.1, 0.9)),
        EnemyKind::Heavy | EnemyKind::Bruiser => glow(materials, Color::srgb(0.2, 0.55, 0.9)),
        _ => assets.gun_dark.clone(),
    };
    let mats = ModelMats {
        body: mat.clone(),
        dark: dark.clone(),
        eye: eye.clone(),
        accent,
        head: assets.head.clone(),
        gun: assets.gun_dark.clone(),
        fire: assets.fire.clone(),
    };

    let model = commands
        .spawn((
            Transform::from_scale(Vec3::splat(scale)),
            Visibility::default(),
            Model,
        ))
        .with_children(|p| {
            assemble(p, assets, &mats, kind);
            if elite {
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(assets.gold.clone()),
                    Transform::from_xyz(0.0, 2.05, 0.0).with_scale(Vec3::new(0.36, 0.1, 0.36)),
                ));
            }
        })
        .id();

    commands
        .spawn((
            Transform::from_translation(pos),
            Visibility::default(),
            Enemy {
                kind,
                elite,
                hp,
                max_hp: hp,
                dmg_scale: dmg_scale * variant.dmg * if elite { 1.25 } else { 1.0 },
                awake,
                vel: Vec3::ZERO,
                attack_cd: rng.gen_range(0.4..1.8),
                burst_left: 0,
                burst_t: 0.0,
                windup: 0.0,
                strafe: 1.0,
                strafe_t: 1.0,
                stagger: 0.0,
                flash: 0.0,
                slide_cd: 0.0,
                room,
                model,
                mat,
                base: color,
                los: false,
                los_t: 0.0,
                laser: None,
                anim: rng.gen_range(0.0..6.0),
                radius: s.radius * elite_k * variant.size,
                height: s.height * elite_k * variant.size,
                speed: s.speed * variant.speed * if elite { 1.08 } else { 1.0 },
                lunge: 0.0,
                lunge_cd: 1.0,
                beep: 0.0,
                scale: s.resist,
                hover: matches!(kind, EnemyKind::Drone),
            },
            LevelEntity,
        ))
        .add_child(model);
}
