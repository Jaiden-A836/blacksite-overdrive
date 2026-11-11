//! Fixed pools of particle, tracer and decal entities. Slots are recycled
//! instead of spawned and despawned, which keeps archetype churn out of combat.

use std::collections::VecDeque;

use bevy::prelude::*;

use super::emit::Fx;
use crate::assets::GameAssets;
use crate::level::Level;

pub(super) const MAX_SURFACE_DECALS: usize = 72;
const MAX_PARTICLES: usize = 110;
const MAX_TRACERS: usize = 64;
/// Parked slots wait below the floor so they never flash into view.
const PARKED_Y: f32 = -40.0;
pub(super) const TRACER_LIFE: f32 = 0.11;

/// Live surface decals, oldest first, so the oldest can be reused when full.
#[derive(Resource, Default)]
pub struct GoreBudget {
    pub decals: VecDeque<Entity>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DecalMark {
    Blood,
    Arterial,
    Scorch,
    Bullet,
}

impl DecalMark {
    pub(super) fn thickness(self) -> f32 {
        match self {
            Self::Bullet => 0.02,
            Self::Scorch => 0.025,
            Self::Blood | Self::Arterial => 0.035,
        }
    }

    pub(super) fn lifetime(self) -> f32 {
        match self {
            Self::Bullet | Self::Scorch => 90.0,
            Self::Arterial => 48.0,
            Self::Blood => 70.0,
        }
    }
}

#[derive(Component)]
pub(super) struct Decal {
    pub life: f32,
    pub mark: DecalMark,
}

#[derive(Component)]
pub(super) struct Particle {
    pub vel: Vec3,
    pub life: f32,
    pub max: f32,
    pub gravity: f32,
    pub size: f32,
    pub bounce: bool,
    /// Blood-drip cooldown. Negative means this particle does not drip.
    pub drip: f32,
}

impl Particle {
    fn inactive() -> Self {
        Self {
            vel: Vec3::ZERO,
            life: 0.0,
            max: 0.0,
            gravity: 0.0,
            size: 0.0,
            bounce: false,
            drip: -1.0,
        }
    }
}

#[derive(Component)]
pub(super) struct Tracer {
    pub life: f32,
    pub width: f32,
}

#[derive(Resource, Default)]
pub struct FxPool {
    pub pending_recycle: bool,
    ready: bool,
    particles: Vec<Entity>,
    pub(super) particle_free: Vec<Entity>,
    tracers: Vec<Entity>,
    pub(super) tracer_free: Vec<Entity>,
    decals: Vec<Entity>,
    pub(super) decal_free: Vec<Entity>,
}

impl FxPool {
    fn release_particle(&mut self, commands: &mut Commands, entity: Entity, p: &mut Particle) {
        p.life = 0.0;
        commands.entity(entity).insert(Visibility::Hidden);
        self.particle_free.push(entity);
    }
}

fn spawn_slots<B: Bundle>(
    commands: &mut Commands,
    assets: &GameAssets,
    material: &Handle<StandardMaterial>,
    count: usize,
    component: impl Fn() -> B,
) -> Vec<Entity> {
    (0..count)
        .map(|_| {
            commands
                .spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_xyz(0.0, PARKED_Y, 0.0),
                    Visibility::Hidden,
                    component(),
                ))
                .id()
        })
        .collect()
}

/// Builds the pools on first use, then parks every slot whenever a recycle is requested.
#[allow(clippy::type_complexity)]
pub(super) fn maintain_fx_pool(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut pool: ResMut<FxPool>,
    mut slots: Query<(
        &mut Visibility,
        &mut Transform,
        AnyOf<(&mut Particle, &mut Tracer, &mut Decal)>,
    )>,
) {
    if !pool.ready {
        pool.particles = spawn_slots(
            &mut commands,
            &assets,
            &assets.spark,
            MAX_PARTICLES,
            Particle::inactive,
        );
        pool.tracers = spawn_slots(&mut commands, &assets, &assets.spark, MAX_TRACERS, || {
            Tracer {
                life: 0.0,
                width: 0.03,
            }
        });
        pool.decals = spawn_slots(
            &mut commands,
            &assets,
            &assets.blood_pool,
            MAX_SURFACE_DECALS,
            || Decal {
                life: 0.0,
                mark: DecalMark::Blood,
            },
        );
        pool.ready = true;
    } else if pool.pending_recycle {
        for (mut vis, mut tf, (particle, tracer, decal)) in &mut slots {
            *vis = Visibility::Hidden;
            tf.translation.y = PARKED_Y;
            if let Some(mut p) = particle {
                *p = Particle::inactive();
            }
            if let Some(mut t) = tracer {
                t.life = 0.0;
            }
            if let Some(mut d) = decal {
                d.life = 0.0;
            }
        }
    } else {
        return;
    }
    pool.pending_recycle = false;
    pool.particle_free = pool.particles.clone();
    pool.tracer_free = pool.tracers.clone();
    pool.decal_free = pool.decals.clone();
}

