//! Doom-style billboard enemy assemblies (pixel sprites on upright quads).

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::core::EnemyKind;

/// World-space billboard size for a kind (width, height).
/// Sizes stay readable at typical combat distance; tiny kinds are still human-scale.
pub fn billboard_size(kind: EnemyKind) -> Vec2 {
    match kind {
        EnemyKind::Swarm => Vec2::new(1.15, 1.45),
        EnemyKind::Rusher => Vec2::new(1.35, 1.95),
        EnemyKind::Leaper => Vec2::new(1.4, 1.85),
        EnemyKind::Heavy => Vec2::new(2.15, 2.95),
        EnemyKind::Bruiser => Vec2::new(2.0, 2.75),
        EnemyKind::Goliath => Vec2::new(3.1, 4.2),
        EnemyKind::Warden => Vec2::new(2.55, 3.5),
        EnemyKind::Shield => Vec2::new(1.95, 2.55),
        EnemyKind::Cannon => Vec2::new(2.1, 2.5),
        EnemyKind::Marksman => Vec2::new(1.35, 2.25),
        EnemyKind::Sentry => Vec2::new(1.55, 2.15),
        EnemyKind::Bomber => Vec2::new(1.55, 2.05),
        EnemyKind::Spitter => Vec2::new(1.5, 2.0),
        EnemyKind::Drone => Vec2::new(1.55, 1.45),
        EnemyKind::Flayer => Vec2::new(1.7, 1.85),
        EnemyKind::Virt => Vec2::new(1.7, 2.35),
        EnemyKind::Stalker => Vec2::new(1.3, 2.2),
        EnemyKind::Phantom => Vec2::new(1.25, 2.15),
        EnemyKind::Crawler => Vec2::new(1.6, 1.55),
        EnemyKind::Berserker => Vec2::new(1.6, 2.35),
        EnemyKind::Grunt => Vec2::new(1.4, 2.1),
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
