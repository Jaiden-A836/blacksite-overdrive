//! Low-poly enemy body assembly (composed mesh parts per archetype).

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::core::EnemyKind;

/// Shared materials used while building a silhouette.
pub struct ModelMats {
    pub body: Handle<StandardMaterial>,
    pub dark: Handle<StandardMaterial>,
    pub eye: Handle<StandardMaterial>,
    pub accent: Handle<StandardMaterial>,
    pub head: Handle<StandardMaterial>,
    pub gun: Handle<StandardMaterial>,
    pub fire: Handle<StandardMaterial>,
}

fn part(
    p: &mut ChildSpawnerCommands,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    tf: Transform,
) {
    p.spawn((Mesh3d(mesh), MeshMaterial3d(mat), tf));
}

fn limbs(
    p: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    mats: &ModelMats,
    wide: f32,
    squat: f32,
) {
    for x in [-0.14, 0.14] {
        part(
            p,
            assets.cube.clone(),
            mats.dark.clone(),
            Transform::from_xyz(x * wide, 0.38 * squat, 0.02).with_scale(Vec3::new(
                0.18 * wide,
                0.76 * squat,
                0.22,
            )),
        );
    }
    // Boots / claws.
    for x in [-0.14, 0.14] {
        part(
            p,
            assets.cube.clone(),
            mats.dark.clone(),
            Transform::from_xyz(x * wide, 0.08, -0.06).with_scale(Vec3::new(
                0.22 * wide,
                0.12,
                0.34,
            )),
        );
    }
}

fn torso(
    p: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    mats: &ModelMats,
    wide: f32,
    tall: f32,
    thick: f32,
) {
    part(
        p,
        assets.cube.clone(),
        mats.body.clone(),
        Transform::from_xyz(0.0, 1.05 * tall, 0.0).with_scale(Vec3::new(
            0.58 * wide,
            0.72 * tall,
            0.34 * thick,
        )),
    );
    // Shoulder plates.
    for x in [-0.34, 0.34] {
        part(
            p,
            assets.cube.clone(),
            mats.dark.clone(),
            Transform::from_xyz(x * wide, 1.32 * tall, 0.0).with_scale(Vec3::new(
                0.22 * wide,
                0.18,
                0.28 * thick,
            )),
        );
    }
}

fn head_block(
    p: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    mats: &ModelMats,
    y: f32,
    scale: f32,
) {
    part(
        p,
        assets.cube.clone(),
        mats.head.clone(),
        Transform::from_xyz(0.0, y, 0.02).with_scale(Vec3::splat(0.28 * scale)),
    );
    // Visor / glowing eyes.
    part(
        p,
        assets.cube.clone(),
        mats.eye.clone(),
        Transform::from_xyz(0.0, y + 0.02, -0.15 * scale).with_scale(Vec3::new(
            0.22 * scale,
            0.05 * scale,
            0.03,
        )),
    );
}

fn weapon(
    p: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    mats: &ModelMats,
    wide: f32,
    gun_len: f32,
    y: f32,
) {
    if gun_len < 0.2 {
        return;
    }
    part(
        p,
        assets.cube.clone(),
        mats.gun.clone(),
        Transform::from_xyz(0.32 * wide, y, -gun_len * 0.45)
            .with_scale(Vec3::new(0.11, 0.12, gun_len)),
    );
}

