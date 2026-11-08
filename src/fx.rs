//! Particles, tracers, flashes, explosions and screen feedback.

use bevy::prelude::*;
use rand::Rng;

use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{CameraFx, Explode, LevelEntity, PlaySfx, Player, Sim};
use crate::level::Level;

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

impl CameraFx {
    pub fn say(&mut self, text: impl Into<String>) {
        self.banner = text.into();
        self.banner_t = 1.6;
    }

    pub fn shake(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).min(1.0);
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
            life: 0.07,
            max: 0.07,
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

fn update_particles(
    mut commands: Commands,
    time: Res<Time>,
    level: Option<Res<Level>>,
    mut q: Query<(Entity, &mut Transform, &mut Particle)>,
) {
    let dt = time.delta_secs();
    for (e, mut tf, mut p) in &mut q {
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
                } else {
                    p.life = 0.0;
                }
                continue;
            }
            if level.point_solid(next) {
                p.vel.x *= -0.3;
                p.vel.z *= -0.3;
                p.vel.y *= 0.5;
                continue;
            }
        }
        tf.translation = next;
        tf.scale = Vec3::splat(p.size * (p.life / p.max).clamp(0.0, 1.0).sqrt());
        tf.rotate(Quat::from_rotation_y(dt * 6.0));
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

/// Visuals, sound and screen shake for every explosion. Damage is applied in `projectile::resolve_explosions`.
fn explosion_visuals(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut events: EventReader<Explode>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    player: Query<&Transform, With<Player>>,
) {
    let eye = player.single().map(|t| t.translation).unwrap_or(Vec3::ZERO);
    for ev in events.read() {
        spawn_fireball(&mut commands, &assets, ev.pos, ev.radius * 0.7);
        flash_light(
            &mut commands,
            ev.pos + Vec3::Y * 0.5,
            Color::srgb(1.0, 0.6, 0.25),
            6_000_000.0,
            0.35,
            ev.radius * 4.0,
        );
        burst(
            &mut commands,
            &assets,
            &assets.fire,
            ev.pos,
            Vec3::Y,
            26,
            ev.radius * 3.2,
            0.34,
            0.8,
            9.0,
            false,
        );
        burst(
            &mut commands,
            &assets,
            &assets.spark,
            ev.pos,
            Vec3::Y,
            18,
            ev.radius * 4.5,
            0.12,
            0.7,
            12.0,
            false,
        );
        burst(
            &mut commands,
            &assets,
            &assets.smoke,
            ev.pos + Vec3::Y * 0.5,
            Vec3::Y,
            14,
            ev.radius * 1.6,
            0.5,
            1.4,
            -1.5,
            false,
        );
        burst(
            &mut commands,
            &assets,
            &assets.debris,
            ev.pos,
            Vec3::Y,
            14,
            ev.radius * 3.0,
            0.22,
            2.0,
            18.0,
            true,
        );
        sfx.write(PlaySfx {
            sfx: Sfx::Explosion,
            pos: Some(ev.pos),
            volume: 1.0,
        });
        let d = ev.pos.distance(eye);
        cam_fx.shake((1.0 - d / (ev.radius * 4.0 + 8.0)).max(0.0) * 0.9);
    }
}

fn decay_fx(time: Res<Time>, mut fx: ResMut<CameraFx>) {
    let dt = time.delta_secs();
    fx.trauma = (fx.trauma - dt * 1.6).max(0.0);
    fx.hurt = (fx.hurt - dt * 1.8).max(0.0);
    fx.heal = (fx.heal - dt * 2.5).max(0.0);
    fx.hitmarker = (fx.hitmarker - dt * 7.0).max(0.0);
    fx.muzzle = (fx.muzzle - dt * 18.0).max(0.0);
    fx.banner_t = (fx.banner_t - dt).max(0.0);
    fx.recoil *= (1.0 - dt * 14.0).max(0.0);
    fx.fov_kick *= (1.0 - dt * 6.0).max(0.0);
}

pub struct FxPlugin;

impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                update_particles,
                update_tracers,
                update_lights,
                update_fireballs,
                explosion_visuals,
                decay_fx,
            )
                .in_set(Sim::Fx),
        );
    }
}
