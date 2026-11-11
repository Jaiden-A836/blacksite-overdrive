//! Rockets, enemy bullets and explosion damage resolution.
//!
//! Visuals are Doom-style upright 2D billboard sprites (not 3D spheres/cubes).

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::assets::GameAssets;
use crate::core::{
    AppState, Boot, Explode, GameCamera, Hit, HitKind, LevelEntity, Noise, Player, PlayerHit, Sim,
    PLAYER_RADIUS,
};
use crate::doors::Door;
use crate::enemy::Enemy;
use crate::fx::{self, GoreBudget};
use crate::level::Level;
use crate::progression::Upgrades;
use crate::props::Prop;

const POOL_PROJECTILES: usize = 80;
const SPRITE_N: usize = 24;

#[derive(Component)]
struct PooledProjectile;

/// Yaw-only upright billboard (Doom fireball / rocket style).
#[derive(Component)]
pub struct ProjectileBillboard;

/// Reused bullet and rocket entities. Overflow shots still spawn normally.
#[derive(Resource, Default)]
pub struct ProjectilePool {
    pub pending_recycle: bool,
    ready: bool,
    all: Vec<Entity>,
    free: Vec<Entity>,
}

#[derive(Resource)]
pub struct ProjectileSprites {
    bolt_red: Handle<StandardMaterial>,
    bolt_cyan: Handle<StandardMaterial>,
    bolt_green: Handle<StandardMaterial>,
    bolt_fire: Handle<StandardMaterial>,
    bolt_magenta: Handle<StandardMaterial>,
    bolt_gold: Handle<StandardMaterial>,
    rocket: Handle<StandardMaterial>,
    bfg: Handle<StandardMaterial>,
}

impl ProjectileSprites {
    pub fn bolt_for(
        &self,
        assets: &GameAssets,
        mat: &Handle<StandardMaterial>,
    ) -> Handle<StandardMaterial> {
        if mat == &assets.red {
            self.bolt_red.clone()
        } else if mat == &assets.cyan {
            self.bolt_cyan.clone()
        } else if mat == &assets.green {
            self.bolt_green.clone()
        } else if mat == &assets.fire {
            self.bolt_fire.clone()
        } else if mat == &assets.magenta {
            self.bolt_magenta.clone()
        } else if mat == &assets.gold {
            self.bolt_gold.clone()
        } else {
            self.bolt_cyan.clone()
        }
    }
}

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
    trail: f32,
}

impl Projectile {
    fn dormant() -> Self {
        Self {
            vel: Vec3::ZERO,
            damage: 0.0,
            from_player: true,
            life: 0.0,
            rocket: false,
            bfg: false,
            size: 0.1,
            parryable: false,
            parried: false,
            trail: 0.0,
        }
    }
}

fn place_projectile(
    commands: &mut Commands,
    pool: &mut ProjectilePool,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    transform: Transform,
    projectile: Projectile,
) {
    if let Some(entity) = pool.free.pop() {
        commands.entity(entity).insert((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            transform,
            projectile,
            ProjectileBillboard,
            Visibility::Inherited,
        ));
        return;
    }
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        transform,
        projectile,
        ProjectileBillboard,
        LevelEntity,
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_enemy_bullet(
    commands: &mut Commands,
    pool: &mut ProjectilePool,
    assets: &GameAssets,
    sprites: &ProjectileSprites,
    pos: Vec3,
    vel: Vec3,
    damage: f32,
    size: f32,
    material: Handle<StandardMaterial>,
) {
    spawn_enemy_bullet_ex(
        commands, pool, assets, sprites, pos, vel, damage, size, material, false,
    );
}

/// Enemy projectile; set `parryable` for fist-deflectable heavy bolts.
#[allow(clippy::too_many_arguments)]
pub fn spawn_enemy_bullet_ex(
    commands: &mut Commands,
    pool: &mut ProjectilePool,
    assets: &GameAssets,
    sprites: &ProjectileSprites,
    pos: Vec3,
    vel: Vec3,
    damage: f32,
    size: f32,
    material: Handle<StandardMaterial>,
    parryable: bool,
) {
    let s = size * 2.2;
    place_projectile(
        commands,
        pool,
        assets.quad.clone(),
        sprites.bolt_for(assets, &material),
        Transform::from_translation(pos).with_scale(Vec3::new(s, s, 1.0)),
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
            trail: 0.0,
        },
    );
}

pub fn spawn_rocket(
    commands: &mut Commands,
    pool: &mut ProjectilePool,
    assets: &GameAssets,
    sprites: &ProjectileSprites,
    pos: Vec3,
    dir: Vec3,
    damage: f32,
) {
    spawn_player_rocket(
        commands, pool, assets, sprites, pos, dir, damage, 42.0, 0.25, false,
    );
}

