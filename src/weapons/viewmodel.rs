//! First-person gun mesh and muzzle flash.

use bevy::prelude::*;

use super::arsenal::Arsenal;
use super::defs::WeaponKind;
use crate::assets::GameAssets;
use crate::core::{CameraFx, GameCamera, Player, RunEntity};

#[derive(Component)]
pub struct ViewModel {
    kind: usize,
}

#[derive(Component)]
pub(super) struct MuzzleFlash;

#[derive(Component)]
pub(super) struct MuzzleLight;

const VIEW_BASE: Vec3 = Vec3::new(0.27, -0.27, -0.55);

fn viewmodel_parts(kind: WeaponKind) -> (Vec<(Vec3, Vec3, u8)>, f32) {
    match kind {
        WeaponKind::Pistol => (
            vec![
                (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.06, 0.07, 0.3), 0),
                (Vec3::new(0.0, -0.09, 0.08), Vec3::new(0.05, 0.13, 0.07), 1),
                (Vec3::new(0.0, 0.045, -0.05), Vec3::new(0.02, 0.02, 0.02), 2),
            ],
            -0.17,
        ),
        WeaponKind::Revolver => (
            vec![
                (Vec3::new(0.0, 0.02, -0.02), Vec3::new(0.07, 0.08, 0.34), 0),
                (Vec3::new(0.0, 0.06, 0.02), Vec3::new(0.1, 0.1, 0.12), 2),
                (Vec3::new(0.0, -0.1, 0.1), Vec3::new(0.05, 0.14, 0.08), 1),
                (
                    Vec3::new(0.0, 0.04, -0.22),
                    Vec3::new(0.035, 0.035, 0.22),
                    1,
                ),
            ],
            -0.3,
        ),
        WeaponKind::HandCannon => (
            vec![
                (Vec3::new(0.0, 0.02, -0.05), Vec3::new(0.09, 0.1, 0.38), 0),
                (Vec3::new(0.0, -0.1, 0.1), Vec3::new(0.06, 0.16, 0.09), 1),
                (Vec3::new(0.0, 0.08, -0.1), Vec3::new(0.04, 0.04, 0.12), 2),
            ],
            -0.28,
        ),
        WeaponKind::Smg => (
            vec![
                (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.07, 0.09, 0.4), 0),
                (Vec3::new(0.0, -0.12, 0.04), Vec3::new(0.04, 0.16, 0.06), 1),
                (Vec3::new(0.0, -0.07, 0.14), Vec3::new(0.05, 0.1, 0.06), 1),
                (Vec3::new(0.0, 0.0, -0.3), Vec3::new(0.03, 0.03, 0.2), 1),
                (Vec3::new(0.0, 0.065, 0.0), Vec3::new(0.03, 0.03, 0.25), 2),
            ],
            -0.42,
        ),
        WeaponKind::Rifle => (
            vec![
                (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.07, 0.1, 0.55), 0),
                (Vec3::new(0.0, 0.0, -0.45), Vec3::new(0.035, 0.035, 0.38), 1),
                (Vec3::new(0.0, -0.1, 0.0), Vec3::new(0.05, 0.16, 0.08), 1),
                (Vec3::new(0.0, -0.02, 0.4), Vec3::new(0.06, 0.12, 0.28), 1),
                (Vec3::new(0.0, 0.08, -0.05), Vec3::new(0.04, 0.05, 0.2), 2),
            ],
            -0.66,
        ),
        WeaponKind::Shotgun => (
            vec![
                (Vec3::new(0.0, 0.0, -0.1), Vec3::new(0.06, 0.06, 0.8), 1),
                (Vec3::new(0.0, -0.06, -0.08), Vec3::new(0.05, 0.05, 0.7), 0),
                (Vec3::new(0.0, -0.06, -0.22), Vec3::new(0.08, 0.07, 0.22), 2),
                (Vec3::new(0.0, -0.03, 0.4), Vec3::new(0.07, 0.12, 0.3), 1),
            ],
            -0.52,
        ),
        WeaponKind::SuperShotgun => (
            vec![
                (Vec3::new(0.04, 0.0, -0.1), Vec3::new(0.05, 0.05, 0.75), 1),
                (Vec3::new(-0.04, 0.0, -0.1), Vec3::new(0.05, 0.05, 0.75), 1),
                (Vec3::new(0.0, -0.05, -0.05), Vec3::new(0.12, 0.08, 0.35), 0),
                (Vec3::new(0.0, -0.02, 0.38), Vec3::new(0.08, 0.14, 0.28), 2),
            ],
            -0.5,
        ),
        WeaponKind::Plasma => (
            vec![
                (Vec3::new(0.0, 0.0, -0.05), Vec3::new(0.1, 0.12, 0.5), 0),
                (Vec3::new(0.0, 0.0, -0.45), Vec3::new(0.08, 0.08, 0.35), 2),
                (Vec3::new(0.0, -0.1, 0.05), Vec3::new(0.05, 0.14, 0.08), 1),
                (Vec3::new(0.0, 0.1, -0.1), Vec3::new(0.06, 0.05, 0.18), 2),
            ],
            -0.62,
        ),
        WeaponKind::Flamethrower => (
            vec![
                (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.12, 0.14, 0.45), 0),
                (Vec3::new(0.0, 0.02, -0.4), Vec3::new(0.09, 0.09, 0.35), 1),
                (Vec3::new(0.0, -0.12, 0.05), Vec3::new(0.08, 0.16, 0.12), 1),
                (Vec3::new(0.0, 0.12, -0.05), Vec3::new(0.1, 0.08, 0.2), 2),
            ],
            -0.58,
        ),
        WeaponKind::Sniper => (
            vec![
                (Vec3::new(0.0, 0.0, -0.1), Vec3::new(0.07, 0.1, 0.6), 0),
                (Vec3::new(0.0, 0.0, -0.7), Vec3::new(0.035, 0.035, 0.7), 1),
                (Vec3::new(0.0, 0.1, -0.1), Vec3::new(0.06, 0.06, 0.28), 2),
                (Vec3::new(0.0, -0.02, 0.4), Vec3::new(0.07, 0.14, 0.3), 1),
            ],
            -1.05,
        ),
        WeaponKind::Launcher => (
            vec![
                (Vec3::new(0.0, 0.02, -0.15), Vec3::new(0.17, 0.17, 0.85), 1),
                (Vec3::new(0.0, 0.02, -0.6), Vec3::new(0.2, 0.2, 0.1), 2),
                (Vec3::new(0.0, -0.13, 0.05), Vec3::new(0.05, 0.14, 0.07), 0),
                (Vec3::new(0.0, 0.14, -0.1), Vec3::new(0.04, 0.05, 0.2), 0),
            ],
            -0.68,
        ),
        WeaponKind::Minigun => (
            vec![
                (Vec3::new(0.0, 0.0, 0.05), Vec3::new(0.14, 0.14, 0.4), 0),
                (
                    Vec3::new(0.035, 0.035, -0.4),
                    Vec3::new(0.035, 0.035, 0.5),
                    1,
                ),
                (
                    Vec3::new(-0.035, 0.035, -0.4),
                    Vec3::new(0.035, 0.035, 0.5),
                    1,
                ),
                (
                    Vec3::new(0.035, -0.035, -0.4),
                    Vec3::new(0.035, 0.035, 0.5),
                    1,
                ),
                (
                    Vec3::new(-0.035, -0.035, -0.4),
                    Vec3::new(0.035, 0.035, 0.5),
                    1,
                ),
                (Vec3::new(0.0, 0.12, 0.05), Vec3::new(0.05, 0.08, 0.3), 2),
            ],
            -0.66,
        ),
        WeaponKind::Bfg => (
            vec![
                (Vec3::new(0.0, 0.04, -0.1), Vec3::new(0.22, 0.22, 0.7), 0),
                (Vec3::new(0.0, 0.04, -0.55), Vec3::new(0.28, 0.28, 0.2), 2),
                (Vec3::new(0.0, -0.14, 0.1), Vec3::new(0.08, 0.16, 0.12), 1),
                (Vec3::new(0.0, 0.2, -0.05), Vec3::new(0.1, 0.08, 0.25), 2),
            ],
            -0.72,
        ),
    }
}

