//! Rockets, enemy bullets and explosion damage resolution.

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::core::{
    Explode, Hit, HitKind, LevelEntity, Noise, Player, PlayerHit, Sim, PLAYER_RADIUS,
};
use crate::doors::Door;
use crate::enemy::Enemy;
use crate::fx::{self, GoreBudget};
use crate::level::Level;
use crate::progression::Upgrades;
use crate::props::Prop;

#[derive(Component)]
pub struct Projectile {
    pub vel: Vec3,
    pub damage: f32,
    pub from_player: bool,
    pub life: f32,
    pub rocket: bool,
    pub bfg: bool,
    pub size: f32,
    /// Large bolts that can be fist-parried back at enemies.
    pub parryable: bool,
    /// Was returned by a player parry — kills count as style Parry.
    pub parried: bool,
}

pub fn spawn_enemy_bullet(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec3,
    vel: Vec3,
    damage: f32,
    size: f32,
    material: Handle<StandardMaterial>,
) {
    spawn_enemy_bullet_ex(commands, assets, pos, vel, damage, size, material, false);
}

/// Enemy projectile; set `parryable` for fist-deflectable heavy bolts.
#[allow(clippy::too_many_arguments)]
pub fn spawn_enemy_bullet_ex(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec3,
    vel: Vec3,
    damage: f32,
    size: f32,
    material: Handle<StandardMaterial>,
    parryable: bool,
) {
    commands.spawn((
        Mesh3d(assets.sphere.clone()),
        MeshMaterial3d(material),
        Transform::from_translation(pos).with_scale(Vec3::splat(size * 2.0)),
        Projectile {
            vel,
            damage,
            from_player: false,
            life: 4.5,
            rocket: false,
            bfg: false,
            size,
            parryable,
            parried: false,
        },
        LevelEntity,
    ));
}

pub fn spawn_rocket(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec3,
    dir: Vec3,
    damage: f32,
) {
    spawn_player_rocket(commands, assets, pos, dir, damage, 42.0, 0.25, false);
}

/// Lobbed core / UGL grenade — slower, arcing slightly via reduced speed.
pub fn spawn_grenade(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec3,
    dir: Vec3,
    damage: f32,
) {
    let mut d = dir.normalize_or_zero();
    d.y = (d.y + 0.22).clamp(-0.4, 0.65);
    d = d.normalize_or_zero();
    spawn_player_rocket(commands, assets, pos, d, damage, 22.0, 0.2, false);
}

pub fn spawn_micro_rocket(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec3,
    dir: Vec3,
    damage: f32,
) {
    spawn_player_rocket(commands, assets, pos, dir, damage, 36.0, 0.14, false);
}

#[allow(clippy::too_many_arguments)]
fn spawn_player_rocket(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec3,
    dir: Vec3,
    damage: f32,
    speed: f32,
    size: f32,
    bfg: bool,
) {
    let transform = Transform::from_translation(pos)
        .looking_to(dir, Vec3::Y)
        .with_scale(if bfg {
            Vec3::splat(size * 2.0)
        } else {
            Vec3::new(size * 0.7, size * 0.7, size * 2.2)
        });
    commands.spawn((
        Mesh3d(if bfg {
            assets.sphere.clone()
        } else {
            assets.cube.clone()
        }),
        MeshMaterial3d(if bfg {
            assets.green.clone()
        } else {
            assets.gold.clone()
        }),
        transform,
        Projectile {
            vel: dir * speed,
            damage,
            from_player: true,
            life: 4.0,
            rocket: true,
            bfg,
            size,
            parryable: false,
            parried: false,
        },
        LevelEntity,
    ));
}

pub fn spawn_bfg(commands: &mut Commands, assets: &GameAssets, pos: Vec3, dir: Vec3, damage: f32) {
    let transform = Transform::from_translation(pos)
        .looking_to(dir, Vec3::Y)
        .with_scale(Vec3::new(0.45, 0.45, 0.45));
    commands.spawn((
        Mesh3d(assets.sphere.clone()),
        MeshMaterial3d(assets.green.clone()),
        transform,
        PointLight {
            color: Color::srgb(0.3, 1.0, 0.4),
            intensity: 450_000.0,
            range: 10.0,
            shadows_enabled: false,
            ..default()
        },
        Projectile {
            vel: dir * 28.0,
            damage,
            from_player: true,
            life: 5.0,
            rocket: true,
            bfg: true,
            size: 0.55,
            parryable: false,
            parried: false,
        },
        LevelEntity,
    ));
}

