//! The [`Fx`] system parameter: one handle for spawning every world-space effect.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use rand::Rng;

use super::pool::{
    Decal, DecalMark, FxPool, GoreBudget, Particle, Tracer, MAX_SURFACE_DECALS, TRACER_LIFE,
};
use super::screen::{Fireball, Shockwave, TimedLight};
use super::KillFxKind;
use crate::assets::GameAssets;
use crate::core::{horizontal, LevelEntity};
use crate::level::Level;

type Material = Handle<StandardMaterial>;

/// Bundles the command queue, effect pools and shared assets so gameplay
/// systems can emit effects without threading four parameters through every call.
#[derive(SystemParam)]
pub struct Fx<'w, 's> {
    pub(super) commands: Commands<'w, 's>,
    pub(super) pool: ResMut<'w, FxPool>,
    pub(super) gore: ResMut<'w, GoreBudget>,
    assets: Res<'w, GameAssets>,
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

fn flat_or_x(dir: Vec3) -> Vec3 {
    let flat = horizontal(dir).normalize_or_zero();
    if flat == Vec3::ZERO {
        Vec3::X
    } else {
        flat
    }
}

impl Fx<'_, '_> {
    fn emit(&mut self, mesh: Handle<Mesh>, material: Material, at: Transform, particle: Particle) {
        let Some(entity) = self.pool.particle_free.pop() else {
            return;
        };
        self.commands.entity(entity).insert((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            at,
            particle,
            Visibility::Inherited,
        ));
    }

    /// Spray of small cubes from a point, biased along `dir`.
    #[allow(clippy::too_many_arguments)]
    pub fn burst(
        &mut self,
        material: &Material,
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
        let cube = self.assets.cube.clone();
        for _ in 0..count {
            let vel = (dir * 0.6 + random_dir(&mut rng)).normalize_or_zero()
                * speed
                * rng.gen_range(0.3..1.0);
            let size = size * rng.gen_range(0.6..1.4);
            let life = life * rng.gen_range(0.6..1.2);
            self.emit(
                cube.clone(),
                material.clone(),
                Transform::from_translation(pos).with_scale(Vec3::splat(size)),
                Particle {
                    vel,
                    life,
                    max: life,
                    gravity,
                    size,
                    bounce,
                    drip: -1.0,
                },
            );
        }
    }

    /// Horizontal ring of debris cubes blasting outward.
    pub fn ring_burst(
        &mut self,
        material: &Material,
        pos: Vec3,
        count: usize,
        speed: f32,
        size: f32,
    ) {
        let mut rng = rand::thread_rng();
        let cube = self.assets.cube.clone();
        for i in 0..count {
            let angle =
                (i as f32 / count as f32) * std::f32::consts::TAU + rng.gen_range(-0.1..0.1);
            let dir = Vec3::new(angle.cos(), rng.gen_range(0.05..0.35), angle.sin());
            let size = size * rng.gen_range(0.7..1.3);
            let life = rng.gen_range(0.35..0.7);
            self.emit(
                cube.clone(),
                material.clone(),
                Transform::from_translation(pos + Vec3::Y * 0.4).with_scale(Vec3::splat(size)),
                Particle {
                    vel: dir.normalize() * speed * rng.gen_range(0.7..1.2),
                    life,
                    max: life,
                    gravity: 10.0,
                    size,
                    bounce: true,
                    drip: -1.0,
                },
            );
        }
    }