pub(super) fn viewmodel_sync(
    mut commands: Commands,
    arsenal: Res<Arsenal>,
    assets: Res<GameAssets>,
    camera: Query<Entity, With<GameCamera>>,
    views: Query<(Entity, &ViewModel)>,
) {
    let Ok(cam) = camera.single() else {
        return;
    };
    if views.iter().any(|(_, v)| v.kind == arsenal.current) && views.iter().count() == 1 {
        return;
    }
    for (e, _) in &views {
        commands.entity(e).despawn();
    }
    let (parts, muzzle_z) = viewmodel_parts(arsenal.kind());
    let root = commands
        .spawn((
            Transform::from_translation(VIEW_BASE),
            Visibility::default(),
            ViewModel {
                kind: arsenal.current,
            },
            RunEntity,
        ))
        .with_children(|p| {
            for (offset, size, mat) in parts {
                let material = match mat {
                    0 => assets.gun_dark.clone(),
                    1 => assets.gun_mid.clone(),
                    _ => assets.gold.clone(),
                };
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(material),
                    Transform::from_translation(offset).with_scale(size),
                ));
            }
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(assets.spark.clone()),
                Transform::from_xyz(0.0, 0.0, muzzle_z - 0.05).with_scale(Vec3::splat(0.14)),
                Visibility::Hidden,
                MuzzleFlash,
            ));
            p.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.8, 0.45),
                    intensity: 0.0,
                    range: 14.0,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, 0.05, muzzle_z - 0.3),
                MuzzleLight,
            ));
        })
        .id();
    commands.entity(cam).add_child(root);
}

