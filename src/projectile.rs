//! Rockets, enemy bolts and explosion damage.
//!
//! Projectiles render as Doom-style upright billboard sprites and are drawn
//! from a fixed pool; overflow shots fall back to ordinary spawns.

mod explosion;
mod sprites;

pub use sprites::{Bolt, ProjectileSprites};

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::core::{
    AppState, Boot, Explode, Hit, HitKind, LevelEntity, Player, PlayerHit, Sim, PLAYER_RADIUS,
};
use crate::enemy::Enemy;
use crate::fx::Fx;
use crate::level::Level;
use crate::props::Prop;
use crate::spatial::SpatialGrid;
use crate::sprite::Billboard;

const POOL_PROJECTILES: usize = 80;
const PARKED_Y: f32 = -40.0;
/// Collision sub-steps per frame so fast shots do not tunnel through targets.
const SUBSTEPS: u32 = 3;

#[derive(Component)]
struct PooledProjectile;

#[derive(Resource, Default)]
pub struct ProjectilePool {
    pub pending_recycle: bool,
    ready: bool,
    all: Vec<Entity>,
    free: Vec<Entity>,
}

#[derive(Component)]
pub struct Projectile {
    pub vel: Vec3,
    pub damage: f32,
    pub from_player: bool,
    pub life: f32,
    /// Explodes on impact instead of dealing a direct hit.
    pub rocket: bool,
    pub bfg: bool,
    pub size: f32,
    /// Large bolts that can be fist-parried back at enemies.
    pub parryable: bool,
    /// Was returned by a player parry — kills count as style Parry.
    pub parried: bool,
    trail: f32,
}

