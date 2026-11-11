//! First-person billboard guns, left-hand fist, floating chainsaw, and muzzle flash.
//!
//! Sprites carry Doom 2 foreshortening (grip near, tip away). Quads stay nearly
//! upright so barrels read as pointing straight into the world.

use bevy::prelude::*;

use super::arsenal::Arsenal;
use super::melee::MeleeState;
use crate::assets::GameAssets;
use crate::core::{CameraFx, GameCamera, Player, RunEntity};
use crate::item_sprites::{ItemIcon, ItemSprites};

#[derive(Component)]
pub struct ViewModel {
    kind: usize,
}

#[derive(Component)]
pub(super) struct MuzzleFlash;

#[derive(Component)]
pub(super) struct MuzzleLight;

#[derive(Component)]
pub(super) struct GunRoot;

/// Left-hand 2D fist billboard (punch / charge / blast).
#[derive(Component)]
pub(super) struct FistRoot;

/// Floating chainsaw billboard (no hand) — left side while sawing.
#[derive(Component)]
pub(super) struct SawRoot;

/// Lower / more centered like classic Doom FP framing (slightly closer = larger on screen).
const VIEW_BASE: Vec3 = Vec3::new(0.24, -0.30, -0.42);
/// Camera-local left fist rest pose.
const FIST_BASE: Vec3 = Vec3::new(-0.30, -0.28, -0.36);
/// Floating chainsaw rest pose (left).
const SAW_BASE: Vec3 = Vec3::new(-0.34, -0.26, -0.40);
/// Camera-local muzzle for tracers / rockets (matches painted barrel tip).
pub(super) fn gun_muzzle_local(kind: crate::weapons::WeaponKind) -> Vec3 {
    let tip = crate::item_sprites::gun_barrel_offset(kind);
    VIEW_BASE + gun_pose(0.0, 0.0, 0.0) * tip
}

/// Nearly upright billboard — depth comes from the painted foreshortening, not a side angle.
fn gun_pose(kick_yaw: f32, kick_pitch: f32, kick_roll: f32) -> Quat {
    Quat::from_euler(
        EulerRot::YXZ,
        0.06 + kick_yaw,
        -0.16 + kick_pitch,
        -0.03 + kick_roll,
    )
}

fn fist_pose(yaw: f32, pitch: f32, roll: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, -0.10 + yaw, -0.14 + pitch, 0.06 + roll)
}

fn saw_pose(yaw: f32, pitch: f32, roll: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, -0.08 + yaw, -0.12 + pitch, 0.04 + roll)
}

fn spawn_sprite(
    parent: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    mat: Handle<StandardMaterial>,
    size: Vec2,
    flip_x: bool,
) {
    let sx = if flip_x { -size.x } else { size.x };
    parent.spawn((
        Mesh3d(assets.quad.clone()),
        MeshMaterial3d(mat),
        Transform::from_scale(Vec3::new(sx, size.y, 1.0)),
    ));
}

