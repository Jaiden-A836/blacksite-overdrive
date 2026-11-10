//! Particles, tracers, shockwaves, kill feedback, gore and screen FX.

use std::collections::VecDeque;

use bevy::core_pipeline::bloom::Bloom;
use bevy::prelude::*;
use bevy::time::{Real, Virtual};
use rand::Rng;

use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{
    horizontal, AppState, Boot, CameraFx, Explode, HitKind, LevelEntity, PlaySfx, Player, Sim,
};
use crate::level::Level;

const MAX_SURFACE_DECALS: usize = 72;
const MAX_PARTICLES: usize = 110;
const MAX_TRACERS: usize = 64;
const MAX_FLASH_LIGHTS: usize = 6;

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

#[derive(Component)]
pub struct BloodDecal {
    pub life: f32,
    pub mark: DecalMark,
}

#[derive(Component)]
pub struct Particle {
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
struct PooledParticle;

#[derive(Component)]
struct PooledTracer;

#[derive(Component)]
struct PooledDecal;

/// Fixed pools for particles, tracers and decals. Slot reuse avoids spawn/despawn churn.
#[derive(Resource, Default)]
pub struct FxPool {
    pub pending_recycle: bool,
    ready: bool,
    particles: Vec<Entity>,
    particle_free: Vec<Entity>,
    tracers: Vec<Entity>,
    tracer_free: Vec<Entity>,
    decals: Vec<Entity>,
    decal_free: Vec<Entity>,
}

#[derive(Component)]
pub struct Tracer {
    pub life: f32,
    pub max: f32,
    pub width: f32,
}

#[derive(Component)]
pub struct TimedLight {
    pub life: f32,
    pub max: f32,
    pub peak: f32,
}

#[derive(Component)]
pub struct Fireball {
    pub life: f32,
    pub max: f32,
    pub radius: f32,
}

#[derive(Component)]
pub struct Shockwave {
    pub life: f32,
    pub max: f32,
    pub radius: f32,
}

#[derive(Clone, Copy)]
pub enum KillFxKind {
    Normal,
    Headshot,
    Explosive,
    Finisher,
}

impl CameraFx {
    pub fn say(&mut self, text: impl Into<String>) {
        self.banner = text.into();
        self.banner_t = 1.6;
    }

    pub fn shake(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).min(1.0);
    }

    pub fn punch(&mut self, shake: f32, fov: f32) {
        self.shake(shake);
        self.fov_kick = (self.fov_kick + fov).min(28.0);
    }

    pub fn kill_hit(&mut self, kind: KillFxKind) {
        match kind {
            KillFxKind::Normal => {
                self.punch(0.28, 4.0);
                self.kill_flash = self.kill_flash.max(0.55);
                self.bloom_boost = self.bloom_boost.max(0.45);
            }
            KillFxKind::Headshot => {
                self.punch(0.38, 6.0);
                self.kill_flash = self.kill_flash.max(0.75);
                self.bloom_boost = self.bloom_boost.max(0.7);
                self.hitstop = self.hitstop.max(0.045);
            }
            KillFxKind::Explosive => {
                self.punch(0.55, 8.0);
                self.kill_flash = self.kill_flash.max(0.85);
                self.bloom_boost = self.bloom_boost.max(0.9);
            }
            KillFxKind::Finisher => {
                self.punch(0.7, 12.0);
                self.kill_flash = self.kill_flash.max(1.0);
                self.bloom_boost = self.bloom_boost.max(1.2);
                self.hitstop = self.hitstop.max(0.11);
            }
        }
    }
}

pub fn random_dir(rng: &mut impl Rng) -> Vec3 {
    loop {
        let v = Vec3::new(
            rng.gen_range(-1.0..1.0),
            rng.gen_range(-1.0..1.0),
            rng.gen_range(-1.0..1.0),
        );
        let l = v.length_squared();
        if l > 0.01 && l <= 1.0 {
            return v / l.sqrt();
        }
    }
}

