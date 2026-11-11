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
    let along_x = if cells.len() > 1 {
        z0 == z1
    } else {
        let open_x = (level.walkable(x0 - 1, z0) as i32) + (level.walkable(x0 + 1, z0) as i32);
        let open_z = (level.walkable(x0, z0 - 1) as i32) + (level.walkable(x0, z0 + 1) as i32);
        open_z >= open_x
    };
    // Bite into adjoining wall faces so side seams disappear into the masonry.
    let span = cells.len() as f32 * CELL + 0.4;
    let thick = 0.55;
    let height = WALL_H;
    let mid = if cells.len() == 1 {
        cell_center(x0, z0)
    } else {
        (cell_center(x0, z0) + cell_center(x1, z1)) * 0.5
    };
    let radius = CELL * 0.55 * cells.len() as f32;

    // Local X = along doorway; rotate 90° when the run spans Z.
    let yaw = if along_x {
        0.0
    } else {
        std::f32::consts::FRAC_PI_2
    };

    let jamb = 0.2;
    let seam = 0.05;
    let leaf_w = (span - jamb * 2.0 - seam) * 0.5;
    let leaf_h = height - jamb * 0.9;
    let leaf_d = thick * 0.82;

    commands
        .spawn((
            Transform::from_translation(mid + Vec3::Y * (height * 0.5))
                .with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::default(),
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
        .with_children(|root| {
            let cube = |p: &mut ChildSpawnerCommands,
                        mat: Handle<StandardMaterial>,
                        pos: Vec3,
                        scale: Vec3| {
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_translation(pos).with_scale(scale),
                ));
            };

            // Dark body slab (fills the mouth edge-to-edge).
            cube(
                root,
                material.clone(),
                Vec3::ZERO,
                Vec3::new(span, height, thick * 0.55),
            );

            // Dual leaves with a center seam.
            let leaf_x = jamb + leaf_w * 0.5;
            for sign in [-1.0_f32, 1.0] {
                cube(
                    root,
                    material.clone(),
                    Vec3::new(sign * leaf_x, -jamb * 0.15, thick * 0.12),
                    Vec3::new(leaf_w, leaf_h, leaf_d),
                );
                // Recessed panel.
                cube(
                    root,
                    material.clone(),
                    Vec3::new(sign * leaf_x, -jamb * 0.35, thick * 0.28),
                    Vec3::new(leaf_w * 0.72, leaf_h * 0.55, leaf_d * 0.35),
                );
            }

            // Glowing jambs / lintel / sill (thin trim only).
            cube(
                root,
                trim.clone(),
                Vec3::new(-(span * 0.5 - jamb * 0.5), 0.0, 0.0),
                Vec3::new(jamb, height, thick * 1.05),
            );
            cube(
                root,
                trim.clone(),
                Vec3::new(span * 0.5 - jamb * 0.5, 0.0, 0.0),
                Vec3::new(jamb, height, thick * 1.05),
            );
            cube(
                root,
                trim.clone(),
                Vec3::new(0.0, height * 0.5 - jamb * 0.5, 0.0),
                Vec3::new(span, jamb, thick * 1.1),
            );
            cube(
                root,
                trim.clone(),
                Vec3::new(0.0, -(height * 0.5 - jamb * 0.35), 0.0),
                Vec3::new(span * 0.96, jamb * 0.7, thick * 1.05),
            );
            // Center seam strip.
            cube(
                root,
                trim.clone(),
                Vec3::new(0.0, -jamb * 0.1, thick * 0.2),
                Vec3::new(seam * 1.4, leaf_h * 0.95, leaf_d * 0.9),
            );
            // Handle.
            cube(
                root,
                trim,
                Vec3::new(leaf_x * 0.35, 0.0, thick * 0.55),
                Vec3::new(0.1, height * 0.16, 0.12),
            );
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
