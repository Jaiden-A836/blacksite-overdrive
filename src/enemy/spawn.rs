//! Enemy entity construction from Doom-style billboard sprites.

use bevy::prelude::*;
use rand::Rng;

use super::model::{assemble, billboard_size};
use super::spec::{roll_variant, spec, tint_color};
use super::sprite::EnemySprites;
use super::{Enemy, Model};
use crate::assets::GameAssets;
use crate::core::{EnemyKind, LevelEntity};

#[allow(clippy::too_many_arguments)]
pub fn spawn_enemy(
    commands: &mut Commands,
    assets: &GameAssets,
    sprites: &EnemySprites,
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
    let elite_k = if elite { 1.18 } else { 1.0 };
    let scale = s.scale * elite_k * variant.size;
    // Mostly preserve sprite palettes; light archetype wash + mild variant tint.
    let color = if elite {
        Color::srgb(1.0, 0.88, 0.45)
    } else {
        let b = s.color.to_srgba();
        tint_color(
            Color::srgb(
                (0.78 + b.red * 0.22).min(1.0),
                (0.78 + b.green * 0.22).min(1.0),
                (0.78 + b.blue * 0.22).min(1.0),
            ),
            variant.tint,
        )
    };
    let tex = materials
        .get(&sprites.mat(kind))
        .and_then(|m| m.base_color_texture.clone());
    let mat = materials.add(StandardMaterial {
        base_color: color,
        base_color_texture: tex,
        alpha_mode: AlphaMode::Mask(0.35),
        unlit: true,
        cull_mode: None,
        reflectance: 0.0,
        perceptual_roughness: 1.0,
        emissive: if elite {
            LinearRgba::rgb(0.45, 0.3, 0.05)
        } else {
            LinearRgba::BLACK
        },
        ..default()
    });
    let hp = s.hp * hp_scale * variant.hp * if elite { 2.4 } else { 1.0 };
    let size = billboard_size(kind);

    let model = commands
        .spawn((
            Transform::from_scale(Vec3::splat(scale)),
            Visibility::default(),
            Model,
        ))
        .with_children(|p| {
            assemble(p, assets, size, mat.clone(), elite, sprites.elite_mat());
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
                hover: matches!(kind, EnemyKind::Drone | EnemyKind::Virt | EnemyKind::Flayer),
                crawl: kind == EnemyKind::Crawler,
            },
            LevelEntity,
        ))
        .add_child(model);
}
