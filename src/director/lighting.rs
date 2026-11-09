//! Sparse, fixture-parented level lighting (avoids floating orphan PointLights).

use bevy::prelude::*;

use crate::assets::{glow, matte, GameAssets};
use crate::core::{LevelEntity, CELL, WALL_H};
use crate::level::{cell_center, Level, RoomKind, Theme};

/// One soft fill per room + sparse ceiling fixtures with lights parented under meshes.
pub fn spawn_level_lights(
    commands: &mut Commands,
    assets: &GameAssets,
    materials: &mut Assets<StandardMaterial>,
    level: &Level,
    theme: &Theme,
) {
    let light_color = Color::srgb(theme.light[0], theme.light[1], theme.light[2]);
    let lamp_glow = Color::srgb(theme.lamp[0], theme.lamp[1], theme.lamp[2]);
    let fixture_mat = matte(materials, Color::srgb(0.12, 0.12, 0.14));
    let bulb_mat = glow(materials, lamp_glow);
    let sconce_mat = matte(materials, Color::srgb(0.16, 0.15, 0.14));

    for room in &level.rooms {
        if matches!(room.kind, RoomKind::Secret) {
            continue;
        }
        let intensity = if room.area() > 140 {
            620_000.0
        } else if room.area() > 70 {
            450_000.0
        } else {
            320_000.0
        };
        commands.spawn((
            PointLight {
                color: light_color,
                intensity,
                range: 24.0,
                shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(room.center() + Vec3::Y * 5.2),
            LevelEntity,
        ));
    }

    // Ceiling fixtures: sparse, light is a child of the housing (no floating orbs).
    for z in 0..level.h {
        for x in 0..level.w {
            if level.tile(x, z) == crate::level::Tile::Wall {
                continue;
            }
            if (x * 7 + z * 13) % 11 != 0 {
                continue;
            }
            let c = cell_center(x, z);
            commands
                .spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(fixture_mat.clone()),
                    Transform::from_translation(c + Vec3::Y * (WALL_H - 0.35))
                        .with_scale(Vec3::new(0.95, 0.14, 0.95)),
                    LevelEntity,
                ))
                .with_children(|p| {
                    p.spawn((
                        Mesh3d(assets.cube.clone()),
                        MeshMaterial3d(bulb_mat.clone()),
                        Transform::from_xyz(0.0, -1.1, 0.0).with_scale(Vec3::new(0.55, 0.9, 0.55)),
                    ));
                    p.spawn((
                        PointLight {
                            color: lamp_glow,
                            intensity: 220_000.0,
                            range: 11.0,
                            shadows_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, -1.4, 0.0),
                    ));
                });
        }
    }

    // Mesh-only wall sconces (emissive accent, no PointLight — cheap atmosphere).
    for z in 1..level.h - 1 {
        for x in 1..level.w - 1 {
            if level.tile(x, z) == crate::level::Tile::Wall {
                continue;
            }
            if (x + z * 5) % 13 != 0 {
                continue;
            }
            for (dx, dz, nx, nz) in [
                (-1, 0, 1.0_f32, 0.0),
                (1, 0, -1.0, 0.0),
                (0, -1, 0.0, 1.0),
                (0, 1, 0.0, -1.0),
            ] {
                if level.tile(x + dx, z + dz) != crate::level::Tile::Wall {
                    continue;
                }
                let c = cell_center(x, z) + Vec3::new(nx * (CELL * 0.42), 2.2, nz * (CELL * 0.42));
                commands
                    .spawn((
                        Mesh3d(assets.cube.clone()),
                        MeshMaterial3d(sconce_mat.clone()),
                        Transform::from_translation(c).with_scale(Vec3::new(0.22, 0.32, 0.12)),
                        LevelEntity,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.sphere.clone()),
                            MeshMaterial3d(bulb_mat.clone()),
                            Transform::from_xyz(0.0, 0.0, 0.55).with_scale(Vec3::splat(0.4)),
                        ));
                    });
                break;
            }
        }
    }
}