/// Build a distinctive low-poly silhouette for `kind` under the given parent.
pub fn assemble(
    p: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    mats: &ModelMats,
    kind: EnemyKind,
) {
    let (wide, tall, thick, gun_len) = match kind {
        EnemyKind::Heavy | EnemyKind::Bruiser | EnemyKind::Shield | EnemyKind::Cannon => {
            (1.45, 1.15, 1.25, 0.85)
        }
        EnemyKind::Warden => (1.7, 1.25, 1.35, 0.2),
        EnemyKind::Swarm => (0.7, 0.75, 0.85, 0.15),
        EnemyKind::Rusher | EnemyKind::Leaper => (0.9, 0.92, 0.9, 0.2),
        EnemyKind::Marksman => (0.95, 1.1, 0.9, 1.15),
        EnemyKind::Drone | EnemyKind::Phantom => (1.0, 0.85, 0.7, 0.4),
        EnemyKind::Spitter => (1.1, 0.95, 1.2, 0.65),
        EnemyKind::Bomber => (1.05, 0.9, 1.15, 0.2),
        EnemyKind::Berserker => (1.2, 1.05, 1.1, 0.2),
        EnemyKind::Stalker => (0.85, 1.15, 0.75, 0.25),
        _ => (1.0, 1.0, 1.0, 0.55),
    };

    match kind {
        EnemyKind::Drone => assemble_drone(p, assets, mats),
        EnemyKind::Phantom => assemble_phantom(p, assets, mats),
        EnemyKind::Warden => assemble_warden(p, assets, mats),
        EnemyKind::Swarm => assemble_swarm(p, assets, mats),
        EnemyKind::Spitter => assemble_spitter(p, assets, mats, wide, tall, thick),
        EnemyKind::Bomber => assemble_bomber(p, assets, mats, wide, tall, thick),
        EnemyKind::Cannon => assemble_cannon(p, assets, mats, wide, tall, thick),
        EnemyKind::Shield => assemble_shield(p, assets, mats, wide, tall, thick),
        EnemyKind::Leaper => assemble_leaper(p, assets, mats, wide, tall),
        EnemyKind::Berserker => assemble_berserker(p, assets, mats, wide, tall, thick),
        _ => {
            limbs(p, assets, mats, wide, tall);
            torso(p, assets, mats, wide, tall, thick);
            head_block(p, assets, mats, 1.55 * tall, 1.0);
            weapon(p, assets, mats, wide, gun_len, 1.15 * tall);
            if matches!(kind, EnemyKind::Heavy | EnemyKind::Bruiser) {
                part(
                    p,
                    assets.cube.clone(),
                    mats.accent.clone(),
                    Transform::from_xyz(0.0, 1.15 * tall, -0.2).with_scale(Vec3::new(
                        0.45 * wide,
                        0.35,
                        0.12,
                    )),
                );
            }
            if kind == EnemyKind::Stalker {
                part(
                    p,
                    assets.cube.clone(),
                    mats.accent.clone(),
                    Transform::from_xyz(0.0, 1.7 * tall, 0.05)
                        .with_scale(Vec3::new(0.12, 0.35, 0.12)),
                );
            }
        }
    }
}

fn assemble_drone(p: &mut ChildSpawnerCommands, assets: &GameAssets, mats: &ModelMats) {
    part(
        p,
        assets.sphere.clone(),
        mats.body.clone(),
        Transform::from_xyz(0.0, 1.2, 0.0).with_scale(Vec3::splat(0.7)),
    );
    part(
        p,
        assets.cube.clone(),
        mats.eye.clone(),
        Transform::from_xyz(0.0, 1.2, -0.32).with_scale(Vec3::new(0.35, 0.12, 0.08)),
    );
    for a in [0.0_f32, 2.094, 4.189] {
        part(
            p,
            assets.cube.clone(),
            mats.accent.clone(),
            Transform::from_xyz(a.cos() * 0.55, 1.35, a.sin() * 0.55)
                .with_scale(Vec3::new(0.55, 0.06, 0.12)),
        );
    }
}

fn assemble_phantom(p: &mut ChildSpawnerCommands, assets: &GameAssets, mats: &ModelMats) {
    part(
        p,
        assets.cube.clone(),
        mats.body.clone(),
        Transform::from_xyz(0.0, 1.1, 0.0).with_scale(Vec3::new(0.35, 1.4, 0.22)),
    );
    head_block(p, assets, mats, 1.85, 0.9);
    part(
        p,
        assets.cube.clone(),
        mats.accent.clone(),
        Transform::from_xyz(0.0, 1.1, 0.0).with_scale(Vec3::new(0.55, 0.9, 0.08)),
    );
    for x in [-0.4, 0.4] {
        part(
            p,
            assets.cube.clone(),
            mats.dark.clone(),
            Transform::from_xyz(x, 1.3, 0.0)
                .with_rotation(Quat::from_rotation_z(x.signum() * 0.4))
                .with_scale(Vec3::new(0.12, 0.9, 0.08)),
        );
    }
}

fn assemble_warden(p: &mut ChildSpawnerCommands, assets: &GameAssets, mats: &ModelMats) {
    limbs(p, assets, mats, 1.6, 1.1);
    torso(p, assets, mats, 1.65, 1.2, 1.4);
    head_block(p, assets, mats, 1.95, 1.25);
    part(
        p,
        assets.cube.clone(),
        mats.accent.clone(),
        Transform::from_xyz(0.0, 0.35, 0.0).with_scale(Vec3::new(1.2, 0.22, 1.2)),
    );
    part(
        p,
        assets.cube.clone(),
        mats.accent.clone(),
        Transform::from_xyz(0.0, 1.45, -0.28).with_scale(Vec3::new(0.7, 0.55, 0.15)),
    );
}

fn assemble_swarm(p: &mut ChildSpawnerCommands, assets: &GameAssets, mats: &ModelMats) {
    part(
        p,
        assets.cube.clone(),
        mats.body.clone(),
        Transform::from_xyz(0.0, 0.55, 0.0).with_scale(Vec3::new(0.45, 0.55, 0.4)),
    );
    head_block(p, assets, mats, 0.95, 0.75);
    for x in [-0.22, 0.22] {
        part(
            p,
            assets.cube.clone(),
            mats.dark.clone(),
            Transform::from_xyz(x, 0.25, 0.05).with_scale(Vec3::new(0.14, 0.35, 0.18)),
        );
    }
}