/// Lobbed core / UGL grenade — slower, arcing slightly via reduced speed.
pub fn spawn_grenade(
    commands: &mut Commands,
    pool: &mut ProjectilePool,
    assets: &GameAssets,
    sprites: &ProjectileSprites,
    pos: Vec3,
    dir: Vec3,
    damage: f32,
) {
    let mut d = dir.normalize_or_zero();
    d.y = (d.y + 0.22).clamp(-0.4, 0.65);
    d = d.normalize_or_zero();
    spawn_player_rocket(
        commands, pool, assets, sprites, pos, d, damage, 22.0, 0.2, false,
    );
}

pub fn spawn_micro_rocket(
    commands: &mut Commands,
    pool: &mut ProjectilePool,
    assets: &GameAssets,
    sprites: &ProjectileSprites,
    pos: Vec3,
    dir: Vec3,
    damage: f32,
) {
    spawn_player_rocket(
        commands, pool, assets, sprites, pos, dir, damage, 36.0, 0.14, false,
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_player_rocket(
    commands: &mut Commands,
    pool: &mut ProjectilePool,
    assets: &GameAssets,
    sprites: &ProjectileSprites,
    pos: Vec3,
    dir: Vec3,
    damage: f32,
    speed: f32,
    size: f32,
    bfg: bool,
) {
    let (mat, scale) = if bfg {
        (sprites.bfg.clone(), Vec3::splat(size * 2.4))
    } else {
        (
            sprites.rocket.clone(),
            Vec3::new(size * 1.35, size * 2.6, 1.0),
        )
    };
    place_projectile(
        commands,
        pool,
        assets.quad.clone(),
        mat,
        Transform::from_translation(pos).with_scale(scale),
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
            trail: 0.0,
        },
    );
}

pub fn spawn_bfg(
    commands: &mut Commands,
    assets: &GameAssets,
    sprites: &ProjectileSprites,
    pos: Vec3,
    dir: Vec3,
    damage: f32,
) {
    let s = 0.95;
    commands.spawn((
        Mesh3d(assets.quad.clone()),
        MeshMaterial3d(sprites.bfg.clone()),
        Transform::from_translation(pos).with_scale(Vec3::new(s, s, 1.0)),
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
            trail: 0.0,
        },
        ProjectileBillboard,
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

#[derive(Default)]
struct ProjScratch {
    bodies: Vec<(Entity, Vec3, f32, f32)>,
    points: Vec<(Vec3, f32)>,
    grid: crate::spatial::SpatialGrid,
}

fn retire_projectile(
    commands: &mut Commands,
    pool: &mut ProjectilePool,
    entity: Entity,
    proj: &mut Projectile,
    pooled: bool,
) {
    if pooled {
        *proj = Projectile::dormant();
        commands.entity(entity).insert(Visibility::Hidden);
        pool.free.push(entity);
    } else {
        commands.entity(entity).despawn();
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn projectile_update(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    assets: Res<GameAssets>,
    mut pool: ResMut<ProjectilePool>,
    mut fx_pool: ResMut<fx::FxPool>,
    mut gore: ResMut<GoreBudget>,
    mut explosions: EventWriter<Explode>,
    mut hits: EventWriter<Hit>,
    mut player_hits: EventWriter<PlayerHit>,
    mut projectiles: Query<(
        Entity,
        &mut Transform,
        &mut Projectile,
        Option<&PooledProjectile>,
    )>,
    player: Query<&Transform, (With<Player>, Without<Projectile>)>,
    enemies: Query<(Entity, &Transform, &Enemy), Without<Projectile>>,
    props: Query<(Entity, &Transform, &Prop), (Without<Projectile>, Without<Enemy>)>,
    mut scratch: Local<ProjScratch>,
) {
    let dt = time.delta_secs();
    let ptf = player.single().ok();
    scratch.bodies.clear();
    scratch.points.clear();
    for (e, tf, en) in &enemies {
        scratch
            .bodies
            .push((e, tf.translation, en.radius, en.height));
        scratch.points.push((tf.translation, en.radius));
    }
    {
        let ProjScratch { points, grid, .. } = &mut *scratch;
        grid.build(points);
    }
    for (entity, mut tf, mut proj, pooled) in &mut projectiles {
        if proj.life <= 0.0 {
            continue;
        }
        proj.life -= dt;
        if proj.life <= 0.0 {
            retire_projectile(
                &mut commands,
                &mut pool,
                entity,
                &mut proj,
                pooled.is_some(),
            );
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
                let found = {
                    let ProjScratch { bodies, grid, .. } = &mut *scratch;
                    let mut found = None;
                    grid.for_neighbors(next, 2, |i, pos, radius| {
                        if found.is_some() {
                            return;
                        }
                        let (_, _, _, height) = bodies[i];
                        if cylinder_contains(pos, radius, height, next, 0.2) {
                            found = Some((bodies[i].0, pos + Vec3::Y * height * 0.5));
                        }
                    });
                    found
                };
                if let Some(hit) = found {
                    impact = true;
                    hit_enemy = Some(hit);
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
                    retire_projectile(
                        &mut commands,
                        &mut pool,
                        entity,
                        &mut proj,
                        pooled.is_some(),
                    );
                    impact = false;
                    break;
                }
            }
            if impact {
                break;
            }
        }
        if proj.rocket {
            proj.trail -= dt;
        }
        if proj.rocket && proj.life > 0.0 && proj.trail <= 0.0 {
            proj.trail = 0.05;
            fx::burst(
                &mut commands,
                &mut fx_pool,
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
                &mut fx_pool,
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
                        &mut fx_pool,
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
                    &mut fx_pool,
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
                    &mut fx_pool,
                    &assets,
                    &level,
                    &mut gore,
                    tf.translation,
                    impact_dir,
                    false,
                );
                fx::burst(
                    &mut commands,
                    &mut fx_pool,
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
            retire_projectile(
                &mut commands,
                &mut pool,
                entity,
                &mut proj,
                pooled.is_some(),
            );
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

fn maintain_projectiles(
    mut commands: Commands,
    assets: Res<GameAssets>,
    sprites: Res<ProjectileSprites>,
    mut pool: ResMut<ProjectilePool>,
    mut slots: Query<(&mut Visibility, &mut Projectile, &mut Transform), With<PooledProjectile>>,
) {
    if !pool.ready {
        for _ in 0..POOL_PROJECTILES {
            let entity = commands
                .spawn((
                    PooledProjectile,
                    ProjectileBillboard,
                    Mesh3d(assets.quad.clone()),
                    MeshMaterial3d(sprites.bolt_red.clone()),
                    Transform::from_xyz(0.0, -40.0, 0.0),
                    Visibility::Hidden,
                    Projectile::dormant(),
                ))
                .id();
            pool.all.push(entity);
            pool.free.push(entity);
        }
        pool.ready = true;
        pool.pending_recycle = false;
        return;
    }
    if !pool.pending_recycle {
        return;
    }
    pool.pending_recycle = false;
    for &entity in &pool.all {
        if let Ok((mut vis, mut proj, mut tf)) = slots.get_mut(entity) {
            *vis = Visibility::Hidden;
            *proj = Projectile::dormant();
            tf.translation.y = -40.0;
        }
    }
    let all = pool.all.clone();
    pool.free = all;
}

fn recycle_projectiles_on_exit(mut pool: ResMut<ProjectilePool>) {
    pool.pending_recycle = true;
}

fn projectile_billboard_face(
    cams: Query<&GlobalTransform, With<GameCamera>>,
    mut roots: Query<&mut Transform, With<ProjectileBillboard>>,
) {
    let Ok(cam) = cams.single() else {
        return;
    };
    let cam_pos = cam.translation();
    for mut tf in &mut roots {
        let to = cam_pos - tf.translation;
        if to.length_squared() < 0.0001 {
            continue;
        }
        tf.rotation = Quat::from_rotation_y(to.x.atan2(to.z));
    }
}

fn setup_projectile_sprites(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let bolt = |images: &mut Assets<Image>,
                materials: &mut Assets<StandardMaterial>,
                rgb: [u8; 3]| { sprite_mat(materials, images.add(paint_bolt(rgb))) };
    commands.insert_resource(ProjectileSprites {
        bolt_red: bolt(&mut images, &mut materials, [255, 60, 50]),
        bolt_cyan: bolt(&mut images, &mut materials, [60, 220, 255]),
        bolt_green: bolt(&mut images, &mut materials, [70, 255, 110]),
        bolt_fire: bolt(&mut images, &mut materials, [255, 140, 40]),
        bolt_magenta: bolt(&mut images, &mut materials, [255, 50, 220]),
        bolt_gold: bolt(&mut images, &mut materials, [255, 210, 60]),
        rocket: sprite_mat(&mut materials, images.add(paint_rocket())),
        bfg: sprite_mat(&mut materials, images.add(paint_bfg())),
    });
}

fn sprite_mat(
    materials: &mut Assets<StandardMaterial>,
    image: Handle<Image>,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(image),
        emissive: LinearRgba::rgb(1.2, 1.1, 0.9),
        alpha_mode: AlphaMode::Mask(0.35),
        unlit: true,
        cull_mode: None,
        reflectance: 0.0,
        perceptual_roughness: 1.0,
        ..default()
    })
}

fn paint_bolt(rgb: [u8; 3]) -> Image {
    let n = SPRITE_N;
    let mut px = vec![0u8; n * n * 4];
    let [r, g, b] = rgb;
    let core = [255, 255, 240, 255];
    let mid = [r, g, b, 255];
    let rim = [
        (r as u16 * 2 / 3) as u8,
        (g as u16 * 2 / 3) as u8,
        (b as u16 * 2 / 3) as u8,
        255,
    ];
    // Soft outer glow
    fill_ellipse(&mut px, n, 12, 11, 9, 9, rim);
    fill_ellipse(&mut px, n, 12, 11, 6, 6, mid);
    fill_ellipse(&mut px, n, 12, 11, 3, 3, core);
    // Short motion streak (reads as a flying bolt)
    fill_rect(&mut px, n, 3, 10, 7, 3, mid);
    fill_rect(&mut px, n, 1, 11, 4, 1, rim);
    nearest_sprite(px, n)
}

fn paint_rocket() -> Image {
    let n = SPRITE_N;
    let mut px = vec![0u8; n * n * 4];
    let body = [190, 175, 140, 255];
    let tip = [220, 210, 180, 255];
    let fin = [90, 85, 75, 255];
    let band = [200, 60, 40, 255];
    let flame = [255, 170, 40, 255];
    let core = [255, 240, 180, 255];
    // Nose up — upright Doom rocket billboard
    fill_rect(&mut px, n, 10, 3, 4, 12, body);
    fill_rect(&mut px, n, 11, 2, 2, 2, tip);
    fill_rect(&mut px, n, 10, 8, 4, 2, band);
    fill_rect(&mut px, n, 7, 12, 3, 4, fin);
    fill_rect(&mut px, n, 14, 12, 3, 4, fin);
    fill_rect(&mut px, n, 10, 15, 4, 3, flame);
    fill_rect(&mut px, n, 11, 18, 2, 3, core);
    nearest_sprite(px, n)
}

fn paint_bfg() -> Image {
    let n = SPRITE_N;
    let mut px = vec![0u8; n * n * 4];
    let outer = [30, 140, 70, 255];
    let mid = [60, 230, 110, 255];
    let core = [210, 255, 200, 255];
    fill_ellipse(&mut px, n, 12, 12, 10, 10, outer);
    fill_ellipse(&mut px, n, 12, 12, 7, 7, mid);
    fill_ellipse(&mut px, n, 12, 12, 3, 3, core);
    // Corona ticks
    for (x, y) in [
        (12, 1),
        (12, 22),
        (1, 12),
        (22, 12),
        (4, 4),
        (19, 4),
        (4, 19),
        (19, 19),
    ] {
        put(&mut px, n, x, y, mid);
    }
    nearest_sprite(px, n)
}

fn nearest_sprite(px: Vec<u8>, n: usize) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: n as u32,
            height: n as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        px,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        mipmap_filter: ImageFilterMode::Nearest,
        ..default()
    });
    img
}

fn put(px: &mut [u8], n: usize, x: i32, y: i32, rgba: [u8; 4]) {
    if (0..n as i32).contains(&x) && (0..n as i32).contains(&y) {
        let i = ((y as usize) * n + x as usize) * 4;
        px[i..i + 4].copy_from_slice(&rgba);
    }
}

fn fill_rect(px: &mut [u8], n: usize, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
    for yy in y..y + h {
        for xx in x..x + w {
            put(px, n, xx, yy, rgba);
        }
    }
}

fn fill_ellipse(px: &mut [u8], n: usize, cx: i32, cy: i32, rx: i32, ry: i32, rgba: [u8; 4]) {
    let rx2 = (rx * rx).max(1) as f32;
    let ry2 = (ry * ry).max(1) as f32;
    for yy in (cy - ry)..=(cy + ry) {
        for xx in (cx - rx)..=(cx + rx) {
            let dx = (xx - cx) as f32;
            let dy = (yy - cy) as f32;
            if dx * dx / rx2 + dy * dy / ry2 <= 1.0 {
                put(px, n, xx, yy, rgba);
            }
        }
    }
}

pub struct ProjectilePlugin;

impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ProjectilePool>()
            .add_systems(Startup, setup_projectile_sprites)
            .add_systems(Update, maintain_projectiles.in_set(Boot::Recycle))
            .add_systems(OnExit(AppState::Run), recycle_projectiles_on_exit)
            .add_systems(Update, projectile_update.in_set(Sim::Combat))
            .add_systems(Update, resolve_explosions.in_set(Sim::Resolve))
            .add_systems(Update, projectile_billboard_face.in_set(Sim::Fx));
    }
}
