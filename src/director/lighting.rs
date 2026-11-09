//! Room fill lighting only — no floating fixture cubes or orphan glow orbs.

use bevy::prelude::*;

use crate::core::LevelEntity;
use crate::level::{Level, RoomKind, Theme};

/// Soft readable fill per room. Visual lamp panels stay flush in the ceiling mesh.
pub fn spawn_level_lights(commands: &mut Commands, level: &Level, theme: &Theme) {
    let light_color = Color::srgb(theme.light[0], theme.light[1], theme.light[2]);

    for room in &level.rooms {
        if matches!(room.kind, RoomKind::Secret) {
            continue;
        }
        let area = room.area();
        let intensity = if area > 140 {
            780_000.0
        } else if area > 70 {
            580_000.0
        } else {
            420_000.0
        };
        commands.spawn((
            PointLight {
                color: light_color,
                intensity,
                range: 28.0,
                shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(room.center() + Vec3::Y * 5.4),
            LevelEntity,
        ));

        // Extra fill for large arenas so corners stay readable.
        if area > 110 {
            let c = room.center();
            for (ox, oz) in [(-1.0_f32, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                commands.spawn((
                    PointLight {
                        color: light_color,
                        intensity: 260_000.0,
                        range: 16.0,
                        shadows_enabled: false,
                        ..default()
                    },
                    Transform::from_translation(c + Vec3::new(ox * 4.5, 4.2, oz * 4.5)),
                    LevelEntity,
                ));
            }
        }
    }
}