impl Default for Projectile {
    /// A dormant pool slot.
    fn default() -> Self {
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

/// Spawns projectiles, reusing pooled entities where possible.
#[derive(SystemParam)]
pub struct Projectiles<'w, 's> {
    commands: Commands<'w, 's>,
    pool: ResMut<'w, ProjectilePool>,
    assets: Res<'w, GameAssets>,
    sprites: Res<'w, ProjectileSprites>,
}

impl Projectiles<'_, '_> {
    fn place(&mut self, material: Handle<StandardMaterial>, at: Transform, projectile: Projectile) {
        let visual = (
            Mesh3d(self.assets.quad.clone()),
            MeshMaterial3d(material),
            at,
            projectile,
        );
        match self.pool.free.pop() {
            Some(entity) => {
                self.commands
                    .entity(entity)
                    .insert((visual, Visibility::Inherited));
            }
            None => {
                self.commands.spawn((visual, Billboard, LevelEntity));
            }
        }
    }

    /// Enemy shot. Set `parryable` for heavy bolts the fist can deflect.
    pub fn enemy_bolt(
        &mut self,
        pos: Vec3,
        vel: Vec3,
        damage: f32,
        size: f32,
        bolt: Bolt,
        parryable: bool,
    ) {
        let scale = size * 2.2;
        self.place(
            self.sprites.bolt(bolt),
            Transform::from_translation(pos).with_scale(Vec3::new(scale, scale, 1.0)),
            Projectile {
                vel,
                damage,
                from_player: false,
                life: 4.5,
                size,
                parryable,
                ..default()
            },
        );
    }

    fn player_rocket(&mut self, pos: Vec3, dir: Vec3, damage: f32, speed: f32, size: f32) {
        self.place(
            self.sprites.rocket.clone(),
            Transform::from_translation(pos).with_scale(Vec3::new(size * 1.35, size * 2.6, 1.0)),
            Projectile {
                vel: dir * speed,
                damage,
                life: 4.0,
                rocket: true,
                size,
                ..default()
            },
        );
    }

    pub fn rocket(&mut self, pos: Vec3, dir: Vec3, damage: f32) {
        self.player_rocket(pos, dir, damage, 42.0, 0.25);
    }

    pub fn micro_rocket(&mut self, pos: Vec3, dir: Vec3, damage: f32) {
        self.player_rocket(pos, dir, damage, 36.0, 0.14);
    }

    /// Launched grenade: slower than a rocket and lofted upward.
    pub fn grenade(&mut self, pos: Vec3, dir: Vec3, damage: f32) {
        let mut dir = dir.normalize_or_zero();
        dir.y = (dir.y + 0.22).clamp(-0.4, 0.65);
        self.player_rocket(pos, dir.normalize_or_zero(), damage, 22.0, 0.2);
    }

    /// The BFG orb carries its own light, so it is never pooled.
    pub fn bfg(&mut self, pos: Vec3, dir: Vec3, damage: f32) {
        self.commands.spawn((
            Mesh3d(self.assets.quad.clone()),
            MeshMaterial3d(self.sprites.bfg.clone()),
            Transform::from_translation(pos).with_scale(Vec3::new(0.95, 0.95, 1.0)),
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
                life: 5.0,
                rocket: true,
                bfg: true,
                size: 0.55,
                ..default()
            },
            Billboard,
            LevelEntity,
        ));
    }
}

/// Is `p` inside an upright cylinder (grown by `pad`) standing on `base`?
pub fn cylinder_contains(base: Vec3, radius: f32, height: f32, p: Vec3, pad: f32) -> bool {
    let dx = p.x - base.x;
    let dz = p.z - base.z;
    dx * dx + dz * dz < (radius + pad) * (radius + pad)
        && p.y > base.y - pad
        && p.y < base.y + height + pad
}

#[derive(Default)]
struct Scratch {
    /// Enemy entity and height, indexed like `points`.
    bodies: Vec<(Entity, f32)>,
    points: Vec<(Vec3, f32)>,
    grid: SpatialGrid,
}

enum Impact {
    World,
    Enemy(Entity, Vec3),
    Prop(Entity, Vec3),
    Player,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn projectile_update(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    assets: Res<GameAssets>,
    mut pool: ResMut<ProjectilePool>,
    mut fx: Fx,
    mut explosions: EventWriter<Explode>,
    mut hits: EventWriter<Hit>,
    mut player_hits: EventWriter<PlayerHit>,
    mut projectiles: Query<(
        Entity,
        &mut Transform,
        &mut Projectile,
        Has<PooledProjectile>,
    )>,
    player: Query<&Transform, (With<Player>, Without<Projectile>)>,
    enemies: Query<(Entity, &Transform, &Enemy), Without<Projectile>>,
    props: Query<(Entity, &Transform, &Prop), (Without<Projectile>, Without<Enemy>)>,
    mut scratch: Local<Scratch>,
) {
    let dt = time.delta_secs();
    let player_pos = player.single().ok().map(|tf| tf.translation);
    let Scratch {
        bodies,
        points,
        grid,
    } = &mut *scratch;
    bodies.clear();
    points.clear();
    for (entity, tf, enemy) in &enemies {
        bodies.push((entity, enemy.height));
        points.push((tf.translation, enemy.radius));
    }
    grid.build(points);

    for (entity, mut tf, mut proj, pooled) in &mut projectiles {
        if proj.life <= 0.0 {
            continue;
        }
        proj.life -= dt;
        let step = proj.vel * dt / SUBSTEPS as f32;
        let mut impact = None;
        if proj.life > 0.0 {
            for _ in 0..SUBSTEPS {
                let next = tf.translation + step;
                if level.point_solid(next) {
                    impact = Some(Impact::World);
                    break;
                }
                tf.translation = next;
                if proj.from_player {
                    grid.for_neighbors(next, 2, |i, pos, radius| {
                        let (enemy, height) = bodies[i];
                        if impact.is_none() && cylinder_contains(pos, radius, height, next, 0.2) {
                            impact = Some(Impact::Enemy(enemy, pos + Vec3::Y * height * 0.5));
                        }
                    });
                    if impact.is_none() {
                        impact = props.iter().find_map(|(prop, ptf, p)| {
                            let base = ptf.translation - Vec3::Y * p.height * 0.5;
                            cylinder_contains(base, p.radius, p.height, next, 0.15)
                                .then_some(Impact::Prop(prop, ptf.translation))
                        });
                    }
                } else if player_pos
                    .is_some_and(|p| cylinder_contains(p, PLAYER_RADIUS, 1.75, next, proj.size))
                {
                    impact = Some(Impact::Player);
                }
                if impact.is_some() {
                    break;
                }
            }
        }

        if proj.rocket && proj.life > 0.0 {
            proj.trail -= dt;
            if proj.trail <= 0.0 {
                proj.trail = 0.05;
                let back = -proj.vel.normalize_or_zero();
                fx.burst(
                    &assets.smoke,
                    tf.translation,
                    back,
                    1,
                    2.0,
                    0.28,
                    0.6,
                    -0.5,
                    false,
                );
                fx.burst(
                    &assets.fire,
                    tf.translation,
                    back,
                    1,
                    3.0,
                    0.18,
                    0.25,
                    0.0,
                    false,
                );
            }
        }

        if proj.life > 0.0 && impact.is_none() {
            continue;
        }
        let dir = proj.vel.normalize_or_zero();
        let pos = tf.translation;
        let hit_kind = if proj.parried {
            HitKind::Parry
        } else {
            HitKind::Bullet
        };
        match impact {
            Some(Impact::Player) => {
                player_hits.write(PlayerHit {
                    damage: proj.damage,
                    from: pos - step * 3.0,
                    knock: 0.0,
                });
            }
            Some(ref hit) if proj.rocket => {
                let (radius, force) = if proj.bfg { (11.0, 36.0) } else { (5.8, 24.0) };
                let blast = pos - dir * 0.2;
                explosions.write(Explode {
                    pos: blast,
                    radius,
                    damage: proj.damage,
                    by_player: true,
                    force,
                });
                if matches!(hit, Impact::World) {
                    fx.impact_decal(&level, blast, dir, true);
                }
            }
            Some(Impact::Enemy(target, point)) => {
                hits.write(Hit {
                    target,
                    damage: proj.damage,
                    dir,
                    knockback: if proj.parried { 18.0 } else { 6.0 },
                    headshot: false,
                    point,
                    kind: hit_kind,
                });
                fx.burst(&assets.red, point, Vec3::Y, 5, 4.0, 0.08, 0.3, 6.0, false);
            }
            Some(Impact::Prop(target, point)) => {
                hits.write(Hit {
                    target,
                    damage: proj.damage,
                    dir,
                    knockback: 10.0,
                    headshot: false,
                    point,
                    kind: hit_kind,
                });
            }
            Some(Impact::World) => {
                fx.impact_decal(&level, pos, dir, false);
                fx.burst(&assets.debris, pos, -dir, 5, 4.0, 0.06, 0.28, 8.0, false);
            }
            None => {}
        }
        if pooled {
            *proj = Projectile::default();
            commands.entity(entity).insert(Visibility::Hidden);
            pool.free.push(entity);
        } else {
            commands.entity(entity).despawn();
        }
    }
}

/// Builds the pool on first use, then parks every slot whenever a recycle is requested.
fn maintain_projectiles(
    mut commands: Commands,
    assets: Res<GameAssets>,
    sprites: Res<ProjectileSprites>,
    mut pool: ResMut<ProjectilePool>,
    mut slots: Query<(&mut Visibility, &mut Projectile, &mut Transform), With<PooledProjectile>>,
) {
    if !pool.ready {
        pool.all = (0..POOL_PROJECTILES)
            .map(|_| {
                commands
                    .spawn((
                        PooledProjectile,
                        Billboard,
                        Mesh3d(assets.quad.clone()),
                        MeshMaterial3d(sprites.bolt(Bolt::Red)),
                        Transform::from_xyz(0.0, PARKED_Y, 0.0),
                        Visibility::Hidden,
                        Projectile::default(),
                    ))
                    .id()
            })
            .collect();
        pool.ready = true;
    } else if pool.pending_recycle {
        for (mut vis, mut proj, mut tf) in &mut slots {
            *vis = Visibility::Hidden;
            *proj = Projectile::default();
            tf.translation.y = PARKED_Y;
        }
    } else {
        return;
    }
    pool.pending_recycle = false;
    pool.free = pool.all.clone();
}

fn recycle_projectiles_on_exit(mut pool: ResMut<ProjectilePool>) {
    pool.pending_recycle = true;
}

pub struct ProjectilePlugin;

impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ProjectilePool>()
            .add_systems(Startup, sprites::setup_projectile_sprites)
            .add_systems(Update, maintain_projectiles.in_set(Boot::Recycle))
            .add_systems(OnExit(AppState::Run), recycle_projectiles_on_exit)
            .add_systems(Update, projectile_update.in_set(Sim::Combat))
            .add_systems(Update, explosion::resolve_explosions.in_set(Sim::Resolve));
    }
}
