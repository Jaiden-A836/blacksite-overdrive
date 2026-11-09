//! Doom-style billboard enemy assemblies (pixel sprites on upright quads).

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::core::EnemyKind;

/// World-space billboard size for a kind (width, height).
pub fn billboard_size(kind: EnemyKind) -> Vec2 {
    match kind {
        EnemyKind::Swarm => Vec2::new(0.9, 1.1),
        EnemyKind::Rusher | EnemyKind::Leaper => Vec2::new(1.15, 1.7),
        EnemyKind::Heavy | EnemyKind::Bruiser => Vec2::new(1.9, 2.7),
        EnemyKind::Goliath => Vec2::new(2.8, 3.8),
        EnemyKind::Warden => Vec2::new(2.4, 3.3),
        EnemyKind::Shield | EnemyKind::Cannon => Vec2::new(1.8, 2.4),
        EnemyKind::Marksman | EnemyKind::Sentry => Vec2::new(1.2, 2.1),
        EnemyKind::Bomber | EnemyKind::Spitter => Vec2::new(1.35, 1.85),
        EnemyKind::Drone => Vec2::new(1.3, 1.2),
        EnemyKind::Flayer => Vec2::new(1.5, 1.6),
        EnemyKind::Virt => Vec2::new(1.6, 2.2),
        EnemyKind::Stalker | EnemyKind::Phantom | EnemyKind::Crawler => Vec2::new(1.1, 2.0),
        EnemyKind::Berserker => Vec2::new(1.45, 2.2),
        EnemyKind::Grunt => Vec2::new(1.2, 1.9),
    }
}

/// Build a camera-facing sprite billboard under the given parent.
pub fn assemble(
    p: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    size: Vec2,
    mat: Handle<StandardMaterial>,
    elite: bool,
    elite_mat: Handle<StandardMaterial>,
) {
    p.spawn((
        Mesh3d(assets.quad.clone()),
        MeshMaterial3d(mat),
        Transform::from_xyz(0.0, size.y * 0.5, 0.0).with_scale(Vec3::new(size.x, size.y, 1.0)),
    ));
    if elite {
        p.spawn((
            Mesh3d(assets.quad.clone()),
            MeshMaterial3d(elite_mat),
            Transform::from_xyz(0.0, size.y + 0.18, 0.02).with_scale(Vec3::new(0.45, 0.14, 1.0)),
        ));
    }
}