/// Spray of small cubes from a point. `dir` biases the spray, `spread` 0..1 controls randomness.
#[allow(clippy::too_many_arguments)]
fn emit_particle(
    commands: &mut Commands,
    pool: &mut FxPool,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    transform: Transform,
    particle: Particle,
) {
    let Some(entity) = pool.particle_free.pop() else {
        return;
    };
    commands.entity(entity).insert((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        transform,
        particle,
        Visibility::Inherited,
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn burst(
    commands: &mut Commands,
    pool: &mut FxPool,
    assets: &GameAssets,
    material: &Handle<StandardMaterial>,
    pos: Vec3,
    dir: Vec3,
    count: usize,
    speed: f32,
    size: f32,
    life: f32,
    gravity: f32,
    bounce: bool,
) {
    let mut rng = rand::thread_rng();
    for _ in 0..count {
        let v = (dir * 0.6 + random_dir(&mut rng)).normalize_or_zero()
            * speed
            * rng.gen_range(0.3..1.0);
        let s = size * rng.gen_range(0.6..1.4);
        let l = life * rng.gen_range(0.6..1.2);
        emit_particle(
            commands,
            pool,
            assets.cube.clone(),
            material.clone(),
            Transform::from_translation(pos).with_scale(Vec3::splat(s)),
            Particle {
                vel: v,
                life: l,
                max: l,
                gravity,
                size: s,
                bounce,
                drip: -1.0,
            },
        );
    }
}

pub fn spawn_tracer(
    commands: &mut Commands,
    pool: &mut FxPool,
    assets: &GameAssets,
    from: Vec3,
    to: Vec3,
    width: f32,
    material: &Handle<StandardMaterial>,
) {
    let len = from.distance(to);
    if len < 0.2 {
        return;
    }
    let Some(entity) = pool.tracer_free.pop() else {
        return;
    };
    let transform = Transform::from_translation((from + to) * 0.5)
        .looking_at(to, Vec3::Y)
        .with_scale(Vec3::new(width, width, len));
    commands.entity(entity).insert((
        Mesh3d(assets.cube.clone()),
        MeshMaterial3d(material.clone()),
        transform,
        Tracer {
            life: 0.11,
            max: 0.11,
            width,
        },
        Visibility::Inherited,
    ));
}

pub fn flash_light(
    commands: &mut Commands,
    pos: Vec3,
    color: Color,
    peak: f32,
    life: f32,
    range: f32,
) {
    commands.spawn((
        PointLight {
            color,
            intensity: peak,
            range,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_translation(pos),
        TimedLight {
            life,
            max: life,
            peak,
        },
        LevelEntity,
    ));
}

pub fn spawn_fireball(commands: &mut Commands, assets: &GameAssets, pos: Vec3, radius: f32) {
    for (mat, scale) in [(assets.fire.clone(), 1.0), (assets.spark.clone(), 0.6)] {
        commands.spawn((
            Mesh3d(assets.sphere.clone()),
            MeshMaterial3d(mat),
            Transform::from_translation(pos).with_scale(Vec3::splat(0.1)),
            Fireball {
                life: 0.45,
                max: 0.45,
                radius: radius * scale,
            },
            LevelEntity,
        ));
    }
}

pub fn spawn_shockwave(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec3,
    radius: f32,
    material: &Handle<StandardMaterial>,
) {
    commands.spawn((
        Mesh3d(assets.cylinder.clone()),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(pos + Vec3::Y * 0.15).with_scale(Vec3::new(0.2, 0.04, 0.2)),
        Shockwave {
            life: 0.28,
            max: 0.28,
            radius,
        },
        LevelEntity,
    ));
}

/// Horizontal ring of debris cubes blasting outward.
#[allow(clippy::too_many_arguments)]
pub fn ring_burst(
    commands: &mut Commands,
    pool: &mut FxPool,
    assets: &GameAssets,
    material: &Handle<StandardMaterial>,
    pos: Vec3,
    count: usize,
    speed: f32,
    size: f32,
) {
    let mut rng = rand::thread_rng();
    for i in 0..count {
        let a = (i as f32 / count as f32) * std::f32::consts::TAU + rng.gen_range(-0.1..0.1);
        let dir = Vec3::new(a.cos(), rng.gen_range(0.05..0.35), a.sin());
        let v = dir.normalize() * speed * rng.gen_range(0.7..1.2);
        let s = size * rng.gen_range(0.7..1.3);
        let l = rng.gen_range(0.35..0.7);
        emit_particle(
            commands,
            pool,
            assets.cube.clone(),
            material.clone(),
            Transform::from_translation(pos + Vec3::Y * 0.4).with_scale(Vec3::splat(s)),
            Particle {
                vel: v,
                life: l,
                max: l,
                gravity: 10.0,
                size: s,
                bounce: true,
                drip: -1.0,
            },
        );
    }
}

/// Full kill spectacle: shockwave, gibs, sparks, flash.
#[allow(clippy::too_many_arguments)]
pub fn kill_burst(
    commands: &mut Commands,
    pool: &mut FxPool,
    assets: &GameAssets,
    level: &Level,
    budget: &mut GoreBudget,
    pos: Vec3,
    dir: Vec3,
    kind: KillFxKind,
) {
    let (blood_n, spark_n, radius, light_peak, mat) = match kind {
        KillFxKind::Normal => (8, 4, 2.4, 500_000.0, &assets.spark),
        KillFxKind::Headshot => (12, 6, 2.9, 750_000.0, &assets.gold),
        KillFxKind::Explosive => (14, 8, 3.8, 950_000.0, &assets.fire),
        KillFxKind::Finisher => (16, 9, 4.4, 1_100_000.0, &assets.magenta),
    };
    spawn_shockwave(commands, assets, pos, radius, mat);
    flash_light(
        commands,
        pos + Vec3::Y * 0.8,
        match kind {
            KillFxKind::Finisher => Color::srgb(1.0, 0.2, 0.9),
            KillFxKind::Headshot => Color::srgb(1.0, 0.85, 0.3),
            KillFxKind::Explosive => Color::srgb(1.0, 0.45, 0.1),
            KillFxKind::Normal => Color::srgb(1.0, 0.55, 0.35),
        },
        light_peak,
        0.22,
        radius * 3.5,
    );
    gore_burst(
        commands,
        pool,
        assets,
        level,
        budget,
        pos,
        dir,
        blood_n
            + if matches!(kind, KillFxKind::Finisher | KillFxKind::Explosive) {
                4
            } else {
                2
            },
    );
    arterial_spray(
        commands,
        pool,
        assets,
        level,
        budget,
        pos + Vec3::Y * 1.1,
        dir,
        match kind {
            KillFxKind::Finisher | KillFxKind::Headshot => 6,
            KillFxKind::Explosive => 5,
            KillFxKind::Normal => 3,
        },
    );
    burst(
        commands,
        pool,
        assets,
        &assets.arterial,
        pos + Vec3::Y * 0.9,
        dir,
        blood_n,
        12.0,
        0.2,
        1.15,
        18.0,
        true,
    );
    burst(
        commands,
        pool,
        assets,
        mat,
        pos + Vec3::Y * 1.0,
        Vec3::Y,
        spark_n,
        12.0,
        0.12,
        0.6,
        8.0,
        false,
    );
    ring_burst(
        commands,
        pool,
        assets,
        &assets.debris,
        pos,
        if matches!(kind, KillFxKind::Finisher | KillFxKind::Explosive) {
            7
        } else {
            4
        },
        10.0,
        0.16,
    );
    if matches!(kind, KillFxKind::Explosive | KillFxKind::Finisher) {
        spawn_surface_decal(
            commands,
            pool,
            assets,
            level,
            budget,
            pos,
            Vec3::Y,
            DecalMark::Scorch,
            radius * 0.55,
        );
    }
    if matches!(kind, KillFxKind::Finisher | KillFxKind::Headshot) {
        burst(
            commands,
            pool,
            assets,
            &assets.magenta,
            pos + Vec3::Y,
            -dir,
            5,
            9.0,
            0.14,
            0.65,
            6.0,
            false,
        );
        spawn_fireball(commands, assets, pos + Vec3::Y * 0.6, 1.1);
    }
}

pub fn impact_sparks(
    commands: &mut Commands,
    pool: &mut FxPool,
    assets: &GameAssets,
    pos: Vec3,
    dir: Vec3,
    headshot: bool,
) {
    burst(
        commands,
        pool,
        assets,
        if headshot {
            &assets.gold
        } else {
            &assets.spark
        },
        pos,
        -dir,
        if headshot { 12 } else { 6 },
        if headshot { 8.5 } else { 5.5 },
        0.08,
        0.4,
        10.0,
        false,
    );
    if headshot {
        flash_light(
            commands,
            pos,
            Color::srgb(1.0, 0.9, 0.4),
            700_000.0,
            0.08,
            3.5,
        );
        burst(
            commands,
            pool,
            assets,
            &assets.arterial,
            pos,
            -dir,
            4,
            9.0,
            0.1,
            0.45,
            14.0,
            true,
        );
    }
}

fn decal_material(assets: &GameAssets, mark: DecalMark) -> Handle<StandardMaterial> {
    match mark {
        DecalMark::Blood => assets.blood_pool.clone(),
        DecalMark::Arterial => assets.arterial.clone(),
        DecalMark::Scorch => assets.scorch.clone(),
        DecalMark::Bullet => assets.bullet_hole.clone(),
    }
}

fn alloc_decal(pool: &mut FxPool, budget: &mut GoreBudget) -> Option<Entity> {
    if budget.decals.len() >= MAX_SURFACE_DECALS {
        budget.decals.pop_front()
    } else {
        pool.decal_free.pop()
    }
}

/// Project a smear/mark onto nearby floor or wall geometry.
#[allow(clippy::too_many_arguments)]
pub fn spawn_surface_decal(
    commands: &mut Commands,
    pool: &mut FxPool,
    assets: &GameAssets,
    level: &Level,
    budget: &mut GoreBudget,
    pos: Vec3,
    dir: Vec3,
    mark: DecalMark,
    size: f32,
) {
    let mut rng = rand::thread_rng();
    let mut hit = pos;
    let normal;
    let down = level.ray(pos + Vec3::Y * 0.25, Vec3::NEG_Y, 4.0);
    if down < 3.9 {
        hit = pos + Vec3::Y * 0.25 + Vec3::NEG_Y * down;
        normal = Vec3::Y;
    } else {
        let along = horizontal(dir).normalize_or_zero();
        let along = if along == Vec3::ZERO { Vec3::X } else { along };
        let wall = level.ray(pos, along, 3.0);
        if wall < 2.9 {
            hit = pos + along * wall;
            normal = -along;
        } else {
            hit.y = 0.02;
            normal = Vec3::Y;
        }
    }
    hit += normal * 0.035;
    let s = size * rng.gen_range(0.75..1.55);
    let thick = match mark {
        DecalMark::Bullet => 0.02,
        DecalMark::Scorch => 0.025,
        _ => 0.035,
    };
    let life = match mark {
        DecalMark::Bullet | DecalMark::Scorch => 90.0,
        DecalMark::Arterial => 48.0,
        DecalMark::Blood => 70.0,
    };
    let rot = Quat::from_rotation_arc(Vec3::Y, normal)
        * Quat::from_rotation_y(rng.gen_range(0.0..std::f32::consts::TAU));
    let stretch = match mark {
        DecalMark::Arterial => rng.gen_range(1.2..2.4),
        DecalMark::Scorch => rng.gen_range(0.9..1.3),
        DecalMark::Bullet => rng.gen_range(0.85..1.15),
        DecalMark::Blood => rng.gen_range(0.55..1.35),
    };
    let Some(entity) = alloc_decal(pool, budget) else {
        return;
    };
    commands.entity(entity).insert((
        Mesh3d(assets.cube.clone()),
        MeshMaterial3d(decal_material(assets, mark)),
        Transform::from_translation(hit)
            .with_rotation(rot)
            .with_scale(Vec3::new(s, thick, s * stretch)),
        BloodDecal { life, mark },
        Visibility::Inherited,
    ));
    budget.decals.push_back(entity);
}

/// Bullet / rocket mark left on world geometry.
#[allow(clippy::too_many_arguments)]
pub fn spawn_impact_decal(
    commands: &mut Commands,
    pool: &mut FxPool,
    assets: &GameAssets,
    level: &Level,
    budget: &mut GoreBudget,
    pos: Vec3,
    dir: Vec3,
    rocket: bool,
) {
    spawn_surface_decal(
        commands,
        pool,
        assets,
        level,
        budget,
        pos,
        dir,
        if rocket {
            DecalMark::Scorch
        } else {
            DecalMark::Bullet
        },
        if rocket { 1.35 } else { 0.22 },
    );
}

/// Fan of arterial jets that paint long floor/wall streaks.
#[allow(clippy::too_many_arguments)]
pub fn arterial_spray(
    commands: &mut Commands,
    pool: &mut FxPool,
    assets: &GameAssets,
    level: &Level,
    budget: &mut GoreBudget,
    pos: Vec3,
    dir: Vec3,
    jets: usize,
) {
    let mut rng = rand::thread_rng();
    let base = horizontal(dir).normalize_or_zero();
    let base = if base == Vec3::ZERO { Vec3::X } else { base };
    for i in 0..jets {
        let yaw = (i as f32 - jets as f32 * 0.5) * 0.18 + rng.gen_range(-0.08..0.08);
        let spray = (Quat::from_rotation_y(yaw) * (base + Vec3::Y * rng.gen_range(0.15..0.55)))
            .normalize_or_zero();
        let speed = rng.gen_range(9.0..16.0);
        let s = rng.gen_range(0.08..0.18);
        let l = rng.gen_range(0.7..1.3);
        emit_particle(
            commands,
            pool,
            assets.sphere.clone(),
            assets.arterial.clone(),
            Transform::from_translation(pos).with_scale(Vec3::splat(s)),
            Particle {
                vel: spray * speed,
                life: l,
                max: l,
                gravity: 14.0,
                size: s,
                bounce: true,
                drip: 0.0,
            },
        );
        spawn_surface_decal(
            commands,
            pool,
            assets,
            level,
            budget,
            pos + spray * rng.gen_range(0.6..2.2),
            spray,
            DecalMark::Arterial,
            rng.gen_range(0.45..1.1),
        );
    }
}

/// Chunks of flesh + blood pools for hits and kills.
#[allow(clippy::too_many_arguments)]
pub fn gore_burst(
    commands: &mut Commands,
    pool: &mut FxPool,
    assets: &GameAssets,
    level: &Level,
    budget: &mut GoreBudget,
    pos: Vec3,
    dir: Vec3,
    amount: usize,
) {
    let mut rng = rand::thread_rng();
    burst(
        commands,
        pool,
        assets,
        &assets.blood,
        pos + Vec3::Y * 0.6,
        dir,
        amount,
        10.0,
        0.18,
        1.25,
        17.0,
        true,
    );
    burst(
        commands,
        pool,
        assets,
        &assets.arterial,
        pos + Vec3::Y * 0.8,
        dir + Vec3::Y * 0.35,
        (amount / 2).max(4),
        13.0,
        0.1,
        0.9,
        12.0,
        true,
    );
    let chunks = (amount / 3).clamp(2, 6);
    for _ in 0..chunks {
        let v = (dir * 0.45 + random_dir(&mut rng) + Vec3::Y * 0.65).normalize_or_zero()
            * rng.gen_range(5.0..14.0);
        let s = rng.gen_range(0.16..0.42);
        let l = rng.gen_range(1.0..2.0);
        let mat = if rng.gen_bool(0.55) {
            assets.flesh.clone()
        } else {
            assets.blood_dark.clone()
        };
        let sy = s * rng.gen_range(0.6..1.4);
        let sz = s * rng.gen_range(0.7..1.3);
        emit_particle(
            commands,
            pool,
            if rng.gen_bool(0.4) {
                assets.sphere.clone()
            } else {
                assets.cube.clone()
            },
            mat,
            Transform::from_translation(pos + Vec3::Y * 0.95).with_scale(Vec3::new(s, sy, sz)),
            Particle {
                vel: v,
                life: l,
                max: l,
                gravity: 20.0,
                size: s,
                bounce: true,
                drip: rng.gen_range(0.0..0.08),
            },
        );
    }
    let pools = (amount / 4).clamp(2, 5);
    for i in 0..pools {
        let offset = random_dir(&mut rng) * rng.gen_range(0.25..2.0);
        let mark = if i % 3 == 0 {
            DecalMark::Arterial
        } else {
            DecalMark::Blood
        };
        spawn_surface_decal(
            commands,
            pool,
            assets,
            level,
            budget,
            pos + offset,
            dir,
            mark,
            rng.gen_range(0.45..1.2),
        );
    }
    spawn_surface_decal(
        commands,
        pool,
        assets,
        level,
        budget,
        pos + Vec3::Y * rng.gen_range(0.4..1.4),
        dir,
        DecalMark::Arterial,
        rng.gen_range(0.35..0.85),
    );
}

fn release_particle(
    commands: &mut Commands,
    pool: &mut FxPool,
    entity: Entity,
    particle: &mut Particle,
) {
    particle.life = 0.0;
    commands.entity(entity).insert(Visibility::Hidden);
    pool.particle_free.push(entity);
}

fn update_blood_decals(
    mut commands: Commands,
    time: Res<Time>,
    mut pool: ResMut<FxPool>,
    mut budget: ResMut<GoreBudget>,
    mut q: Query<(Entity, &mut Transform, &mut BloodDecal), With<PooledDecal>>,
) {
    let dt = time.delta_secs();
    for (e, mut tf, mut d) in &mut q {
        if d.life <= 0.0 {
            continue;
        }
        d.life -= dt;
        if d.life <= 0.0 {
            d.life = 0.0;
            commands.entity(e).insert(Visibility::Hidden);
            pool.decal_free.push(e);
            budget.decals.retain(|&x| x != e);
            continue;
        }
        if d.life < 5.0 {
            let k = (d.life / 5.0).clamp(0.12, 1.0);
            let base = match d.mark {
                DecalMark::Bullet => 0.02,
                DecalMark::Scorch => 0.025,
                _ => 0.035,
            };
            tf.scale.y = base * k;
        }
    }
}

fn update_particles(
    mut commands: Commands,
    time: Res<Time>,
    level: Option<Res<Level>>,
    assets: Res<GameAssets>,
    mut pool: ResMut<FxPool>,
    mut budget: ResMut<GoreBudget>,
    mut q: Query<(Entity, &mut Transform, &mut Particle), With<PooledParticle>>,
) {
    let dt = time.delta_secs();
    for (e, mut tf, mut p) in &mut q {
        if p.life <= 0.0 {
            continue;
        }
        p.life -= dt;
        if p.life <= 0.0 {
            release_particle(&mut commands, &mut pool, e, &mut p);
            continue;
        }
        if p.drip > 0.0 {
            p.drip = (p.drip - dt).max(0.0);
        }
        p.vel.y -= p.gravity * dt;
        let next = tf.translation + p.vel * dt;
        if let Some(level) = level.as_deref() {
            if next.y < 0.05 {
                if p.bounce {
                    tf.translation.y = 0.05;
                    p.vel.y = p.vel.y.abs() * 0.35;
                    p.vel.x *= 0.7;
                    p.vel.z *= 0.7;
                    if p.drip == 0.0 && budget.decals.len() < MAX_SURFACE_DECALS {
                        p.drip = 0.28;
                        let pos = tf.translation;
                        let vel = p.vel;
                        let size = (p.size * 2.2).clamp(0.18, 0.7);
                        spawn_surface_decal(
                            &mut commands,
                            &mut pool,
                            &assets,
                            level,
                            &mut budget,
                            pos,
                            vel,
                            DecalMark::Blood,
                            size,
                        );
                    }
                } else {
                    release_particle(&mut commands, &mut pool, e, &mut p);
                }
                continue;
            }
            if level.point_solid(next) {
                p.vel.x *= -0.3;
                p.vel.z *= -0.3;
                p.vel.y *= 0.5;
                if p.drip == 0.0 && budget.decals.len() < MAX_SURFACE_DECALS {
                    p.drip = 0.24;
                    let pos = tf.translation;
                    let vel = p.vel;
                    let size = (p.size * 1.8).clamp(0.15, 0.55);
                    spawn_surface_decal(
                        &mut commands,
                        &mut pool,
                        &assets,
                        level,
                        &mut budget,
                        pos,
                        vel,
                        DecalMark::Arterial,
                        size,
                    );
                }
                continue;
            }
        }
        tf.translation = next;
        let fade = (p.life / p.max.max(0.001)).clamp(0.0, 1.0).sqrt();
        tf.scale = Vec3::splat(p.size * fade);
    }
}

fn update_tracers(
    mut commands: Commands,
    time: Res<Time>,
    mut pool: ResMut<FxPool>,
    mut q: Query<(Entity, &mut Transform, &mut Tracer), With<PooledTracer>>,
) {
    let dt = time.delta_secs();
    for (e, mut tf, mut t) in &mut q {
        if t.life <= 0.0 {
            continue;
        }
        t.life -= dt;
        if t.life <= 0.0 {
            t.life = 0.0;
            commands.entity(e).insert(Visibility::Hidden);
            pool.tracer_free.push(e);
            continue;
        }
        let k = t.life / t.max.max(0.001);
        tf.scale.x = t.width * k;
        tf.scale.y = t.width * k;
    }
}

fn update_lights(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut PointLight, &mut TimedLight)>,
) {
    let total = q.iter().len();
    if total > MAX_FLASH_LIGHTS {
        let drop = total - MAX_FLASH_LIGHTS;
        let cull: Vec<Entity> = q.iter().take(drop).map(|(e, _, _)| e).collect();
        for e in cull {
            commands.entity(e).despawn();
        }
    }
    for (e, mut light, mut t) in &mut q {
        t.life -= time.delta_secs();
        if t.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        light.intensity = t.peak * (t.life / t.max);
    }
}

fn update_fireballs(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut Fireball)>,
) {
    for (e, mut tf, mut f) in &mut q {
        f.life -= time.delta_secs();
        if f.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let k = 1.0 - f.life / f.max;
        let grow = 1.0 - (1.0 - (k * 2.5).min(1.0)).powi(2);
        let fade = if k > 0.5 { (1.0 - k) * 2.0 } else { 1.0 };
        tf.scale = Vec3::splat(f.radius * 2.0 * grow * fade + 0.05);
    }
}

fn update_shockwaves(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut Shockwave)>,
) {
    for (e, mut tf, mut s) in &mut q {
        s.life -= time.delta_secs();
        if s.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let k = 1.0 - s.life / s.max;
        let r = s.radius * (0.15 + k * 0.85);
        let thick = (1.0 - k).max(0.08);
        tf.scale = Vec3::new(r * 2.0, 0.05 * thick, r * 2.0);
    }
}

/// Visuals, sound and screen shake for every explosion. Damage is applied in `projectile::resolve_explosions`.
#[allow(clippy::too_many_arguments)]
fn explosion_visuals(
    mut commands: Commands,
    mut pool: ResMut<FxPool>,
    assets: Res<GameAssets>,
    level: Option<Res<Level>>,
    mut gore: ResMut<GoreBudget>,
    mut events: EventReader<Explode>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    player: Query<&Transform, With<Player>>,
) {
    let eye = player.single().map(|t| t.translation).unwrap_or(Vec3::ZERO);
    for ev in events.read() {
        if let Some(level) = level.as_deref() {
            spawn_surface_decal(
                &mut commands,
                &mut pool,
                &assets,
                level,
                &mut gore,
                ev.pos,
                Vec3::Y,
                DecalMark::Scorch,
                (ev.radius * 0.7).clamp(0.8, 3.5),
            );
            {
                let mut rng = rand::thread_rng();
                let offset = random_dir(&mut rng) * rng.gen_range(0.4..ev.radius.max(1.0));
                spawn_surface_decal(
                    &mut commands,
                    &mut pool,
                    &assets,
                    level,
                    &mut gore,
                    ev.pos + offset,
                    offset,
                    DecalMark::Scorch,
                    rng.gen_range(0.45..1.0),
                );
            }
        }
        spawn_fireball(&mut commands, &assets, ev.pos, ev.radius * 0.7);
        spawn_shockwave(
            &mut commands,
            &assets,
            ev.pos,
            ev.radius * 1.4,
            &assets.fire,
        );
        flash_light(
            &mut commands,
            ev.pos + Vec3::Y * 0.5,
            Color::srgb(1.0, 0.55, 0.2),
            3_200_000.0,
            0.28,
            ev.radius * 4.0,
        );
        burst(
            &mut commands,
            &mut pool,
            &assets,
            &assets.fire,
            ev.pos,
            Vec3::Y,
            14,
            ev.radius * 3.2,
            0.34,
            0.75,
            9.0,
            false,
        );
        burst(
            &mut commands,
            &mut pool,
            &assets,
            &assets.spark,
            ev.pos,
            Vec3::Y,
            10,
            ev.radius * 4.5,
            0.12,
            0.65,
            12.0,
            false,
        );
        burst(
            &mut commands,
            &mut pool,
            &assets,
            &assets.smoke,
            ev.pos + Vec3::Y * 0.5,
            Vec3::Y,
            8,
            ev.radius * 1.6,
            0.5,
            1.2,
            -1.5,
            false,
        );
        burst(
            &mut commands,
            &mut pool,
            &assets,
            &assets.debris,
            ev.pos,
            Vec3::Y,
            8,
            ev.radius * 3.0,
            0.22,
            1.8,
            18.0,
            true,
        );
        ring_burst(
            &mut commands,
            &mut pool,
            &assets,
            &assets.fire,
            ev.pos,
            8,
            ev.radius * 3.6,
            0.16,
        );
        sfx.write(PlaySfx {
            sfx: Sfx::Explosion,
            pos: Some(ev.pos),
            volume: 1.25,
        });
        let d = ev.pos.distance(eye);
        let near = (1.0 - d / (ev.radius * 4.0 + 8.0)).max(0.0);
        cam_fx.shake(near * 1.05);
        cam_fx.bloom_boost = cam_fx.bloom_boost.max(near * 0.8);
        if near > 0.35 {
            cam_fx.kill_flash = cam_fx.kill_flash.max(near * 0.5);
        }
    }
}

fn decay_fx(time: Res<Time>, mut fx: ResMut<CameraFx>) {
    let dt = time.delta_secs();
    fx.trauma = (fx.trauma - dt * 1.5).max(0.0);
    fx.hurt = (fx.hurt - dt * 1.8).max(0.0);
    fx.heal = (fx.heal - dt * 2.5).max(0.0);
    fx.hitmarker = (fx.hitmarker - dt * 6.0).max(0.0);
    fx.muzzle = (fx.muzzle - dt * 16.0).max(0.0);
    fx.banner_t = (fx.banner_t - dt).max(0.0);
    fx.recoil *= (1.0 - dt * 14.0).max(0.0);
    fx.fov_kick *= (1.0 - dt * 5.5).max(0.0);
    fx.kill_flash = (fx.kill_flash - dt * 3.8).max(0.0);
    fx.bloom_boost = (fx.bloom_boost - dt * 2.2).max(0.0);
}

fn apply_hitstop(
    real: Res<Time<Real>>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut fx: ResMut<CameraFx>,
) {
    let dt = real.delta_secs();
    let speed = if fx.hitstop > 0.0 {
        fx.hitstop = (fx.hitstop - dt).max(0.0);
        0.07
    } else {
        1.0
    };
    if (virtual_time.relative_speed() - speed).abs() > 0.001 {
        virtual_time.set_relative_speed(speed);
    }
}

fn apply_bloom(cam_fx: Res<CameraFx>, mut cams: Query<&mut Bloom>) {
    let intensity = 0.05 + cam_fx.bloom_boost * 0.22 + cam_fx.muzzle * 0.03;
    for mut bloom in &mut cams {
        if (bloom.intensity - intensity).abs() > 0.004 {
            bloom.intensity = intensity;
        }
    }
}

pub fn kill_fx_kind(via: HitKind, headshot: bool) -> KillFxKind {
    match via {
        HitKind::Finisher | HitKind::Parry => KillFxKind::Finisher,
        HitKind::Explosion | HitKind::Slam => KillFxKind::Explosive,
        _ if headshot => KillFxKind::Headshot,
        _ => KillFxKind::Normal,
    }
}

fn spawn_fx_slot(
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    extra: impl Bundle,
) -> Entity {
    commands
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_xyz(0.0, -40.0, 0.0),
            Visibility::Hidden,
            extra,
        ))
        .id()
}