pub fn cylinder_contains(center: Vec3, radius: f32, height: f32, p: Vec3, pad: f32) -> bool {
    let dx = p.x - center.x;
    let dz = p.z - center.z;
    dx * dx + dz * dz < (radius + pad) * (radius + pad)
        && p.y > center.y - pad
        && p.y < center.y + height + pad
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn projectile_update(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    assets: Res<GameAssets>,
    mut gore: ResMut<GoreBudget>,
    mut explosions: EventWriter<Explode>,
    mut hits: EventWriter<Hit>,
    mut player_hits: EventWriter<PlayerHit>,
    mut projectiles: Query<(Entity, &mut Transform, &mut Projectile)>,
    player: Query<&Transform, (With<Player>, Without<Projectile>)>,
    enemies: Query<(Entity, &Transform, &Enemy), Without<Projectile>>,
    props: Query<(Entity, &Transform, &Prop), (Without<Projectile>, Without<Enemy>)>,
) {
    let dt = time.delta_secs();
    let ptf = player.single().ok();
    for (entity, mut tf, mut proj) in &mut projectiles {
        proj.life -= dt;
        if proj.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let steps = 3;
        let step = proj.vel * dt / steps as f32;
        let mut impact = false;
        let mut world_hit = false;
        let mut hit_enemy: Option<(Entity, Vec3)> = None;
        let mut hit_prop: Option<(Entity, Vec3)> = None;
        for _ in 0..steps {
            let next = tf.translation + step;
            if level.point_solid(next) {
                impact = true;
                world_hit = true;
                break;
            }
            tf.translation = next;
            if proj.from_player {
                for (e, etf, en) in &enemies {
                    if cylinder_contains(etf.translation, en.radius, en.height, next, 0.2) {
                        impact = true;
                        hit_enemy = Some((e, etf.translation + Vec3::Y * en.height * 0.5));
                        break;
                    }
                }
                if hit_enemy.is_none() {
                    for (e, ptf, p) in &props {
                        if cylinder_contains(
                            ptf.translation - Vec3::Y * p.height * 0.5,
                            p.radius,
                            p.height,
                            next,
                            0.15,
                        ) {
                            impact = true;
                            hit_prop = Some((e, ptf.translation));
                            break;
                        }
                    }
                }
            } else if let Some(p) = ptf {
                if cylinder_contains(p.translation, PLAYER_RADIUS, 1.75, next, proj.size) {
                    player_hits.write(PlayerHit {
                        damage: proj.damage,
                        from: tf.translation - step * 3.0,
                        knock: 0.0,
                    });
                    commands.entity(entity).despawn();
                    impact = false;
                    break;
                }
            }
            if impact {
                break;
            }
        }
        if proj.rocket {
            fx::burst(
                &mut commands,
                &assets,
                &assets.smoke,
                tf.translation,
                -proj.vel.normalize_or_zero(),
                1,
                2.0,
                0.28,
                0.6,
                -0.5,
                false,
            );
            fx::burst(
                &mut commands,
                &assets,
                &assets.fire,
                tf.translation,
                -proj.vel.normalize_or_zero(),
                1,
                3.0,
                0.18,
                0.25,
                0.0,
                false,
            );
        }
        if impact {
            let impact_dir = proj.vel.normalize_or_zero();
            if proj.rocket {
                let (radius, force) = if proj.bfg { (11.0, 36.0) } else { (5.8, 24.0) };
                let hit_pos = tf.translation - impact_dir * 0.2;
                explosions.write(Explode {
                    pos: hit_pos,
                    radius,
                    damage: proj.damage,
                    by_player: true,
                    force,
                });
                if world_hit {
                    fx::spawn_impact_decal(
                        &mut commands,
                        &assets,
                        &level,
                        &mut gore,
                        hit_pos,
                        impact_dir,
                        true,
                    );
                }
            } else if let Some((target, point)) = hit_enemy {
                let kind = if proj.parried {
                    HitKind::Parry
                } else {
                    HitKind::Bullet
                };
                hits.write(Hit {
                    target,
                    damage: proj.damage,
                    dir: impact_dir,
                    knockback: if proj.parried { 18.0 } else { 6.0 },
                    headshot: false,
                    point,
                    kind,
                });
                fx::burst(
                    &mut commands,
                    &assets,
                    &assets.red,
                    point,
                    Vec3::Y,
                    5,
                    4.0,
                    0.08,
                    0.3,
                    6.0,
                    false,
                );
            } else if let Some((target, point)) = hit_prop {
                hits.write(Hit {
                    target,
                    damage: proj.damage,
                    dir: impact_dir,
                    knockback: 10.0,
                    headshot: false,
                    point,
                    kind: if proj.parried {
                        HitKind::Parry
                    } else {
                        HitKind::Bullet
                    },
                });
            } else if world_hit {
                fx::spawn_impact_decal(
                    &mut commands,
                    &assets,
                    &level,
                    &mut gore,
                    tf.translation,
                    impact_dir,
                    false,
                );
                fx::burst(
                    &mut commands,
                    &assets,
                    &assets.debris,
                    tf.translation,
                    -impact_dir,
                    5,
                    4.0,
                    0.06,
                    0.28,
                    8.0,
                    false,
                );
            }
            commands.entity(entity).despawn();
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn resolve_explosions(
    mut events: EventReader<Explode>,
    level: Res<Level>,
    up: Res<Upgrades>,
    mut hits: EventWriter<Hit>,
    mut player_hits: EventWriter<PlayerHit>,
    mut noise: EventWriter<Noise>,
    enemies: Query<(Entity, &Transform, &Enemy)>,
    props: Query<(Entity, &Transform, &Prop)>,
    doors: Query<(Entity, &Transform, &Door)>,
    mut player: Query<(&Transform, &mut Player), (Without<Enemy>, Without<Prop>)>,
) {
    for ev in events.read() {
        let (damage, radius) = if ev.by_player {
            (
                ev.damage * up.explosive,
                ev.radius * (1.0 + 0.4 * (up.explosive - 1.0)),
            )
        } else {
            (ev.damage, ev.radius)
        };
        noise.write(Noise {
            pos: ev.pos,
            radius: 40.0,
        });
        let friendly = if ev.by_player { 1.0 } else { 0.5 };
        for (entity, tf, enemy) in &enemies {
            let chest = tf.translation + Vec3::Y * enemy.height * 0.5;
            let offset = chest - ev.pos;
            let d = offset.length();
            if d > radius + enemy.radius {
                continue;
            }
            let falloff = (1.0 - (d / (radius + enemy.radius)).min(1.0) * 0.7).max(0.2);
            let cover = if level.los(ev.pos + Vec3::Y * 0.4, chest) {
                1.0
            } else {
                0.45
            };
            let dir = (offset + Vec3::Y * 0.6).normalize_or_zero();
            hits.write(Hit {
                target: entity,
                damage: damage * falloff * cover * friendly,
                dir,
                knockback: ev.force * falloff,
                headshot: false,
                point: chest,
                kind: HitKind::Explosion,
            });
        }
        for (entity, tf, prop) in &props {
            let offset = tf.translation - ev.pos;
            let d = offset.length();
            if d > radius + prop.radius {
                continue;
            }
            let falloff = (1.0 - d / (radius + prop.radius)).max(0.2);
            hits.write(Hit {
                target: entity,
                damage: damage * falloff,
                dir: (offset + Vec3::Y).normalize_or_zero(),
                knockback: ev.force * falloff * 1.5,
                headshot: false,
                point: tf.translation,
                kind: HitKind::Explosion,
            });
        }
        for (entity, tf, door) in &doors {
            let offset = tf.translation - ev.pos;
            let d = offset.length();
            if d > radius + door.radius {
                continue;
            }
            let falloff = (1.0 - d / (radius + door.radius)).max(0.25);
            hits.write(Hit {
                target: entity,
                damage: damage * falloff * 1.15,
                dir: (offset + Vec3::Y).normalize_or_zero(),
                knockback: 0.0,
                headshot: false,
                point: tf.translation,
                kind: HitKind::Explosion,
            });
        }
        if let Ok((tf, mut pl)) = player.single_mut() {
            let chest = tf.translation + Vec3::Y * 1.0;
            let offset = chest - ev.pos;
            let d = offset.length();
            if d < radius + 0.5 {
                let falloff = (1.0 - d / (radius + 0.5)).max(0.0);
                let cover = if level.los(ev.pos + Vec3::Y * 0.4, chest) {
                    1.0
                } else {
                    0.4
                };
                let self_scale = if ev.by_player { 0.22 } else { 1.0 };
                if falloff * cover > 0.05 {
                    player_hits.write(PlayerHit {
                        damage: damage * falloff * cover * self_scale,
                        from: ev.pos,
                        knock: 0.0,
                    });
                }
                let dir = (offset + Vec3::Y * 0.8).normalize_or_zero();
                pl.vel += dir * ev.force * falloff * 0.9;
                pl.grounded = false;
            }
        }
    }
}

pub struct ProjectilePlugin;

impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, projectile_update.in_set(Sim::Combat))
            .add_systems(Update, resolve_explosions.in_set(Sim::Resolve));
    }
}
