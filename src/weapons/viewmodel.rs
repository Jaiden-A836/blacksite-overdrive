//! First-person gun mesh, melee hand, and muzzle flash.

use bevy::prelude::*;

use super::arsenal::Arsenal;
use super::defs::WeaponKind;
use super::melee::{MeleeKind, MeleeLoadout};
use crate::assets::GameAssets;
use crate::core::{CameraFx, GameCamera, Player, RunEntity};

#[derive(Component)]
pub struct ViewModel {
    kind: usize,
    melee: MeleeKind,
}

#[derive(Component)]
pub(super) struct MuzzleFlash;

#[derive(Component)]
pub(super) struct MuzzleLight;

#[derive(Component)]
pub(super) struct GunRoot;

#[derive(Component)]
pub(super) struct HandRoot;

const VIEW_BASE: Vec3 = Vec3::new(0.27, -0.27, -0.55);
const HAND_BASE: Vec3 = Vec3::new(0.22, -0.32, -0.42);

fn viewmodel_parts(kind: WeaponKind) -> (Vec<(Vec3, Vec3, u8)>, f32) {
    match kind {
        WeaponKind::Pistol => (
            vec![
                (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.06, 0.07, 0.3), 0),
                (Vec3::new(0.0, 0.02, -0.08), Vec3::new(0.045, 0.04, 0.16), 1),
                (Vec3::new(0.0, -0.09, 0.08), Vec3::new(0.05, 0.13, 0.07), 1),
                (Vec3::new(0.0, 0.045, -0.05), Vec3::new(0.02, 0.02, 0.02), 2),
                (Vec3::new(0.035, 0.0, 0.02), Vec3::new(0.015, 0.03, 0.08), 0),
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

fn hand_parts(kind: MeleeKind) -> Vec<(Vec3, Vec3, u8)> {
    match kind {
        MeleeKind::Fist => vec![
            (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.1, 0.12, 0.14), 3),
            (Vec3::new(0.0, 0.02, -0.1), Vec3::new(0.08, 0.08, 0.1), 3),
            (Vec3::new(0.0, -0.08, 0.04), Vec3::new(0.07, 0.1, 0.07), 1),
        ],
        MeleeKind::Knuckles => vec![
            (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.11, 0.12, 0.14), 3),
            (Vec3::new(0.0, 0.04, -0.1), Vec3::new(0.12, 0.06, 0.08), 0),
            (Vec3::new(0.04, 0.05, -0.14), Vec3::new(0.03, 0.03, 0.05), 2),
            (
                Vec3::new(-0.04, 0.05, -0.14),
                Vec3::new(0.03, 0.03, 0.05),
                2,
            ),
            (Vec3::new(0.0, -0.08, 0.04), Vec3::new(0.07, 0.1, 0.07), 1),
        ],
        MeleeKind::Knife => vec![
            (Vec3::new(0.0, 0.0, 0.05), Vec3::new(0.08, 0.1, 0.1), 3),
            (Vec3::new(0.0, 0.01, -0.08), Vec3::new(0.03, 0.02, 0.12), 0),
            (Vec3::new(0.0, 0.01, -0.28), Vec3::new(0.02, 0.01, 0.28), 1),
            (
                Vec3::new(0.0, 0.03, -0.42),
                Vec3::new(0.015, 0.008, 0.08),
                2,
            ),
        ],
        MeleeKind::Shock => vec![
            (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.12, 0.14, 0.16), 0),
            (Vec3::new(0.0, 0.04, -0.12), Vec3::new(0.1, 0.1, 0.12), 1),
            (Vec3::new(0.0, 0.06, -0.2), Vec3::new(0.06, 0.06, 0.08), 2),
            (Vec3::new(0.0, -0.1, 0.02), Vec3::new(0.08, 0.12, 0.08), 1),
        ],
    }
}

fn mat_for(assets: &GameAssets, id: u8) -> Handle<StandardMaterial> {
    match id {
        0 => assets.gun_dark.clone(),
        1 => assets.gun_mid.clone(),
        2 => assets.gold.clone(),
        _ => assets.head.clone(),
    }
}