#[allow(clippy::type_complexity)]
fn maintain_fx_pool(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut pool: ResMut<FxPool>,
    mut particles: Query<(&mut Visibility, &mut Particle, &mut Transform), With<PooledParticle>>,
    mut tracers: Query<
        (&mut Visibility, &mut Tracer, &mut Transform),
        (With<PooledTracer>, Without<PooledParticle>),
    >,
    mut decals: Query<
        (&mut Visibility, &mut BloodDecal, &mut Transform),
        (
            With<PooledDecal>,
            Without<PooledParticle>,
            Without<PooledTracer>,
        ),
    >,
) {
    if !pool.ready {
        for _ in 0..MAX_PARTICLES {
            let entity = spawn_fx_slot(
                &mut commands,
                assets.cube.clone(),
                assets.spark.clone(),
                (PooledParticle, Particle::inactive()),
            );
            pool.particles.push(entity);
            pool.particle_free.push(entity);
        }
        for _ in 0..MAX_TRACERS {
            let entity = spawn_fx_slot(
                &mut commands,
                assets.cube.clone(),
                assets.spark.clone(),
                (
                    PooledTracer,
                    Tracer {
                        life: 0.0,
                        max: 0.11,
                        width: 0.03,
                    },
                ),
            );
            pool.tracers.push(entity);
            pool.tracer_free.push(entity);
        }
        for _ in 0..MAX_SURFACE_DECALS {
            let entity = spawn_fx_slot(
                &mut commands,
                assets.cube.clone(),
                assets.blood_pool.clone(),
                (
                    PooledDecal,
                    BloodDecal {
                        life: 0.0,
                        mark: DecalMark::Blood,
                    },
                ),
            );
            pool.decals.push(entity);
            pool.decal_free.push(entity);
        }
        pool.ready = true;
        pool.pending_recycle = false;
        return;
    }
    if !pool.pending_recycle {
        return;
    }
    pool.pending_recycle = false;
    for &entity in &pool.particles {
        if let Ok((mut vis, mut particle, mut tf)) = particles.get_mut(entity) {
            *vis = Visibility::Hidden;
            *particle = Particle::inactive();
            tf.translation.y = -40.0;
        }
    }
    let particles = pool.particles.clone();
    pool.particle_free = particles;
    for &entity in &pool.tracers {
        if let Ok((mut vis, mut tracer, mut tf)) = tracers.get_mut(entity) {
            *vis = Visibility::Hidden;
            tracer.life = 0.0;
            tf.translation.y = -40.0;
        }
    }
    let tracers = pool.tracers.clone();
    pool.tracer_free = tracers;
    for &entity in &pool.decals {
        if let Ok((mut vis, mut decal, mut tf)) = decals.get_mut(entity) {
            *vis = Visibility::Hidden;
            decal.life = 0.0;
            tf.translation.y = -40.0;
        }
    }
    let decals = pool.decals.clone();
    pool.decal_free = decals;
}

fn recycle_fx_on_exit(mut pool: ResMut<FxPool>) {
    pool.pending_recycle = true;
}

pub struct FxPlugin;

impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GoreBudget>()
            .init_resource::<FxPool>()
            .add_systems(Update, maintain_fx_pool.in_set(Boot::Recycle))
            .add_systems(OnExit(AppState::Run), recycle_fx_on_exit)
            .add_systems(
                Update,
                (
                    update_particles,
                    update_tracers,
                    update_lights,
                    update_fireballs,
                    update_shockwaves,
                    update_blood_decals,
                    explosion_visuals,
                    decay_fx,
                    apply_bloom,
                )
                    .in_set(Sim::Fx),
            )
            .add_systems(Update, apply_hitstop);
    }
}
