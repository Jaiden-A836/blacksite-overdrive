//! Single throwable grenade — hold G to throw. Behavior upgrades via skills/shop.

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{Explode, LevelEntity, PlaySfx, Player, PlayerInput, GRAVITY};
use crate::doors::Door;
use crate::enemy::Enemy;
use crate::fx::Fx;
use crate::level::Level;
use crate::progression::Upgrades;
use crate::projectile::{cylinder_contains, Bolt, ProjectileSprites};
use crate::props::Prop;
use crate::sprite::Billboard;

pub const BASE_MAX: u32 = 10;
pub const BASE_START: u32 = 4;
pub const BASE_DAMAGE: f32 = 160.0;
pub const BASE_RADIUS: f32 = 5.5;
pub const BASE_FORCE: f32 = 22.0;
pub const BASE_FUSE: f32 = 2.1;
pub const THROW_SPEED: f32 = 18.0;

/// Hold longer than this then release to throw.
pub const THROW_HOLD: f32 = 0.18;

#[derive(Resource)]
pub struct GrenadeLoadout {
    pub count: u32,
    pub cooldown: f32,
    pub hold_t: f32,
    pub holding: bool,
}

impl Default for GrenadeLoadout {
    fn default() -> Self {
        Self {
            count: BASE_START,
            cooldown: 0.0,
            hold_t: 0.0,
            holding: false,
        }
    }
}

impl GrenadeLoadout {
    pub fn max_count(up: &Upgrades) -> u32 {
        BASE_MAX + up.nade_cap
    }

    pub fn give(&mut self, up: &Upgrades) {
        let max = Self::max_count(up);
        self.count = (self.count + BASE_START).min(max);
    }

    pub fn add_ammo(&mut self, fraction: f32, up: &Upgrades) {
        let max = Self::max_count(up);
        let add = (max as f32 * fraction).ceil() as u32;
        self.count = (self.count + add).min(max);
    }

    pub fn refill_full(&mut self) {
        self.count = BASE_MAX;
    }

    pub fn refill_full_up(&mut self, up: &Upgrades) {
        self.count = Self::max_count(up);
    }

    fn try_consume(&mut self) -> bool {
        if self.count == 0 || self.cooldown > 0.0 {
            return false;
        }
        self.count -= 1;
        self.cooldown = 0.55;
        true
    }
}

#[derive(Component)]
pub(super) struct ThrownGrenade {
    vel: Vec3,
    fuse: f32,
    damage: f32,
    radius: f32,
    force: f32,
    sticky: bool,
    stuck: bool,
    cluster: bool,
    /// Cluster bomblet — no further submunitions.
    bomblet: bool,
    size: f32,
    trail: f32,
}