    pub fn tracer(&mut self, from: Vec3, to: Vec3, width: f32, material: &Material) {
        let len = from.distance(to);
        if len < 0.2 {
            return;
        }
        let Some(entity) = self.pool.tracer_free.pop() else {
            return;
        };
        self.commands.entity(entity).insert((
            Mesh3d(self.assets.cube.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation((from + to) * 0.5)
                .looking_at(to, Vec3::Y)
                .with_scale(Vec3::new(width, width, len)),
            Tracer {
                life: TRACER_LIFE,
                width,
            },
            Visibility::Inherited,
        ));
    }

    pub fn flash_light(&mut self, pos: Vec3, color: Color, peak: f32, life: f32, range: f32) {
        self.commands.spawn((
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

    pub fn fireball(&mut self, pos: Vec3, radius: f32) {
        for (material, scale) in [
            (self.assets.fire.clone(), 1.0),
            (self.assets.spark.clone(), 0.6),
        ] {
            self.commands.spawn((
                Mesh3d(self.assets.sphere.clone()),
                MeshMaterial3d(material),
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

    pub fn shockwave(&mut self, pos: Vec3, radius: f32, material: &Material) {
        self.commands.spawn((
            Mesh3d(self.assets.cylinder.clone()),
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

    /// Sparks (and a flash on headshots) where a shot lands on an enemy.
    pub fn impact_sparks(&mut self, pos: Vec3, dir: Vec3, headshot: bool) {
        if !headshot {
            let spark = self.assets.spark.clone();
            self.burst(&spark, pos, -dir, 6, 5.5, 0.08, 0.4, 10.0, false);
            return;
        }
        let gold = self.assets.gold.clone();
        let arterial = self.assets.arterial.clone();
        self.burst(&gold, pos, -dir, 12, 8.5, 0.08, 0.4, 10.0, false);
        self.flash_light(pos, Color::srgb(1.0, 0.9, 0.4), 700_000.0, 0.08, 3.5);
        self.burst(&arterial, pos, -dir, 4, 9.0, 0.1, 0.45, 14.0, true);
    }

    /// Project a smear or mark onto nearby floor or wall geometry.
    pub fn surface_decal(
        &mut self,
        level: &Level,
        pos: Vec3,
        dir: Vec3,
        mark: DecalMark,
        size: f32,
    ) {
        let mut rng = rand::thread_rng();
        let probe = pos + Vec3::Y * 0.25;
        let down = level.ray(probe, Vec3::NEG_Y, 4.0);
        let (mut hit, normal) = if down < 3.9 {
            (probe + Vec3::NEG_Y * down, Vec3::Y)
        } else {
            let along = flat_or_x(dir);
            let wall = level.ray(pos, along, 3.0);
            if wall < 2.9 {
                (pos + along * wall, -along)
            } else {
                (Vec3::new(pos.x, 0.02, pos.z), Vec3::Y)
            }
        };
        hit += normal * 0.035;
        let size = size * rng.gen_range(0.75..1.55);
        let rotation = Quat::from_rotation_arc(Vec3::Y, normal)
            * Quat::from_rotation_y(rng.gen_range(0.0..std::f32::consts::TAU));
        let stretch = match mark {
            DecalMark::Arterial => rng.gen_range(1.2..2.4),
            DecalMark::Scorch => rng.gen_range(0.9..1.3),
            DecalMark::Bullet => rng.gen_range(0.85..1.15),
            DecalMark::Blood => rng.gen_range(0.55..1.35),
        };
        // When the budget is full the oldest decal is moved instead of adding one.
        let slot = if self.gore.decals.len() >= MAX_SURFACE_DECALS {
            self.gore.decals.pop_front()
        } else {
            self.pool.decal_free.pop()
        };
        let Some(entity) = slot else {
            return;
        };
        let material = match mark {
            DecalMark::Blood => &self.assets.blood_pool,
            DecalMark::Arterial => &self.assets.arterial,
            DecalMark::Scorch => &self.assets.scorch,
            DecalMark::Bullet => &self.assets.bullet_hole,
        };
        self.commands.entity(entity).insert((
            Mesh3d(self.assets.cube.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(hit)
                .with_rotation(rotation)
                .with_scale(Vec3::new(size, mark.thickness(), size * stretch)),
            Decal {
                life: mark.lifetime(),
                mark,
            },
            Visibility::Inherited,
        ));
        self.gore.decals.push_back(entity);
    }

    /// Bullet pockmark, or a scorch when `scorch` is set (rockets, flames, blasts).
    pub fn impact_decal(&mut self, level: &Level, pos: Vec3, dir: Vec3, scorch: bool) {
        let (mark, size) = if scorch {
            (DecalMark::Scorch, 1.35)
        } else {
            (DecalMark::Bullet, 0.22)
        };
        self.surface_decal(level, pos, dir, mark, size);
    }

    /// Fan of arterial jets that paint long floor and wall streaks.
    pub fn arterial_spray(&mut self, level: &Level, pos: Vec3, dir: Vec3, jets: usize) {
        let mut rng = rand::thread_rng();
        let base = flat_or_x(dir);
        let sphere = self.assets.sphere.clone();
        let arterial = self.assets.arterial.clone();
        for i in 0..jets {
            let yaw = (i as f32 - jets as f32 * 0.5) * 0.18 + rng.gen_range(-0.08..0.08);
            let spray = (Quat::from_rotation_y(yaw) * (base + Vec3::Y * rng.gen_range(0.15..0.55)))
                .normalize_or_zero();
            let size = rng.gen_range(0.08..0.18);
            let life = rng.gen_range(0.7..1.3);
            self.emit(
                sphere.clone(),
                arterial.clone(),
                Transform::from_translation(pos).with_scale(Vec3::splat(size)),
                Particle {
                    vel: spray * rng.gen_range(9.0..16.0),
                    life,
                    max: life,
                    gravity: 14.0,
                    size,
                    bounce: true,
                    drip: 0.0,
                },
            );
            self.surface_decal(
                level,
                pos + spray * rng.gen_range(0.6..2.2),
                spray,
                DecalMark::Arterial,
                rng.gen_range(0.45..1.1),
            );
        }
    }

    /// Blood spray, flesh chunks and pools for hits and kills.
    pub fn gore_burst(&mut self, level: &Level, pos: Vec3, dir: Vec3, amount: usize) {
        let mut rng = rand::thread_rng();
        let assets = self.assets.clone();
        self.burst(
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
        self.burst(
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
        for _ in 0..(amount / 3).clamp(2, 6) {
            let vel = (dir * 0.45 + random_dir(&mut rng) + Vec3::Y * 0.65).normalize_or_zero()
                * rng.gen_range(5.0..14.0);
            let size = rng.gen_range(0.16..0.42);
            let life = rng.gen_range(1.0..2.0);
            let material = if rng.gen_bool(0.55) {
                &assets.flesh
            } else {
                &assets.blood_dark
            };
            let mesh = if rng.gen_bool(0.4) {
                &assets.sphere
            } else {
                &assets.cube
            };
            let scale = Vec3::new(
                size,
                size * rng.gen_range(0.6..1.4),
                size * rng.gen_range(0.7..1.3),
            );
            self.emit(
                mesh.clone(),
                material.clone(),
                Transform::from_translation(pos + Vec3::Y * 0.95).with_scale(scale),
                Particle {
                    vel,
                    life,
                    max: life,
                    gravity: 20.0,
                    size,
                    bounce: true,
                    drip: rng.gen_range(0.0..0.08),
                },
            );
        }
        for i in 0..(amount / 4).clamp(2, 5) {
            let offset = random_dir(&mut rng) * rng.gen_range(0.25..2.0);
            let mark = if i % 3 == 0 {
                DecalMark::Arterial
            } else {
                DecalMark::Blood
            };
            self.surface_decal(level, pos + offset, dir, mark, rng.gen_range(0.45..1.2));
        }
        self.surface_decal(
            level,
            pos + Vec3::Y * rng.gen_range(0.4..1.4),
            dir,
            DecalMark::Arterial,
            rng.gen_range(0.35..0.85),
        );
    }

    /// Full kill spectacle: shockwave, flash, gibs and sparks scaled by kill style.
    pub fn kill_burst(&mut self, level: &Level, pos: Vec3, dir: Vec3, kind: KillFxKind) {
        let assets = self.assets.clone();
        let (blood, sparks, radius, light_peak, material, light) = match kind {
            KillFxKind::Normal => (
                8,
                4,
                2.4,
                500_000.0,
                &assets.spark,
                Color::srgb(1.0, 0.55, 0.35),
            ),
            KillFxKind::Headshot => (
                12,
                6,
                2.9,
                750_000.0,
                &assets.gold,
                Color::srgb(1.0, 0.85, 0.3),
            ),
            KillFxKind::Explosive => (
                14,
                8,
                3.8,
                950_000.0,
                &assets.fire,
                Color::srgb(1.0, 0.45, 0.1),
            ),
            KillFxKind::Finisher => (
                16,
                9,
                4.4,
                1_100_000.0,
                &assets.magenta,
                Color::srgb(1.0, 0.2, 0.9),
            ),
        };
        let big = matches!(kind, KillFxKind::Finisher | KillFxKind::Explosive);
        let stylish = matches!(kind, KillFxKind::Finisher | KillFxKind::Headshot);
        self.shockwave(pos, radius, material);
        self.flash_light(pos + Vec3::Y * 0.8, light, light_peak, 0.22, radius * 3.5);
        self.gore_burst(level, pos, dir, blood + if big { 4 } else { 2 });
        let jets = match kind {
            KillFxKind::Finisher | KillFxKind::Headshot => 6,
            KillFxKind::Explosive => 5,
            KillFxKind::Normal => 3,
        };
        self.arterial_spray(level, pos + Vec3::Y * 1.1, dir, jets);
        self.burst(
            &assets.arterial,
            pos + Vec3::Y * 0.9,
            dir,
            blood,
            12.0,
            0.2,
            1.15,
            18.0,
            true,
        );
        self.burst(
            material,
            pos + Vec3::Y,
            Vec3::Y,
            sparks,
            12.0,
            0.12,
            0.6,
            8.0,
            false,
        );
        self.ring_burst(&assets.debris, pos, if big { 7 } else { 4 }, 10.0, 0.16);
        if big {
            self.surface_decal(level, pos, Vec3::Y, DecalMark::Scorch, radius * 0.55);
        }
        if stylish {
            self.burst(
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
            self.fireball(pos + Vec3::Y * 0.6, 1.1);
        }
    }
}