#[allow(clippy::type_complexity)]
pub(super) fn viewmodel_anim(
    time: Res<Time>,
    arsenal: Res<Arsenal>,
    cam_fx: Res<CameraFx>,
    player: Query<&Player>,
    mut views: Query<&mut Transform, (With<ViewModel>, Without<MuzzleFlash>, Without<MuzzleLight>)>,
    mut flashes: Query<
        (&mut Visibility, &mut Transform),
        (With<MuzzleFlash>, Without<ViewModel>, Without<MuzzleLight>),
    >,
    mut lights: Query<&mut PointLight, With<MuzzleLight>>,
) {
    let Ok(mut tf) = views.single_mut() else {
        return;
    };
    let t = time.elapsed_secs();
    let (speed, bob, sliding) = player
        .single()
        .map(|p| {
            (
                Vec3::new(p.vel.x, 0.0, p.vel.z).length(),
                p.bob,
                p.slide_t > 0.0,
            )
        })
        .unwrap_or((0.0, 0.0, false));
    let move_k = (speed / 10.0).min(1.3);
    let kind = arsenal.kind();
    let def = kind.def();
    let mut pos = VIEW_BASE;
    pos.x += (bob * 0.5).cos() * 0.012 * move_k;
    pos.y += (bob).sin().abs() * 0.015 * move_k + (t * 1.3).sin() * 0.003;
    pos.z += arsenal.kick * 0.045;
    let mut pitch = arsenal.kick * 0.045 * (1.0 + def.recoil * 0.1);
    let mut roll = 0.0;
    let mut yaw = 0.0;

    if arsenal.swap_t > 0.0 {
        let k = (arsenal.swap_t / 0.28).min(1.0);
        pos.y -= k * 0.3;
        pitch -= k * 0.5;
    }
    if arsenal.reload_left > 0.0 {
        let total = def.reload.max(0.1);
        let phase = (1.0 - arsenal.reload_left / total).clamp(0.0, 1.0);
        let dip = (phase * std::f32::consts::PI).sin();
        pos.y -= dip * 0.22;
        pitch -= dip * 0.55;
        roll += dip * 0.5;
    }
    if arsenal.finisher_t > 0.0 {
        let k = 1.0 - arsenal.finisher_t / 0.55;
        let swing = (k * std::f32::consts::PI).sin();
        pos.x -= swing * 0.45;
        pos.y += swing * 0.15;
        pos.z -= swing * 0.35;
        yaw += swing * 1.4;
        roll -= swing * 0.8;
        pitch -= swing * 0.3;
    } else if arsenal.melee_t > 0.0 {
        let k = 1.0 - arsenal.melee_t / 0.25;
        let swing = (k * std::f32::consts::PI).sin();
        pos.x -= swing * 0.3;
        pos.z -= swing * 0.25;
        yaw += swing * 0.9;
        roll -= swing * 0.5;
    }
    if sliding {
        roll += 0.25;
        pos.y -= 0.03;
    }
    tf.translation = pos;
    tf.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);

    for (mut vis, mut ftf) in &mut flashes {
        *vis = if cam_fx.muzzle > 0.4 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        ftf.rotation = Quat::from_rotation_z(t * 40.0);
        ftf.scale = Vec3::splat(0.12 + cam_fx.muzzle * 0.22);
    }
    for mut light in &mut lights {
        light.intensity = cam_fx.muzzle * 1_100_000.0;
    }
}