pub(super) fn viewmodel_sync(
    mut commands: Commands,
    arsenal: Res<Arsenal>,
    melee: Res<MeleeLoadout>,
    assets: Res<GameAssets>,
    camera: Query<Entity, With<GameCamera>>,
    views: Query<(Entity, &ViewModel)>,
) {
    let Ok(cam) = camera.single() else {
        return;
    };
    let want_kind = arsenal.current;
    let want_melee = melee.current;
    if views
        .iter()
        .any(|(_, v)| v.kind == want_kind && v.melee == want_melee)
        && views.iter().count() == 1
    {
        return;
    }
    for (e, _) in &views {
        commands.entity(e).despawn();
    }
    let (parts, muzzle_z) = viewmodel_parts(arsenal.kind());
    let hands = hand_parts(want_melee);
    let root = commands
        .spawn((
            Transform::from_translation(VIEW_BASE),
            Visibility::default(),
            ViewModel {
                kind: want_kind,
                melee: want_melee,
            },
            RunEntity,
        ))
        .with_children(|p| {
            p.spawn((Transform::default(), Visibility::default(), GunRoot))
                .with_children(|gun| {
                    for (offset, size, mat) in parts {
                        gun.spawn((
                            Mesh3d(assets.cube.clone()),
                            MeshMaterial3d(mat_for(&assets, mat)),
                            Transform::from_translation(offset).with_scale(size),
                        ));
                    }
                    gun.spawn((
                        Mesh3d(assets.cube.clone()),
                        MeshMaterial3d(assets.spark.clone()),
                        Transform::from_xyz(0.0, 0.0, muzzle_z - 0.05)
                            .with_scale(Vec3::splat(0.14)),
                        Visibility::Hidden,
                        MuzzleFlash,
                    ));
                    gun.spawn((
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
                });
            p.spawn((
                Transform::from_translation(HAND_BASE - VIEW_BASE),
                Visibility::Hidden,
                HandRoot,
            ))
            .with_children(|hand| {
                for (offset, size, mat) in hands {
                    hand.spawn((
                        Mesh3d(assets.cube.clone()),
                        MeshMaterial3d(mat_for(&assets, mat)),
                        Transform::from_translation(offset).with_scale(size),
                    ));
                }
            });
        })
        .id();
    commands.entity(cam).add_child(root);
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn viewmodel_anim(
    time: Res<Time>,
    arsenal: Res<Arsenal>,
    melee: Res<MeleeLoadout>,
    cam_fx: Res<CameraFx>,
    player: Query<&Player>,
    mut views: Query<&mut Transform, (With<ViewModel>, Without<GunRoot>, Without<HandRoot>)>,
    mut guns: Query<
        (&mut Transform, &mut Visibility),
        (With<GunRoot>, Without<ViewModel>, Without<HandRoot>),
    >,
    mut hands: Query<
        (&mut Transform, &mut Visibility),
        (With<HandRoot>, Without<ViewModel>, Without<GunRoot>),
    >,
    mut flashes: Query<
        (&mut Visibility, &mut Transform),
        (
            With<MuzzleFlash>,
            Without<ViewModel>,
            Without<MuzzleLight>,
            Without<GunRoot>,
            Without<HandRoot>,
        ),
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
    let arm = melee.current;
    let punching = arsenal.melee_t > 0.0 || arsenal.finisher_t > 0.0;
    let mut pos = VIEW_BASE;
    pos.x += (bob * 0.5).cos() * 0.014 * move_k;
    pos.y += bob.sin().abs() * 0.018 * move_k + (t * 1.3).sin() * 0.004;
    pos.z += arsenal.kick * 0.05;
    let mut pitch = arsenal.kick * 0.05 * (1.0 + def.recoil * 0.1);
    let mut roll = 0.0;
    let mut yaw = 0.0;

    if arsenal.swap_t > 0.0 {
        let k = (arsenal.swap_t / 0.28).min(1.0);
        pos.y -= k * 0.32;
        pitch -= k * 0.55;
        yaw += k * 0.15;
    }
    if arsenal.reload_left > 0.0 {
        let total = def.reload.max(0.1);
        let phase = (1.0 - arsenal.reload_left / total).clamp(0.0, 1.0);
        let dip = (phase * std::f32::consts::PI).sin();
        pos.y -= dip * 0.24;
        pitch -= dip * 0.6;
        roll += dip * 0.55;
        yaw -= dip * 0.12;
    }
    if sliding {
        roll += 0.28;
        pos.y -= 0.04;
    }
    tf.translation = pos;
    tf.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);

    for (mut gtf, mut gvis) in &mut guns {
        *gvis = if punching {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        gtf.rotation = Quat::IDENTITY;
        gtf.translation = Vec3::ZERO;
    }

    for (mut htf, mut hvis) in &mut hands {
        *hvis = if punching {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let mut hpos = HAND_BASE - VIEW_BASE;
        let mut hp = 0.0;
        let mut hy = 0.0;
        let mut hr = 0.0;
        if arsenal.finisher_t > 0.0 {
            let k = 1.0 - arsenal.finisher_t / 0.55;
            let swing = (k * std::f32::consts::PI).sin();
            hpos.x -= swing * 0.55;
            hpos.y += swing * 0.22;
            hpos.z -= swing * 0.55;
            hy += swing * 1.6;
            hr -= swing * 1.1;
            hp -= swing * 0.45;
        } else if arsenal.melee_t > 0.0 {
            let total = arm.anim_t().max(0.05);
            let k = (1.0 - arsenal.melee_t / total).clamp(0.0, 1.0);
            let swing = (k * std::f32::consts::PI).sin();
            match arm {
                MeleeKind::Fist | MeleeKind::Knuckles => {
                    hpos.z -= swing * 0.55;
                    hpos.y += swing * 0.08;
                    hpos.x -= swing * 0.12;
                    hp -= swing * 0.7;
                    hr += swing * 0.35;
                }
                MeleeKind::Knife => {
                    hpos.x -= swing * 0.4;
                    hpos.z -= swing * 0.35;
                    hy += swing * 1.2;
                    hr -= swing * 0.6;
                    hp -= swing * 0.25;
                }
                MeleeKind::Shock => {
                    hpos.z -= swing * 0.5;
                    hpos.y += (k * std::f32::consts::TAU).sin() * 0.06;
                    hp -= swing * 0.55;
                    hr += swing * 0.5;
                }
            }
        }
        htf.translation = hpos;
        htf.rotation = Quat::from_euler(EulerRot::YXZ, hy, hp, hr);
    }

    for (mut vis, mut ftf) in &mut flashes {
        *vis = if cam_fx.muzzle > 0.4 && !punching {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        ftf.rotation = Quat::from_rotation_z(t * 40.0);
        ftf.scale = Vec3::splat(0.12 + cam_fx.muzzle * 0.22);
    }
    for mut light in &mut lights {
        light.intensity = if punching {
            0.0
        } else {
            cam_fx.muzzle * 1_100_000.0
        };
    }
}
