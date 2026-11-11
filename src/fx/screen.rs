//! Camera feedback (shake, flash, hitstop, bloom) and short-lived blast visuals.

use bevy::core_pipeline::bloom::Bloom;
use bevy::prelude::*;
use bevy::time::{Real, Virtual};
use rand::Rng;

use super::emit::{random_dir, Fx};
use super::pool::DecalMark;
use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{CameraFx, Explode, HitKind, PlaySfx, Player};
use crate::level::Level;

const MAX_FLASH_LIGHTS: usize = 6;

#[derive(Component)]
pub(super) struct TimedLight {
    pub life: f32,
    pub max: f32,
    pub peak: f32,
}

#[derive(Component)]
pub(super) struct Fireball {
    pub life: f32,
    pub max: f32,
    pub radius: f32,
}

#[derive(Component)]
pub(super) struct Shockwave {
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

impl KillFxKind {
    pub fn of(via: HitKind, headshot: bool) -> Self {
        match via {
            HitKind::Finisher | HitKind::Parry => Self::Finisher,
            HitKind::Explosion | HitKind::Slam => Self::Explosive,
            _ if headshot => Self::Headshot,
            _ => Self::Normal,
        }
    }
}

impl CameraFx {
    /// Show a short banner in the middle of the HUD.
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
        let (shake, fov, flash, bloom, hitstop) = match kind {
            KillFxKind::Normal => (0.28, 4.0, 0.55, 0.45, 0.0),
            KillFxKind::Headshot => (0.38, 6.0, 0.75, 0.7, 0.045),
            KillFxKind::Explosive => (0.55, 8.0, 0.85, 0.9, 0.0),
            KillFxKind::Finisher => (0.7, 12.0, 1.0, 1.2, 0.11),
        };
        self.punch(shake, fov);
        self.kill_flash = self.kill_flash.max(flash);
        self.bloom_boost = self.bloom_boost.max(bloom);
        self.hitstop = self.hitstop.max(hitstop);
    }
}

pub(super) fn update_lights(
    mut commands: Commands,
    time: Res<Time>,
    mut lights: Query<(Entity, &mut PointLight, &mut TimedLight)>,
) {
    // Forward shading cost scales with light count, so only the newest few survive.
    let excess = lights.iter().len().saturating_sub(MAX_FLASH_LIGHTS);
    for (i, (entity, mut light, mut timed)) in lights.iter_mut().enumerate() {
        timed.life -= time.delta_secs();
        if i < excess || timed.life <= 0.0 {
            commands.entity(entity).despawn();
        } else {
            light.intensity = timed.peak * (timed.life / timed.max);
        }
    }
}

pub(super) fn update_fireballs(
    mut commands: Commands,
    time: Res<Time>,
    mut fireballs: Query<(Entity, &mut Transform, &mut Fireball)>,
) {
    for (entity, mut tf, mut ball) in &mut fireballs {
        ball.life -= time.delta_secs();
        if ball.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let k = 1.0 - ball.life / ball.max;
        let grow = 1.0 - (1.0 - (k * 2.5).min(1.0)).powi(2);
        let fade = if k > 0.5 { (1.0 - k) * 2.0 } else { 1.0 };
        tf.scale = Vec3::splat(ball.radius * 2.0 * grow * fade + 0.05);
    }
}

pub(super) fn update_shockwaves(
    mut commands: Commands,
    time: Res<Time>,
    mut waves: Query<(Entity, &mut Transform, &mut Shockwave)>,
) {
    for (entity, mut tf, mut wave) in &mut waves {
        wave.life -= time.delta_secs();
        if wave.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let k = 1.0 - wave.life / wave.max;
        let r = wave.radius * (0.15 + k * 0.85);
        tf.scale = Vec3::new(r * 2.0, 0.05 * (1.0 - k).max(0.08), r * 2.0);
    }
}

/// Visuals, sound and screen shake for every explosion.
/// Damage is applied separately by the projectile module.
pub(super) fn explosion_visuals(
    mut fx: Fx,
    assets: Res<GameAssets>,
    level: Option<Res<Level>>,
    mut events: EventReader<Explode>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    player: Query<&Transform, With<Player>>,
) {
    let eye = player.single().map(|t| t.translation).unwrap_or(Vec3::ZERO);
    let mut rng = rand::thread_rng();
    for ev in events.read() {
        let (pos, r) = (ev.pos, ev.radius);
        if let Some(level) = level.as_deref() {
            let size = (r * 0.7).clamp(0.8, 3.5);
            fx.surface_decal(level, pos, Vec3::Y, DecalMark::Scorch, size);
            let offset = random_dir(&mut rng) * rng.gen_range(0.4..r.max(1.0));
            let size = rng.gen_range(0.45..1.0);
            fx.surface_decal(level, pos + offset, offset, DecalMark::Scorch, size);
        }
        fx.fireball(pos, r * 0.7);
        fx.shockwave(pos, r * 1.4, &assets.fire);
        fx.flash_light(
            pos + Vec3::Y * 0.5,
            Color::srgb(1.0, 0.55, 0.2),
            3_200_000.0,
            0.28,
            r * 4.0,
        );
        fx.burst(
            &assets.fire,
            pos,
            Vec3::Y,
            14,
            r * 3.2,
            0.34,
            0.75,
            9.0,
            false,
        );
        fx.burst(
            &assets.spark,
            pos,
            Vec3::Y,
            10,
            r * 4.5,
            0.12,
            0.65,
            12.0,
            false,
        );
        let above = pos + Vec3::Y * 0.5;
        fx.burst(
            &assets.smoke,
            above,
            Vec3::Y,
            8,
            r * 1.6,
            0.5,
            1.2,
            -1.5,
            false,
        );
        fx.burst(
            &assets.debris,
            pos,
            Vec3::Y,
            8,
            r * 3.0,
            0.22,
            1.8,
            18.0,
            true,
        );
        fx.ring_burst(&assets.fire, pos, 8, r * 3.6, 0.16);
        sfx.write(PlaySfx {
            sfx: Sfx::Explosion,
            pos: Some(pos),
            volume: 1.25,
        });
        let near = (1.0 - pos.distance(eye) / (r * 4.0 + 8.0)).max(0.0);
        cam_fx.shake(near * 1.05);
        cam_fx.bloom_boost = cam_fx.bloom_boost.max(near * 0.8);
        if near > 0.35 {
            cam_fx.kill_flash = cam_fx.kill_flash.max(near * 0.5);
        }
    }
}

pub(super) fn decay_camera_fx(time: Res<Time>, mut fx: ResMut<CameraFx>) {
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

/// Slows virtual time while a hitstop is active. Runs on real time so it can end itself.
pub(super) fn apply_hitstop(
    real: Res<Time<Real>>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut fx: ResMut<CameraFx>,
) {
    let speed = if fx.hitstop > 0.0 {
        fx.hitstop = (fx.hitstop - real.delta_secs()).max(0.0);
        0.07
    } else {
        1.0
    };
    if (virtual_time.relative_speed() - speed).abs() > 0.001 {
        virtual_time.set_relative_speed(speed);
    }
}

pub(super) fn apply_bloom(cam_fx: Res<CameraFx>, mut cameras: Query<&mut Bloom>) {
    let intensity = 0.05 + cam_fx.bloom_boost * 0.22 + cam_fx.muzzle * 0.03;
    for mut bloom in &mut cameras {
        if (bloom.intensity - intensity).abs() > 0.004 {
            bloom.intensity = intensity;
        }
    }
}