pub(super) fn recycle_fx_on_exit(mut pool: ResMut<FxPool>, mut budget: ResMut<GoreBudget>) {
    pool.pending_recycle = true;
    budget.decals.clear();
}

pub(super) fn update_decals(
    mut commands: Commands,
    time: Res<Time>,
    mut pool: ResMut<FxPool>,
    mut budget: ResMut<GoreBudget>,
    mut decals: Query<(Entity, &mut Transform, &mut Decal)>,
) {
    let dt = time.delta_secs();
    for (entity, mut tf, mut decal) in &mut decals {
        if decal.life <= 0.0 {
            continue;
        }
        decal.life -= dt;
        if decal.life <= 0.0 {
            decal.life = 0.0;
            commands.entity(entity).insert(Visibility::Hidden);
            pool.decal_free.push(entity);
            budget.decals.retain(|&e| e != entity);
        } else if decal.life < 5.0 {
            // Sink into the surface over the last few seconds.
            tf.scale.y = decal.mark.thickness() * (decal.life / 5.0).max(0.12);
        }
    }
}

pub(super) fn update_particles(
    time: Res<Time>,
    level: Option<Res<Level>>,
    mut fx: Fx,
    mut particles: Query<(Entity, &mut Transform, &mut Particle)>,
) {
    let dt = time.delta_secs();
    for (entity, mut tf, mut p) in &mut particles {
        if p.life <= 0.0 {
            continue;
        }
        p.life -= dt;
        if p.life <= 0.0 {
            fx.release_particle(entity, &mut p);
            continue;
        }
        if p.drip > 0.0 {
            p.drip = (p.drip - dt).max(0.0);
        }
        p.vel.y -= p.gravity * dt;
        let next = tf.translation + p.vel * dt;
        if let Some(level) = level.as_deref() {
            if next.y < 0.05 {
                if !p.bounce {
                    fx.release_particle(entity, &mut p);
                    continue;
                }
                tf.translation.y = 0.05;
                p.vel.y = p.vel.y.abs() * 0.35;
                p.vel.x *= 0.7;
                p.vel.z *= 0.7;
                if p.drip == 0.0 && fx.decal_room() {
                    p.drip = 0.28;
                    let size = (p.size * 2.2).clamp(0.18, 0.7);
                    fx.surface_decal(level, tf.translation, p.vel, DecalMark::Blood, size);
                }
                continue;
            }
            if level.point_solid(next) {
                p.vel.x *= -0.3;
                p.vel.z *= -0.3;
                p.vel.y *= 0.5;
                if p.drip == 0.0 && fx.decal_room() {
                    p.drip = 0.24;
                    let size = (p.size * 1.8).clamp(0.15, 0.55);
                    fx.surface_decal(level, tf.translation, p.vel, DecalMark::Arterial, size);
                }
                continue;
            }
        }
        tf.translation = next;
        let fade = (p.life / p.max.max(0.001)).clamp(0.0, 1.0).sqrt();
        tf.scale = Vec3::splat(p.size * fade);
    }
}

pub(super) fn update_tracers(
    mut commands: Commands,
    time: Res<Time>,
    mut pool: ResMut<FxPool>,
    mut tracers: Query<(Entity, &mut Transform, &mut Tracer)>,
) {
    let dt = time.delta_secs();
    for (entity, mut tf, mut tracer) in &mut tracers {
        if tracer.life <= 0.0 {
            continue;
        }
        tracer.life -= dt;
        if tracer.life <= 0.0 {
            tracer.life = 0.0;
            commands.entity(entity).insert(Visibility::Hidden);
            pool.tracer_free.push(entity);
            continue;
        }
        let width = tracer.width * tracer.life / TRACER_LIFE;
        tf.scale.x = width;
        tf.scale.y = width;
    }
}

impl Fx<'_, '_> {
    fn release_particle(&mut self, entity: Entity, particle: &mut Particle) {
        self.pool
            .release_particle(&mut self.commands, entity, particle);
    }

    fn decal_room(&self) -> bool {
        self.gore.decals.len() < MAX_SURFACE_DECALS
    }
}
