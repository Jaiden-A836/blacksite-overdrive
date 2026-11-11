//! Physics props: crates that shatter into pickups and explosive barrels.

use bevy::prelude::*;
use rand::Rng;

use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{Explode, Hit, LevelEntity, PlaySfx, Player, Sim, GRAVITY, PLAYER_RADIUS};
use crate::fx;
use crate::item_sprites::ItemSprites;
use crate::level::Level;
use crate::pickups::{spawn_pickup, PickupKind};

#[derive(Component)]
pub struct Prop {
    pub vel: Vec3,
    pub radius: f32,
    pub height: f32,
    pub hp: f32,
    pub explosive: bool,
}

pub fn spawn_crate(
    commands: &mut Commands,
    assets: &GameAssets,
    material: Handle<StandardMaterial>,
    pos: Vec3,
    size: f32,
) {
    commands.spawn((
        Mesh3d(assets.cube.clone()),
        MeshMaterial3d(material),
        Transform::from_translation(pos + Vec3::Y * size * 0.5)
            .with_rotation(Quat::from_rotation_y(pos.x * 3.1 + pos.z))
            .with_scale(Vec3::splat(size)),
        Prop {
            vel: Vec3::ZERO,
            radius: size * 0.6,
            height: size,
            hp: 25.0,
            explosive: false,
        },
        LevelEntity,
    ));
}

pub fn spawn_barrel(
    commands: &mut Commands,
    assets: &GameAssets,
    material: Handle<StandardMaterial>,
    pos: Vec3,
) {
    commands
        .spawn((
            Mesh3d(assets.cylinder.clone()),
            MeshMaterial3d(material),
            Transform::from_translation(pos + Vec3::Y * 0.6).with_scale(Vec3::new(0.9, 1.2, 0.9)),
            Prop {
                vel: Vec3::ZERO,
                radius: 0.45,
                height: 1.2,
                hp: 30.0,
                explosive: true,
            },
            LevelEntity,
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(assets.cylinder.clone()),
                MeshMaterial3d(assets.gold.clone()),
                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(1.04, 0.14, 1.04)),
            ));
        });
}

fn prop_physics(
    time: Res<Time>,
    level: Res<Level>,
    player: Query<(&Transform, &crate::core::Player), Without<Prop>>,
    mut props: Query<(&mut Transform, &mut Prop)>,
) {
    let dt = time.delta_secs();
    let player = player.single().ok();
    for (mut tf, mut prop) in &mut props {
        // Pushed by the player's body and momentum.
        if let Some((ptf, pl)) = player {
            let d = Vec3::new(
                tf.translation.x - ptf.translation.x,
                0.0,
                tf.translation.z - ptf.translation.z,
            );
            let reach = prop.radius + PLAYER_RADIUS;
            if d.length() < reach && ptf.translation.y < tf.translation.y + prop.height {
                let n = d.normalize_or_zero();
                let push = (pl.vel.dot(n)).max(2.0) * 0.8;
                prop.vel += n * push * dt * 12.0;
                tf.translation += n * (reach - d.length()) * 0.5;
            }
        }
        let radius = prop.radius * 0.8;
        prop.vel.y -= GRAVITY * dt;
        let horizontal = Vec3::new(prop.vel.x, 0.0, prop.vel.z) * dt;
        let (moved, blocked) = level.slide_move(
            tf.translation - Vec3::Y * (prop.height * 0.5),
            horizontal,
            radius,
        );
        if blocked {
            prop.vel.x *= -0.3;
            prop.vel.z *= -0.3;
        }
        tf.translation.x = moved.x;
        tf.translation.z = moved.z;
        tf.translation.y += prop.vel.y * dt;
        let floor = prop.height * 0.5;
        if tf.translation.y <= floor {
            tf.translation.y = floor;
            prop.vel.y = if prop.vel.y < -6.0 {
                -prop.vel.y * 0.3
            } else {
                0.0
            };
            let drag = (1.0 - dt * 4.0).max(0.0);
            prop.vel.x *= drag;
            prop.vel.z *= drag;
        }
        let speed = Vec3::new(prop.vel.x, 0.0, prop.vel.z).length();
        if speed > 0.3 {
            tf.rotate_y(speed * dt * 0.8);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn prop_hits(
    mut commands: Commands,
    mut fx: ResMut<crate::fx::FxPool>,
    assets: Res<GameAssets>,
    items: Res<ItemSprites>,
    mut hits: EventReader<Hit>,
    mut explosions: EventWriter<Explode>,
    mut sfx: EventWriter<PlaySfx>,
    mut props: Query<(&Transform, &mut Prop)>,
    _player: Query<&Player>,
) {
    let mut rng = rand::thread_rng();
    for hit in hits.read() {
        let Ok((tf, mut prop)) = props.get_mut(hit.target) else {
            continue;
        };
        if prop.hp <= 0.0 {
            continue;
        }
        prop.hp -= hit.damage;
        prop.vel += hit.dir * hit.knockback * 0.35 + Vec3::Y * 1.5;
        fx::burst(
            &mut commands,
            &mut fx,
            &assets,
            &assets.spark,
            hit.point,
            -hit.dir,
            4,
            5.0,
            0.07,
            0.3,
            12.0,
            false,
        );
        if prop.hp > 0.0 {
            continue;
        }
        let pos = tf.translation;
        commands.entity_or_ignore_despawn(hit.target);
        if prop.explosive {
            explosions.write(Explode {
                pos,
                radius: 6.5,
                damage: 130.0,
                by_player: true,
                force: 26.0,
            });
        } else {
            sfx.write(PlaySfx::at(Sfx::Impact, pos));
            fx::burst(
                &mut commands,
                &mut fx,
                &assets,
                &assets.debris,
                pos,
                Vec3::Y,
                12,
                7.0,
                0.2,
                1.4,
                20.0,
                true,
            );
            let roll: f32 = rng.gen();
            let drop = if roll < 0.25 {
                Some(PickupKind::Health)
            } else if roll < 0.55 {
                Some(PickupKind::Ammo)
            } else if roll < 0.62 {
                Some(PickupKind::Armor)
            } else {
                None
            };
            if let Some(kind) = drop {
                spawn_pickup(
                    &mut commands,
                    &assets,
                    &items,
                    kind,
                    Vec3::new(pos.x, 0.0, pos.z),
                );
            }
        }
    }
}

trait SafeDespawn {
    fn entity_or_ignore_despawn(&mut self, entity: Entity);
}

impl SafeDespawn for Commands<'_, '_> {
    fn entity_or_ignore_despawn(&mut self, entity: Entity) {
        if let Ok(mut e) = self.get_entity(entity) {
            e.despawn();
        }
    }
}

pub struct PropPlugin;

impl Plugin for PropPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, prop_physics.in_set(Sim::Move))
            .add_systems(Update, prop_hits.in_set(Sim::Resolve));
    }
}
