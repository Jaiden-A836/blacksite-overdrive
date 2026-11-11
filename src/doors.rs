//! Smashable facility doors that seal rooms and secret alcoves.

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{CameraFx, Hit, LevelEntity, PlaySfx, Sim, CELL, WALL_H};
use crate::fx;
use crate::level::{cell_center, Level, Tile};

#[derive(Component)]
pub struct Door {
    pub cells: Vec<(i32, i32)>,
    pub hp: f32,
    pub secret: bool,
    pub radius: f32,
    pub height: f32,
}

/// Collect contiguous door-tile runs (axis-aligned) so each doorway is one entity.
pub fn door_runs(level: &Level) -> Vec<(Vec<(i32, i32)>, bool)> {
    let mut seen = vec![false; (level.w * level.h) as usize];
    let mut runs = Vec::new();
    let idx = |x: i32, z: i32| (z * level.w + x) as usize;

    for z in 0..level.h {
        for x in 0..level.w {
            if level.tile(x, z) != Tile::Door || seen[idx(x, z)] {
                continue;
            }
            let along_x = level.tile(x + 1, z) == Tile::Door || level.tile(x - 1, z) == Tile::Door;
            let mut cells = vec![(x, z)];
            seen[idx(x, z)] = true;
            if along_x {
                let mut cx = x + 1;
                while level.tile(cx, z) == Tile::Door {
                    seen[idx(cx, z)] = true;
                    cells.push((cx, z));
                    cx += 1;
                }
                let mut cx = x - 1;
                while level.tile(cx, z) == Tile::Door {
                    seen[idx(cx, z)] = true;
                    cells.push((cx, z));
                    cx -= 1;
                }
                cells.sort_by_key(|&(cx, _)| cx);
            } else {
                let mut cz = z + 1;
                while level.tile(x, cz) == Tile::Door {
                    seen[idx(x, cz)] = true;
                    cells.push((x, cz));
                    cz += 1;
                }
                let mut cz = z - 1;
                while level.tile(x, cz) == Tile::Door {
                    seen[idx(x, cz)] = true;
                    cells.push((x, cz));
                    cz -= 1;
                }
                cells.sort_by_key(|&(_, cz)| cz);
            }
            let secret = cells
                .iter()
                .any(|c| level.secret_doors.iter().any(|s| s == c));
            runs.push((cells, secret));
        }
    }
    runs
}

pub fn spawn_door(
    commands: &mut Commands,
    assets: &GameAssets,
    material: Handle<StandardMaterial>,
    trim: Handle<StandardMaterial>,
    cells: &[(i32, i32)],
    secret: bool,
    level: &Level,
) {
    if cells.is_empty() {
        return;
    }
    let (x0, z0) = cells[0];
    let (x1, z1) = *cells.last().unwrap();
    // Long edge follows the door-tile run; single cells orient against the passage.
    let along_x = if cells.len() > 1 {
        z0 == z1
    } else {
        let open_x = (level.walkable(x0 - 1, z0) as i32) + (level.walkable(x0 + 1, z0) as i32);
        let open_z = (level.walkable(x0, z0 - 1) as i32) + (level.walkable(x0, z0 + 1) as i32);
        open_z >= open_x
    };
    // Passage axis is perpendicular to the slab's long edge.
    let span = cells.len() as f32 * CELL * 0.94;
    let thick = 0.34;
    let (sx, sz) = if along_x {
        (span, thick)
    } else {
        (thick, span)
    };
    let mid = if cells.len() == 1 {
        cell_center(x0, z0)
    } else {
        (cell_center(x0, z0) + cell_center(x1, z1)) * 0.5
    };
    // Full wall height — matches facility ceiling mesh (avoid short half-doors).
    let height = WALL_H;
    let radius = CELL * 0.55 * cells.len() as f32;
    commands
        .spawn((
            Mesh3d(assets.cube.clone()),
            MeshMaterial3d(material),
            Transform::from_translation(mid + Vec3::Y * (height * 0.5))
                .with_scale(Vec3::new(sx, height, sz)),
            Door {
                cells: cells.to_vec(),
                hp: if secret {
                    55.0
                } else {
                    70.0 + 20.0 * (cells.len() as f32 - 1.0)
                },
                secret,
                radius,
                height,
            },
            LevelEntity,
        ))
        .with_children(|p| {
            // Top lintel strip (local Y; parent scale stretches it into a thin band).
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(trim.clone()),
                Transform::from_xyz(0.0, 0.46, 0.0).with_scale(Vec3::new(1.05, 0.035, 1.08)),
            ));
            // Mid handle nub.
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(trim),
                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.08, 0.04, 0.2)),
            ));
        });
}

#[allow(clippy::too_many_arguments)]
fn door_hits(
    mut commands: Commands,
    mut fx: ResMut<crate::fx::FxPool>,
    assets: Res<GameAssets>,
    mut level: ResMut<Level>,
    mut hits: EventReader<Hit>,
    mut sfx: EventWriter<PlaySfx>,
    mut cam_fx: ResMut<CameraFx>,
    mut doors: Query<(&Transform, &mut Door)>,
) {
    for hit in hits.read() {
        let Ok((tf, mut door)) = doors.get_mut(hit.target) else {
            continue;
        };
        if door.hp <= 0.0 {
            continue;
        }
        door.hp -= hit.damage;
        fx::burst(
            &mut commands,
            &mut fx,
            &assets,
            &assets.spark,
            hit.point,
            -hit.dir,
            5,
            6.0,
            0.08,
            0.35,
            14.0,
            false,
        );
        sfx.write(PlaySfx::at(Sfx::Impact, hit.point));
        if door.hp > 0.0 {
            continue;
        }
        let pos = tf.translation;
        let secret = door.secret;
        for &(cx, cz) in &door.cells {
            level.set_tile(cx, cz, Tile::Floor);
        }
        if let Ok(mut e) = commands.get_entity(hit.target) {
            e.despawn();
        }
        sfx.write(PlaySfx::at(Sfx::Explosion, pos));
        fx::burst(
            &mut commands,
            &mut fx,
            &assets,
            &assets.debris,
            pos,
            Vec3::Y,
            18,
            9.0,
            0.22,
            1.6,
            22.0,
            true,
        );
        cam_fx.shake(0.45);
        cam_fx.fov_kick = cam_fx.fov_kick.max(4.0);
        if secret {
            cam_fx.say("SECRET");
            cam_fx.kill_flash = cam_fx.kill_flash.max(0.55);
        } else {
            cam_fx.say("DOOR BREACHED");
        }
    }
}

pub struct DoorPlugin;

impl Plugin for DoorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, door_hits.in_set(Sim::Resolve));
    }
}
