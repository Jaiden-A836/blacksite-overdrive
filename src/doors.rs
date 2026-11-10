//! Smashable facility doors that seal rooms and secret alcoves.

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{CameraFx, Hit, LevelEntity, PlaySfx, Sim, CELL};
use crate::fx;
use crate::level::{cell_center, Level, Tile};

#[derive(Component)]
pub struct Door {
    pub cell: (i32, i32),
    pub hp: f32,
    pub secret: bool,
    pub radius: f32,
    pub height: f32,
}

pub fn spawn_door(
    commands: &mut Commands,
    assets: &GameAssets,
    material: Handle<StandardMaterial>,
    trim: Handle<StandardMaterial>,
    cell: (i32, i32),
    secret: bool,
    level: &Level,
) {
    let (x, z) = cell;
    let c = cell_center(x, z);
    // Multi-cell seals: span follows neighboring door tiles.
    let door_x = level.tile(x - 1, z) == Tile::Door || level.tile(x + 1, z) == Tile::Door;
    let door_z = level.tile(x, z - 1) == Tile::Door || level.tile(x, z + 1) == Tile::Door;
    let (sx, sz) = if door_x && !door_z {
        // Throat spans X — passage is along Z; slab thin in Z.
        (CELL * 0.92, 0.28)
    } else if door_z && !door_x {
        (0.28, CELL * 0.92)
    } else {
        // Single-cell (secrets / 1-wide): thin along the open axis.
        let open_x = (level.walkable(x - 1, z) as i32) + (level.walkable(x + 1, z) as i32);
        let open_z = (level.walkable(x, z - 1) as i32) + (level.walkable(x, z + 1) as i32);
        if open_x >= open_z {
            (0.28, CELL * 0.92)
        } else {
            (CELL * 0.92, 0.28)
        }
    };
    let height = 3.6;
    // Fat hit radius so hitscans register before the solid door tile clips the ray.
    let radius = CELL * 0.58;
    commands
        .spawn((
            Mesh3d(assets.cube.clone()),
            MeshMaterial3d(material),
            Transform::from_translation(c + Vec3::Y * (height * 0.5))
                .with_scale(Vec3::new(sx, height, sz)),
            Door {
                cell,
                hp: if secret { 55.0 } else { 80.0 },
                secret,
                radius,
                height,
            },
            LevelEntity,
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(trim.clone()),
                Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::new(1.06, 0.08, 1.06)),
            ));
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(trim),
                Transform::from_xyz(0.0, -0.12, 0.0).with_scale(Vec3::new(0.12, 0.18, 0.12)),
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
        let cell = door.cell;
        level.set_tile(cell.0, cell.1, Tile::Floor);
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
