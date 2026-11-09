//! Ultrakill-style readable arena lighting — no pitch-black voids.

use bevy::prelude::*;

use crate::core::{LevelEntity, CELL, WALL_H};
use crate::level::{Level, Theme, Tile};

/// Soft arena fill: directional wash + lights under every ceiling lamp panel.
pub fn spawn_level_lights(commands: &mut Commands, level: &Level, theme: &Theme) {
    let light_color = Color::srgb(theme.light[0], theme.light[1], theme.light[2]);

    // Broad overhead wash so surfaces never fall to pure black.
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

    // Point lights colocated with flush ceiling lamp panels (same spacing as mesh).
    for z in 0..level.h {
        for x in 0..level.w {
            if level.tile(x, z) == Tile::Wall {
                continue;
            }
            // Sparser than lamp panels — point lights dominate forward shading cost.
            if (x * 7 + z * 13) % 23 != 0 {
                continue;
            }
            let c = crate::level::cell_center(x, z);
            commands.spawn((
                PointLight {
                    color: light_color,
                    intensity: 1_150_000.0,
                    range: CELL * 7.0,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_translation(Vec3::new(c.x, WALL_H - 0.9, c.z)),
                LevelEntity,
            ));
        }
    }

    // Soft room fills so large arenas stay evenly lit between panels.
    for room in &level.rooms {
        let area = room.area();
        let intensity = if area > 140 {
            680_000.0
        } else if area > 70 {
            520_000.0
        } else {
            400_000.0
        };
        commands.spawn((
            PointLight {
                color: light_color,
                intensity,
                range: 36.0,
                shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(room.center() + Vec3::Y * 5.0),
            LevelEntity,
        ));
    }
}