fn assemble_spitter(
    p: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    mats: &ModelMats,
    wide: f32,
    tall: f32,
    thick: f32,
) {
    limbs(p, assets, mats, wide, 0.85);
    torso(p, assets, mats, wide, tall, thick);
    head_block(p, assets, mats, 1.45 * tall, 1.1);
    part(
        p,
        assets.sphere.clone(),
        mats.accent.clone(),
        Transform::from_xyz(0.0, 1.15 * tall, -0.35).with_scale(Vec3::new(0.45, 0.35, 0.4)),
    );
    weapon(p, assets, mats, wide, 0.7, 1.1 * tall);
}

fn assemble_bomber(
    p: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    mats: &ModelMats,
    wide: f32,
    tall: f32,
    thick: f32,
) {
    limbs(p, assets, mats, wide, 0.9);
    torso(p, assets, mats, wide, tall, thick);
    head_block(p, assets, mats, 1.45 * tall, 0.95);
    part(
        p,
        assets.cube.clone(),
        mats.fire.clone(),
        Transform::from_xyz(0.0, 1.1 * tall, 0.28).with_scale(Vec3::new(0.55, 0.55, 0.3)),
    );
}

fn assemble_cannon(
    p: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    mats: &ModelMats,
    wide: f32,
    tall: f32,
    thick: f32,
) {
    limbs(p, assets, mats, wide, tall);
    torso(p, assets, mats, wide, tall, thick);
    head_block(p, assets, mats, 1.6 * tall, 1.05);
    part(
        p,
        assets.sphere.clone(),
        mats.accent.clone(),
        Transform::from_xyz(0.0, 1.35 * tall, -0.5).with_scale(Vec3::splat(0.55)),
    );
    part(
        p,
        assets.cylinder.clone(),
        mats.gun.clone(),
        Transform::from_xyz(0.0, 1.35 * tall, -0.95)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(0.35, 0.7, 0.35)),
    );
}

fn assemble_shield(
    p: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    mats: &ModelMats,
    wide: f32,
    tall: f32,
    thick: f32,
) {
    limbs(p, assets, mats, wide, tall);
    torso(p, assets, mats, wide, tall, thick);
    head_block(p, assets, mats, 1.55 * tall, 1.0);
    part(
        p,
        assets.cube.clone(),
        mats.accent.clone(),
        Transform::from_xyz(0.0, 1.1 * tall, -0.48).with_scale(Vec3::new(0.95 * wide, 1.15, 0.08)),
    );
}

fn assemble_leaper(
    p: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    mats: &ModelMats,
    wide: f32,
    tall: f32,
) {
    // Long digitigrade legs.
    for x in [-0.16, 0.16] {
        part(
            p,
            assets.cube.clone(),
            mats.dark.clone(),
            Transform::from_xyz(x * wide, 0.55, 0.1)
                .with_rotation(Quat::from_rotation_x(-0.35))
                .with_scale(Vec3::new(0.16, 0.95, 0.2)),
        );
        part(
            p,
            assets.cube.clone(),
            mats.dark.clone(),
            Transform::from_xyz(x * wide, 0.12, -0.15).with_scale(Vec3::new(0.18, 0.14, 0.4)),
        );
    }
    torso(p, assets, mats, wide, tall, 0.9);
    head_block(p, assets, mats, 1.5 * tall, 0.95);
    part(
        p,
        assets.cube.clone(),
        mats.accent.clone(),
        Transform::from_xyz(0.0, 0.7, 0.2).with_scale(Vec3::new(0.4, 0.18, 0.5)),
    );
}

fn assemble_berserker(
    p: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    mats: &ModelMats,
    wide: f32,
    tall: f32,
    thick: f32,
) {
    limbs(p, assets, mats, wide, tall);
    torso(p, assets, mats, wide, tall, thick);
    head_block(p, assets, mats, 1.55 * tall, 1.1);
    part(
        p,
        assets.cube.clone(),
        mats.accent.clone(),
        Transform::from_xyz(0.0, 1.25 * tall, 0.22).with_scale(Vec3::new(0.6, 0.4, 0.22)),
    );
    for x in [-0.55, 0.55] {
        part(
            p,
            assets.cube.clone(),
            mats.gun.clone(),
            Transform::from_xyz(x * wide, 1.15 * tall, -0.15)
                .with_scale(Vec3::new(0.18, 0.18, 0.55)),
        );
    }
}
