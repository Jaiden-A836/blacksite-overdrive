//! Particles, tracers, shockwaves, kill feedback, gore and screen FX.

use std::collections::VecDeque;

use bevy::core_pipeline::bloom::Bloom;
use bevy::prelude::*;
use bevy::time::{Real, Virtual};
use rand::Rng;

use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{horizontal, CameraFx, Explode, HitKind, LevelEntity, PlaySfx, Player, Sim};
use crate::level::Level;

const MAX_SURFACE_DECALS: usize = 140;
const MAX_PARTICLES: usize = 240;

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

/// Gib chunk that drips blood while bouncing.
#[derive(Component)]
pub struct GibTrail {
    pub drip_cd: f32,
}

#[derive(Component)]
pub struct Particle {
    pub vel: Vec3,
    pub life: f32,
    pub max: f32,
    pub gravity: f32,
    pub size: f32,
    pub bounce: bool,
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
pub fn burst(
    commands: &mut Commands,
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
        commands.spawn((
            Mesh3d(assets.cube.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(pos).with_scale(Vec3::splat(s)),
            Particle {
                vel: v,
                life: l,
                max: l,
                gravity,
                size: s,
                bounce,
            },
            LevelEntity,
        ));
    }
}

pub fn spawn_tracer(
    commands: &mut Commands,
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
    let transform = Transform::from_translation((from + to) * 0.5)
        .looking_at(to, Vec3::Y)
        .with_scale(Vec3::new(width, width, len));
    commands.spawn((
        Mesh3d(assets.cube.clone()),
        MeshMaterial3d(material.clone()),
        transform,
        Tracer {
            life: 0.11,
            max: 0.11,
            width,
        },
        LevelEntity,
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
pub fn ring_burst(
    commands: &mut Commands,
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
        commands.spawn((
            Mesh3d(assets.cube.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(pos + Vec3::Y * 0.4).with_scale(Vec3::splat(s)),
            Particle {
                vel: v,
                life: l,
                max: l,
                gravity: 10.0,
                size: s,
                bounce: true,
            },
            LevelEntity,
        ));
    }
}

/// Full kill spectacle: shockwave, gibs, sparks, flash.
pub fn kill_burst(
    commands: &mut Commands,
    assets: &GameAssets,
    level: &Level,
    budget: &mut GoreBudget,
    pos: Vec3,
    dir: Vec3,
    kind: KillFxKind,
) {
    let (blood_n, spark_n, radius, light_peak, mat) = match kind {
        KillFxKind::Normal => (18, 8, 2.6, 900_000.0, &assets.spark),
        KillFxKind::Headshot => (26, 12, 3.2, 1_300_000.0, &assets.gold),
        KillFxKind::Explosive => (30, 16, 4.4, 1_700_000.0, &assets.fire),
        KillFxKind::Finisher => (36, 18, 5.0, 2_100_000.0, &assets.magenta),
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
        assets,
        level,
        budget,
        pos,
        dir,
        blood_n
            + if matches!(kind, KillFxKind::Finisher | KillFxKind::Explosive) {
                10
            } else {
                4
            },
    );
    arterial_spray(
        commands,
        assets,
        level,
        budget,
        pos + Vec3::Y * 1.1,
        dir,
        match kind {
            KillFxKind::Finisher | KillFxKind::Headshot => 14,
            KillFxKind::Explosive => 12,
            KillFxKind::Normal => 8,
        },
    );
    burst(
        commands,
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
        assets,
        &assets.debris,
        pos,
        if matches!(kind, KillFxKind::Finisher | KillFxKind::Explosive) {
            14
        } else {
            8
        },
        10.0,
        0.16,
    );
    if matches!(kind, KillFxKind::Explosive | KillFxKind::Finisher) {
        spawn_surface_decal(
            commands,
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
            assets,
            &assets.magenta,
            pos + Vec3::Y,
            -dir,
            10,
            9.0,
            0.14,
            0.65,
            6.0,
            false,
        );
        spawn_fireball(commands, assets, pos + Vec3::Y * 0.6, 1.35);
    }
}

pub fn impact_sparks(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec3,
    dir: Vec3,
    headshot: bool,
) {
    burst(
        commands,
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
            1_400_000.0,
            0.1,
            4.5,
        );
        burst(
            commands,
            assets,
            &assets.arterial,
            pos,
            -dir,
            8,
            9.0,
            0.1,
            0.55,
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

fn push_decal(budget: &mut GoreBudget, commands: &mut Commands, entity: Entity) {
    budget.decals.push_back(entity);
    while budget.decals.len() > MAX_SURFACE_DECALS {
        if let Some(old) = budget.decals.pop_front() {
            commands.entity(old).despawn();
        }
    }
}

/// Project a smear/mark onto nearby floor or wall geometry.
#[allow(clippy::too_many_arguments)]
pub fn spawn_surface_decal(
    commands: &mut Commands,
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
    let entity = commands
        .spawn((
            Mesh3d(assets.cube.clone()),
            MeshMaterial3d(decal_material(assets, mark)),
            Transform::from_translation(hit)
                .with_rotation(rot)
                .with_scale(Vec3::new(s, thick, s * stretch)),
            BloodDecal { life, mark },
            LevelEntity,
        ))
        .id();
    push_decal(budget, commands, entity);
}

/// Bullet / rocket mark left on world geometry.
pub fn spawn_impact_decal(
    commands: &mut Commands,
    assets: &GameAssets,
    level: &Level,
    budget: &mut GoreBudget,
    pos: Vec3,
    dir: Vec3,
    rocket: bool,
) {
    spawn_surface_decal(
        commands,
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
pub fn arterial_spray(
    commands: &mut Commands,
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
        commands.spawn((
            Mesh3d(assets.sphere.clone()),
            MeshMaterial3d(assets.arterial.clone()),
            Transform::from_translation(pos).with_scale(Vec3::splat(s)),
            Particle {
                vel: spray * speed,
                life: l,
                max: l,
                gravity: 14.0,
                size: s,
                bounce: true,
            },
            GibTrail { drip_cd: 0.0 },
            LevelEntity,
        ));
        spawn_surface_decal(
            commands,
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
pub fn gore_burst(
    commands: &mut Commands,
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
    let chunks = (amount / 2).max(4);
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
        commands.spawn((
            Mesh3d(if rng.gen_bool(0.4) {
                assets.sphere.clone()
            } else {
                assets.cube.clone()
            }),
            MeshMaterial3d(mat),
            Transform::from_translation(pos + Vec3::Y * 0.95).with_scale(Vec3::new(
                s,
                s * rng.gen_range(0.6..1.4),
                s * rng.gen_range(0.7..1.3),
            )),
            Particle {
                vel: v,
                life: l,
                max: l,
                gravity: 20.0,
                size: s,
                bounce: true,
            },
            GibTrail {
                drip_cd: rng.gen_range(0.0..0.08),
            },
            LevelEntity,
        ));
    }
    let pools = (amount / 3).clamp(3, 10);
    for i in 0..pools {
        let offset = random_dir(&mut rng) * rng.gen_range(0.25..2.4);
        let mark = if i % 3 == 0 {
            DecalMark::Arterial
        } else {
            DecalMark::Blood
        };
        spawn_surface_decal(
            commands,
            assets,
            level,
            budget,
            pos + offset,
            dir,
            mark,
            rng.gen_range(0.45..1.35),
        );
    }
    // Extra wall paint in the shot direction.
    for _ in 0..(amount / 6).max(2) {
        spawn_surface_decal(
            commands,
            assets,
            level,
            budget,
            pos + Vec3::Y * rng.gen_range(0.4..1.6),
            dir,
            DecalMark::Arterial,
            rng.gen_range(0.35..0.95),
        );
    }
}

fn update_blood_decals(
    mut commands: Commands,
    time: Res<Time>,
    mut budget: ResMut<GoreBudget>,
    mut q: Query<(Entity, &mut Transform, &mut BloodDecal)>,
) {
    let dt = time.delta_secs();
    for (e, mut tf, mut d) in &mut q {
        d.life -= dt;
        if d.life <= 0.0 {
            commands.entity(e).despawn();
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

fn cull_particles(mut commands: Commands, q: Query<Entity, With<Particle>>) {
    let total = q.iter().len();
    if total <= MAX_PARTICLES {
        return;
    }
    let drop = total - MAX_PARTICLES;
    for e in q.iter().take(drop) {
        commands.entity(e).despawn();
    }
}

fn update_particles(
    mut commands: Commands,
    time: Res<Time>,
    level: Option<Res<Level>>,
    assets: Res<GameAssets>,
    mut budget: ResMut<GoreBudget>,
    mut q: Query<(Entity, &mut Transform, &mut Particle, Option<&mut GibTrail>)>,
) {
    let dt = time.delta_secs();
    for (e, mut tf, mut p, trail) in &mut q {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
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
                    if let Some(mut trail) = trail {
                        if trail.drip_cd <= 0.0 {
                            trail.drip_cd = 0.12;
                            spawn_surface_decal(
                                &mut commands,
                                &assets,
                                level,
                                &mut budget,
                                tf.translation,
                                p.vel,
                                DecalMark::Blood,
                                (p.size * 2.2).clamp(0.18, 0.7),
                            );
                        }
                    }
                } else {
                    p.life = 0.0;
                }
                continue;
            }
            if level.point_solid(next) {
                p.vel.x *= -0.3;
                p.vel.z *= -0.3;
                p.vel.y *= 0.5;
                if let Some(mut trail) = trail {
                    if trail.drip_cd <= 0.0 {
                        trail.drip_cd = 0.1;
                        spawn_surface_decal(
                            &mut commands,
                            &assets,
                            level,
                            &mut budget,
                            tf.translation,
                            p.vel,
                            DecalMark::Arterial,
                            (p.size * 1.8).clamp(0.15, 0.55),
                        );
                    }
                }
                continue;
            }
        }
        if let Some(mut trail) = trail {
            trail.drip_cd = (trail.drip_cd - dt).max(0.0);
            if trail.drip_cd <= 0.0 && tf.translation.y < 1.2 && p.vel.length() > 2.0 {
                if let Some(level) = level.as_deref() {
                    trail.drip_cd = 0.08;
                    spawn_surface_decal(
                        &mut commands,
                        &assets,
                        level,
                        &mut budget,
                        tf.translation,
                        p.vel,
                        DecalMark::Blood,
                        (p.size * 1.4).clamp(0.12, 0.4),
                    );
                }
            }
        }
        tf.translation = next;
        tf.scale = Vec3::splat(p.size * (p.life / p.max).clamp(0.0, 1.0).sqrt());
        tf.rotate(Quat::from_rotation_y(dt * 8.0) * Quat::from_rotation_x(dt * 5.0));
    }
}

fn update_tracers(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut Tracer)>,
) {
    for (e, mut tf, mut t) in &mut q {
        t.life -= time.delta_secs();
        if t.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let k = t.life / t.max;
        tf.scale.x = t.width * k;
        tf.scale.y = t.width * k;
    }
}

fn update_lights(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut PointLight, &mut TimedLight)>,
) {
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
                &assets,
                level,
                &mut gore,
                ev.pos,
                Vec3::Y,
                DecalMark::Scorch,
                (ev.radius * 0.7).clamp(0.8, 3.5),
            );
            for _ in 0..3 {
                let mut rng = rand::thread_rng();
                let offset = random_dir(&mut rng) * rng.gen_range(0.4..ev.radius.max(1.0));
                spawn_surface_decal(
                    &mut commands,
                    &assets,
                    level,
                    &mut gore,
                    ev.pos + offset,
                    offset,
                    DecalMark::Scorch,
                    rng.gen_range(0.45..1.2),
                );
            }
        }
        spawn_fireball(&mut commands, &assets, ev.pos, ev.radius * 0.85);
        spawn_shockwave(
            &mut commands,
            &assets,
            ev.pos,
            ev.radius * 1.6,
            &assets.fire,
        );
        flash_light(
            &mut commands,
            ev.pos + Vec3::Y * 0.5,
            Color::srgb(1.0, 0.55, 0.2),
            8_000_000.0,
            0.4,
            ev.radius * 5.0,
        );
        burst(
            &mut commands,
            &assets,
            &assets.fire,
            ev.pos,
            Vec3::Y,
            36,
            ev.radius * 3.6,
            0.38,
            0.9,
            9.0,
            false,
        );
        burst(
            &mut commands,
            &assets,
            &assets.spark,
            ev.pos,
            Vec3::Y,
            28,
            ev.radius * 5.0,
            0.14,
            0.8,
            12.0,
            false,
        );
        burst(
            &mut commands,
            &assets,
            &assets.smoke,
            ev.pos + Vec3::Y * 0.5,
            Vec3::Y,
            18,
            ev.radius * 1.8,
            0.55,
            1.5,
            -1.5,
            false,
        );
        burst(
            &mut commands,
            &assets,
            &assets.debris,
            ev.pos,
            Vec3::Y,
            20,
            ev.radius * 3.4,
            0.24,
            2.2,
            18.0,
            true,
        );
        ring_burst(
            &mut commands,
            &assets,
            &assets.fire,
            ev.pos,
            18,
            ev.radius * 4.0,
            0.18,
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
    if fx.hitstop > 0.0 {
        fx.hitstop = (fx.hitstop - dt).max(0.0);
        virtual_time.set_relative_speed(0.07);
    } else {
        virtual_time.set_relative_speed(1.0);
    }
}

fn apply_bloom(cam_fx: Res<CameraFx>, mut cams: Query<&mut Bloom>) {
    for mut bloom in &mut cams {
        bloom.intensity = 0.08 + cam_fx.bloom_boost * 0.35 + cam_fx.muzzle * 0.05;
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

pub struct FxPlugin;

impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GoreBudget>()
            .add_systems(
                Update,
                (
                    cull_particles,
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