pub(super) fn viewmodel_sync(
    mut commands: Commands,
    arsenal: Res<Arsenal>,
    assets: Res<GameAssets>,
    sprites: Res<ItemSprites>,
    camera: Query<Entity, With<GameCamera>>,
    views: Query<(Entity, &ViewModel)>,
) {
    let Ok(cam) = camera.single() else {
        return;
    };
    let want_kind = arsenal.current;
    if views.iter().any(|(_, v)| v.kind == want_kind) && views.iter().count() == 1 {
        return;
    }
    for (e, _) in &views {
        commands.entity(e).despawn();
    }
    let kind = arsenal.kind();
    let gun_size = sprites.gun_view_size(kind);
    let muzzle = crate::item_sprites::gun_barrel_offset(kind);
    let root = commands
        .spawn((
            Transform::from_translation(VIEW_BASE),
            Visibility::default(),
            ViewModel { kind: want_kind },
            RunEntity,
        ))
        .with_children(|p| {
            p.spawn((Transform::default(), Visibility::default(), GunRoot))
                .with_children(|gun| {
                    // Pose lives on the root so kick animation can multiply it.
                    spawn_sprite(gun, &assets, sprites.gun_mat(kind), gun_size, false);
                    gun.spawn((
                        Mesh3d(assets.cube.clone()),
                        MeshMaterial3d(assets.spark.clone()),
                        Transform::from_translation(muzzle).with_scale(Vec3::splat(0.1)),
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
                        Transform::from_translation(muzzle + Vec3::new(0.04, -0.02, -0.02)),
                        MuzzleLight,
                    ));
                });
            p.spawn((
                Transform::from_translation(FIST_BASE - VIEW_BASE),
                Visibility::Hidden,
                FistRoot,
            ))
            .with_children(|hand| {
                spawn_sprite(
                    hand,
                    &assets,
                    sprites.fist_view_mat(),
                    ItemIcon::Fist.view_size(),
                    false,
                );
            });
            p.spawn((
                Transform::from_translation(SAW_BASE - VIEW_BASE),
                Visibility::Hidden,
                SawRoot,
            ))
            .with_children(|saw| {
                spawn_sprite(
                    saw,
                    &assets,
                    sprites.saw_view_mat(),
                    ItemIcon::Chainsaw.view_size(),
                    false,
                );
            });
        })
        .id();
    commands.entity(cam).add_child(root);
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn viewmodel_anim(
    time: Res<Time>,
    arsenal: Res<Arsenal>,
    melee: Res<MeleeState>,
    saw: Res<super::Chainsaw>,
    cam_fx: Res<CameraFx>,
    player: Query<&Player>,
    mut views: Query<
        &mut Transform,
        (
            With<ViewModel>,
            Without<GunRoot>,
            Without<FistRoot>,
            Without<SawRoot>,
        ),
    >,
    mut guns: Query<
        (&mut Transform, &mut Visibility),
        (
            With<GunRoot>,
            Without<ViewModel>,
            Without<FistRoot>,
            Without<SawRoot>,
        ),
    >,
    mut fists: Query<
        (&mut Transform, &mut Visibility),
        (
            With<FistRoot>,
            Without<ViewModel>,
            Without<GunRoot>,
            Without<SawRoot>,
        ),
    >,
    mut saws: Query<
        (&mut Transform, &mut Visibility),
        (
            With<SawRoot>,
            Without<ViewModel>,
            Without<GunRoot>,
            Without<FistRoot>,
        ),
    >,
    mut flashes: Query<
        (&mut Visibility, &mut Transform),
        (
            With<MuzzleFlash>,
            Without<ViewModel>,
            Without<MuzzleLight>,
            Without<GunRoot>,
            Without<FistRoot>,
            Without<SawRoot>,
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
    let sawing = saw.sawing || saw.anim_t > 0.0;
    let charging = melee.holding && arsenal.finisher_t <= 0.0 && !sawing;
    let punching = arsenal.melee_t > 0.0 || arsenal.finisher_t > 0.0 || charging;
    let busy = punching || sawing;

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
    if sliding {
        roll += 0.28;
        pos.y -= 0.04;
    }
    tf.translation = pos;
    tf.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);

    for (mut gtf, mut gvis) in &mut guns {
        let vis = if busy {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if *gvis != vis {
            *gvis = vis;
        }
        let kick = arsenal.kick * 0.08;
        gtf.translation = Vec3::new(kick * 0.04, kick * 0.02, kick * 0.06);
        gtf.rotation = gun_pose(-kick * 0.08, kick * 0.12, kick * 0.06);
    }

    for (mut htf, mut hvis) in &mut fists {
        let show = punching && !sawing;
        *hvis = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let mut hpos = FIST_BASE - VIEW_BASE;
        let mut hp = 0.0;
        let mut hy = 0.0;
        let mut hr = 0.0;
        let mut scale = 1.0;

        if arsenal.finisher_t > 0.0 {
            let k = 1.0 - arsenal.finisher_t / 0.55;
            let swing = (k * std::f32::consts::PI).sin();
            hpos.x -= swing * 0.18;
            hpos.y += swing * 0.22;
            hpos.z -= swing * 0.62;
            hy -= swing * 0.35;
            hr += swing * 1.1;
            hp -= swing * 0.55;
            scale = 1.0 + swing * 0.35;
        } else if charging {
            let charge = melee.charge_ratio();
            let ready = charge >= 1.0;
            let tremble = (t * if ready { 28.0 } else { 18.0 }).sin() * (0.01 + charge * 0.025);
            hpos.x -= 0.04 + charge * 0.08 + tremble;
            hpos.y += 0.06 + charge * 0.14 + tremble * 0.4;
            hpos.z += 0.08 - charge * 0.05;
            hp -= 0.25 + charge * 0.55;
            hr += 0.2 + charge * 0.55 + tremble * 2.0;
            hy -= charge * 0.2;
            scale = 1.0
                + charge * 0.45
                + if ready {
                    (t * 10.0).sin().abs() * 0.08
                } else {
                    0.0
                };
        } else if arsenal.melee_t > 0.0 {
            let heavy = melee.anim_heavy;
            let total: f32 = if heavy { 0.55 } else { 0.2 };
            let k = (1.0 - arsenal.melee_t / total.max(0.05)).clamp(0.0, 1.0);
            if heavy {
                let shove = (k * std::f32::consts::PI).sin();
                let bloom = if k < 0.45 {
                    (k / 0.45).sin()
                } else {
                    ((1.0 - k) / 0.55).clamp(0.0, 1.0)
                };
                hpos.z -= shove * 0.85;
                hpos.y += shove * 0.1 - bloom * 0.04;
                hpos.x -= shove * 0.06;
                hp -= shove * 0.35;
                hr += shove * 0.25;
                scale = 1.0 + bloom * 1.15 + shove * 0.2;
            } else {
                let swing = (k * std::f32::consts::PI).sin();
                hpos.z -= swing * 0.52;
                hpos.y += swing * 0.08;
                hpos.x -= swing * 0.05;
                hp -= swing * 0.55;
                hr += swing * 0.35;
                scale = 1.0 + swing * 0.22;
            }
        }

        htf.translation = hpos;
        htf.rotation = fist_pose(hy, hp, hr);
        htf.scale = Vec3::splat(scale);
    }

    for (mut stf, mut svis) in &mut saws {
        *svis = if sawing {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let mut spos = SAW_BASE - VIEW_BASE;
        let buzz = (t * 42.0).sin();
        let spin = (t * 18.0).sin();
        let striking = saw.anim_t > 0.2 && saw.attack_cd > ATTACK_VIS;
        spos.z -= 0.18 + buzz.abs() * 0.05 + if striking { 0.22 } else { 0.0 };
        spos.y += 0.02 + buzz * 0.015;
        spos.x += spin * 0.012 - if striking { 0.06 } else { 0.0 };
        let sp = -0.06 + buzz * 0.04;
        let sy = 0.06 + spin * 0.04;
        let sr = buzz * 0.12;
        stf.translation = spos;
        stf.rotation = saw_pose(sy, sp, sr);
        stf.scale = Vec3::new(1.0 + buzz.abs() * 0.04, 1.0, 1.0);
    }

    for (mut vis, mut ftf) in &mut flashes {
        let show = if cam_fx.muzzle > 0.4 && !busy {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != show {
            *vis = show;
        }
        if show != Visibility::Hidden {
            ftf.rotation = Quat::from_rotation_z(t * 40.0);
            ftf.scale = Vec3::splat(0.12 + cam_fx.muzzle * 0.22);
        }
    }
    for mut light in &mut lights {
        let intensity = if busy {
            0.0
        } else {
            cam_fx.muzzle * 1_100_000.0
        };
        if (light.intensity - intensity).abs() > 2_000.0 {
            light.intensity = intensity;
        }
    }
}

const ATTACK_VIS: f32 = 0.15;
