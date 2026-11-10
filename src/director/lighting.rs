//! Ultrakill-style readable arena lighting — no pitch-black voids.
//!
//! Static lamps are a spaced set. Overlapping per-cell point lights were the
//! dominant forward-shading cost; spacing keeps the same bright coverage with
//! far fewer lights in each cluster. Muzzle flashes and explosions stay dynamic.

use bevy::prelude::*;

use crate::core::{LevelEntity, CELL, WALL_H};
use crate::level::{cell_center, Level, Theme, Tile};

/// Soft arena fill: directional wash + spaced ceiling lights.
pub fn spawn_level_lights(commands: &mut Commands, level: &Level, theme: &Theme) {
    let light_color = Color::srgb(theme.light[0], theme.light[1], theme.light[2]);

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(
                theme.ambient[0].max(0.75),
                theme.ambient[1].max(0.75),
                theme.ambient[2].max(0.7),
            ),
            illuminance: 4_800.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -1.15, 0.35, 0.0)),
        LevelEntity,
    ));

    let mut placed: Vec<(i32, i32)> = Vec::new();
    let crowded = |x: i32, z: i32, placed: &[(i32, i32)]| {
        placed
            .iter()
            .any(|&(px, pz)| (px - x).abs() <= 6 && (pz - z).abs() <= 6)
    };

    let mut rooms: Vec<_> = level.rooms.iter().collect();
    rooms.sort_by_key(|r| std::cmp::Reverse(r.area()));
    for room in rooms {
        let (x, z) = room.center_cell();
        if !level.walkable(x, z) || crowded(x, z, &placed) {
            continue;
        }
        placed.push((x, z));
    }

    for z in (2..level.h).step_by(7) {
        for x in (2..level.w).step_by(7) {
            if !matches!(
                level.tile(x, z),
                Tile::Floor | Tile::Door | Tile::Cover | Tile::Platform
            ) {
                continue;
            }
            if crowded(x, z, &placed) {
                continue;
            }
            placed.push((x, z));
        }
    }

    for (x, z) in placed {
        let c = cell_center(x, z);
        commands.spawn((
            PointLight {
                color: light_color,
                intensity: 1_900_000.0,
                range: CELL * 10.0,
                shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(Vec3::new(c.x, WALL_H - 1.1, c.z)),
            LevelEntity,
        ));
    }
}
