//! Enemy entity construction and mesh assembly.

use bevy::prelude::*;
use rand::Rng;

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
        Color::srgb(0.95, 0.75, 0.15)
    } else {
        tint_color(s.color, variant.tint)
    };
    let mat = matte(materials, color);
    let eye = glow(materials, s.eye);
    let hp = s.hp * hp_scale * variant.hp * if elite { 2.4 } else { 1.0 };
    let dark = matte(materials, Color::srgb(0.04, 0.04, 0.05));
    let accent = match kind {
        EnemyKind::Shield => glow(materials, Color::srgb(0.3, 0.7, 1.0)),
        EnemyKind::Spitter => glow(materials, Color::srgb(0.4, 1.0, 0.2)),
        EnemyKind::Drone | EnemyKind::Phantom => glow(materials, Color::srgb(0.2, 0.9, 1.0)),
        EnemyKind::Berserker | EnemyKind::Cannon => glow(materials, Color::srgb(1.0, 0.2, 0.05)),
        EnemyKind::Warden => glow(materials, Color::srgb(1.0, 0.2, 0.9)),
        EnemyKind::Leaper => glow(materials, Color::srgb(0.2, 1.0, 0.55)),
        _ => assets.gun_dark.clone(),
    };

    let model = commands
        .spawn((
            Transform::from_scale(Vec3::splat(scale)),
            Visibility::default(),
            Model,
        ))
        .with_children(|p| {
            let wide = match kind {
                EnemyKind::Heavy | EnemyKind::Bruiser | EnemyKind::Shield | EnemyKind::Cannon => {
                    1.4
                }
                EnemyKind::Warden => 1.65,
                EnemyKind::Swarm => 0.75,
                _ => 1.0,
            };
            for x in [-0.13, 0.13] {
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(dark.clone()),
                    Transform::from_xyz(x * wide, 0.42, 0.0).with_scale(Vec3::new(
                        0.2 * wide,
                        0.84,
                        0.26,
                    )),
                ));
            }
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 1.18, 0.0).with_scale(Vec3::new(0.62 * wide, 0.7, 0.36)),
            ));
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(assets.head.clone()),
                Transform::from_xyz(0.0, 1.68, 0.0).with_scale(Vec3::splat(0.3)),
            ));
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(eye.clone()),
                Transform::from_xyz(0.0, 1.7, -0.155).with_scale(Vec3::new(0.24, 0.06, 0.02)),
            ));
            let gun_len = match kind {
                EnemyKind::Marksman => 1.1,
                EnemyKind::Heavy | EnemyKind::Cannon => 0.9,
                EnemyKind::Rusher
                | EnemyKind::Swarm
                | EnemyKind::Stalker
                | EnemyKind::Bruiser
                | EnemyKind::Leaper
                | EnemyKind::Phantom
                | EnemyKind::Warden => 0.15,
                EnemyKind::Spitter => 0.7,
                EnemyKind::Drone => 0.45,
                _ => 0.55,
            };
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(assets.gun_dark.clone()),
                Transform::from_xyz(0.3 * wide, 1.2, -gun_len * 0.5)
                    .with_scale(Vec3::new(0.12, 0.13, gun_len)),
            ));
            if kind == EnemyKind::Bomber {
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(assets.fire.clone()),
                    Transform::from_xyz(0.0, 1.2, 0.26).with_scale(Vec3::new(0.5, 0.5, 0.25)),
                ));
            }
            if kind == EnemyKind::Shield {
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(accent.clone()),
                    Transform::from_xyz(0.0, 1.15, -0.45).with_scale(Vec3::new(0.9, 1.1, 0.08)),
                ));
            }
            if kind == EnemyKind::Drone {
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(accent.clone()),
                    Transform::from_xyz(0.0, 2.0, 0.0).with_scale(Vec3::new(0.7, 0.08, 0.7)),
                ));
            }
            if kind == EnemyKind::Berserker {
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(accent.clone()),
                    Transform::from_xyz(0.0, 1.35, 0.2).with_scale(Vec3::new(0.55, 0.35, 0.2)),
                ));
            }
            if kind == EnemyKind::Cannon {
                p.spawn((
                    Mesh3d(assets.sphere.clone()),
                    MeshMaterial3d(accent.clone()),
                    Transform::from_xyz(0.0, 1.45, -0.55).with_scale(Vec3::splat(0.55)),
                ));
            }
            if kind == EnemyKind::Warden {
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(accent.clone()),
                    Transform::from_xyz(0.0, 0.35, 0.0).with_scale(Vec3::new(1.1, 0.2, 1.1)),
                ));
            }
            if kind == EnemyKind::Phantom {
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(accent.clone()),
                    Transform::from_xyz(0.0, 1.2, 0.0).with_scale(Vec3::new(0.5, 0.9, 0.15)),
                ));
            }
            if kind == EnemyKind::Leaper {
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(accent.clone()),
                    Transform::from_xyz(0.0, 0.55, 0.15).with_scale(Vec3::new(0.45, 0.2, 0.55)),
                ));
            }
            if elite {
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(assets.gold.clone()),
                    Transform::from_xyz(0.0, 1.95, 0.0).with_scale(Vec3::new(0.34, 0.1, 0.34)),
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