pub(super) fn grenade_handling(
    time: Res<Time>,
    input: Res<PlayerInput>,
    mut nades: ResMut<GrenadeLoadout>,
    mut cam_fx: ResMut<crate::core::CameraFx>,
) {
    let dt = time.delta_secs();
    nades.cooldown = (nades.cooldown - dt).max(0.0);

    if input.throw_grenade_held {
        if !nades.holding {
            nades.holding = true;
            nades.hold_t = 0.0;
        }
        nades.hold_t += dt;
        if nades.hold_t >= THROW_HOLD {
            cam_fx.banner = format!("READY GRENADE x{}", nades.count);
            cam_fx.banner_t = cam_fx.banner_t.max(0.12);
        }
    } else if !input.throw_grenade_released {
        nades.holding = false;
        nades.hold_t = 0.0;
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn grenade_throw(
    mut commands: Commands,
    assets: Res<GameAssets>,
    sprites: Res<ProjectileSprites>,
    input: Res<PlayerInput>,
    up: Res<Upgrades>,
    mut nades: ResMut<GrenadeLoadout>,
    mut sfx: EventWriter<PlaySfx>,
    mut cam_fx: ResMut<crate::core::CameraFx>,
    player: Query<(&Transform, &Player)>,
) {
    if !input.throw_grenade_released {
        return;
    }
    let held = nades.hold_t;
    nades.holding = false;
    nades.hold_t = 0.0;

    // Quick tap does nothing — hold to throw.
    if held < THROW_HOLD {
        return;
    }

    let Ok((ptf, pl)) = player.single() else {
        return;
    };
    if !nades.try_consume() {
        if nades.count == 0 {
            cam_fx.say("NO GRENADES");
            sfx.write(PlaySfx::ui(Sfx::Empty));
        }
        return;
    }
    let eye = pl.eye_pos(ptf.translation);
    let mut dir = pl.look_dir();
    dir.y = (dir.y + 0.28).clamp(-0.35, 0.75);
    dir = dir.normalize_or_zero();
    let rot = Quat::from_euler(EulerRot::YXZ, pl.yaw, pl.pitch, 0.0);
    let muzzle = eye + rot * Vec3::new(0.26, -0.28, -0.42);
    let damage = BASE_DAMAGE * up.explosive * up.nade_damage;
    let radius = BASE_RADIUS * (0.85 + 0.15 * up.explosive);
    let force = BASE_FORCE * up.nade_force;
    let fuse = (BASE_FUSE * up.nade_fuse).max(0.7);
    spawn_thrown_grenade(
        &mut commands,
        &assets,
        &sprites,
        muzzle,
        dir * THROW_SPEED + pl.vel * 0.35,
        damage,
        radius,
        force,
        fuse,
        up.nade_sticky,
        up.nade_cluster,
        false,
    );
    sfx.write(PlaySfx::at(Sfx::Launcher, muzzle));
    cam_fx.punch(0.08, 1.4);
}

#[allow(clippy::too_many_arguments)]
fn spawn_thrown_grenade(
    commands: &mut Commands,
    assets: &GameAssets,
    sprites: &ProjectileSprites,
    pos: Vec3,
    vel: Vec3,
    damage: f32,
    radius: f32,
    force: f32,
    fuse: f32,
    sticky: bool,
    cluster: bool,
    bomblet: bool,
) {
    let size = if bomblet { 0.14 } else { 0.22 };
    let (bolt, glow) = if sticky {
        (Bolt::Magenta, Color::srgb(1.0, 0.2, 0.85))
    } else if cluster && !bomblet {
        (Bolt::Fire, Color::srgb(1.0, 0.4, 0.05))
    } else if force > BASE_FORCE * 1.3 {
        (Bolt::Cyan, Color::srgb(0.3, 0.9, 1.0))
    } else {
        (Bolt::Gold, Color::srgb(1.0, 0.75, 0.2))
    };
    let s = size * 2.4;
    commands.spawn((
        Mesh3d(assets.quad.clone()),
        MeshMaterial3d(sprites.bolt(bolt)),
        Transform::from_translation(pos).with_scale(Vec3::new(s, s, 1.0)),
        PointLight {
            color: glow,
            intensity: if bomblet { 40_000.0 } else { 90_000.0 },
            range: 3.5,
            shadows_enabled: false,
            ..default()
        },
        ThrownGrenade {
            vel,
            fuse,
            damage,
            radius,
            force,
            sticky,
            stuck: false,
            cluster,
            bomblet,
            size,
            trail: 0.0,
        },
        Billboard,
        LevelEntity,
    ));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn grenade_update(
    mut commands: Commands,
    mut fx: Fx,
    time: Res<Time>,
    level: Res<Level>,
    assets: Res<GameAssets>,
    sprites: Res<ProjectileSprites>,
    mut explosions: EventWriter<Explode>,
    mut nades: Query<(Entity, &mut Transform, &mut ThrownGrenade)>,
    enemies: Query<(&Transform, &Enemy), Without<ThrownGrenade>>,
    props: Query<(&Transform, &Prop), (Without<ThrownGrenade>, Without<Enemy>)>,
    doors: Query<(&Transform, &Door), (Without<ThrownGrenade>, Without<Enemy>, Without<Prop>)>,
) {
    let dt = time.delta_secs();
    let mut detonate: Vec<(Entity, Vec3, f32, f32, f32, bool)> = Vec::new();

    for (entity, mut tf, mut nade) in &mut nades {
        nade.fuse -= dt;
        if nade.fuse <= 0.0 {
            detonate.push((
                entity,
                tf.translation,
                nade.damage,
                nade.radius,
                nade.force,
                nade.cluster && !nade.bomblet,
            ));
            continue;
        }

        if nade.stuck {
            fx.burst(
                &assets.spark,
                tf.translation,
                Vec3::Y,
                1,
                1.5,
                0.05,
                0.15,
                0.0,
                false,
            );
            continue;
        }

        nade.vel.y -= GRAVITY * dt;
        let steps = 3;
        let step = nade.vel * dt / steps as f32;
        let mut hit_pos = None;
        let mut hit_normal = Vec3::Y;
        for _ in 0..steps {
            let next = tf.translation + step;
            if level.point_solid(next) {
                let prev = tf.translation;
                let try_x = Vec3::new(next.x, prev.y, prev.z);
                let try_z = Vec3::new(prev.x, prev.y, next.z);
                let try_y = Vec3::new(prev.x, next.y, prev.z);
                hit_normal = if level.point_solid(try_y) {
                    if nade.vel.y < 0.0 {
                        Vec3::Y
                    } else {
                        Vec3::NEG_Y
                    }
                } else if level.point_solid(try_x) {
                    Vec3::new(-nade.vel.x.signum(), 0.0, 0.0)
                } else if level.point_solid(try_z) {
                    Vec3::new(0.0, 0.0, -nade.vel.z.signum())
                } else {
                    -nade.vel.normalize_or_zero()
                };
                hit_pos = Some(prev);
                break;
            }
            let enemy_hit = enemies.iter().any(|(etf, e)| {
                cylinder_contains(etf.translation, e.radius, e.height, next, nade.size)
            });
            let prop_hit = props.iter().any(|(ptf, p)| {
                cylinder_contains(
                    ptf.translation - Vec3::Y * p.height * 0.5,
                    p.radius,
                    p.height,
                    next,
                    nade.size,
                )
            });
            let door_hit = doors.iter().any(|(dtf, d)| {
                cylinder_contains(
                    dtf.translation - Vec3::Y * d.height * 0.5,
                    d.radius,
                    d.height,
                    next,
                    nade.size,
                )
            });
            if enemy_hit || prop_hit || door_hit {
                hit_pos = Some(next);
                hit_normal = -nade.vel.normalize_or_zero();
                break;
            }
            tf.translation = next;
        }

        if let Some(pos) = hit_pos {
            tf.translation = pos;
            if nade.sticky {
                nade.stuck = true;
                nade.vel = Vec3::ZERO;
                nade.fuse = nade.fuse.min(1.1);
            } else {
                let vn = nade.vel.dot(hit_normal);
                if vn < 0.0 {
                    nade.vel -= hit_normal * (1.65 * vn);
                }
                nade.vel *= 0.55;
                if nade.vel.length() < 1.2 {
                    nade.vel = Vec3::ZERO;
                }
            }
        }

        nade.trail -= dt;
        if nade.vel.length_squared() > 0.8 && nade.trail <= 0.0 {
            nade.trail = 0.06;
            fx.burst(
                &assets.smoke,
                tf.translation,
                -nade.vel.normalize_or_zero(),
                1,
                1.2,
                0.12,
                0.35,
                -0.2,
                false,
            );
        }
    }

    for (entity, pos, damage, radius, force, spawn_cluster) in detonate {
        commands.entity(entity).despawn();
        explosions.write(Explode {
            pos,
            radius,
            damage,
            by_player: true,
            force,
        });
        fx.impact_decal(&level, pos, Vec3::Y, true);
        if spawn_cluster {
            for i in 0..5 {
                let ang = i as f32 * std::f32::consts::TAU / 5.0 + 0.4;
                let dir = Vec3::new(ang.cos(), 0.55, ang.sin()).normalize_or_zero();
                spawn_thrown_grenade(
                    &mut commands,
                    &assets,
                    &sprites,
                    pos + dir * 0.35 + Vec3::Y * 0.2,
                    dir * 9.5,
                    damage * 0.55,
                    radius * 0.7,
                    force * 0.7,
                    0.55 + i as f32 * 0.08,
                    false,
                    false,
                    true,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consume_grenades() {
        let mut nades = GrenadeLoadout::default();
        assert_eq!(nades.count, BASE_START);
        assert!(nades.try_consume());
        assert_eq!(nades.count, BASE_START - 1);
    }
}
