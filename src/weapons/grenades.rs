//! Single throwable grenade — tap G for a lob, hold G to charge a hard throw.
//! Uses the same upright cutout billboards as world pickups.

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{Explode, LevelEntity, PlaySfx, Player, PlayerInput, GRAVITY};
use crate::doors::Door;
use crate::enemy::Enemy;
use crate::fx::Fx;
use crate::item_sprites::{ItemIcon, ItemSprites};
use crate::level::Level;
use crate::progression::Upgrades;
use crate::projectile::cylinder_contains;
use crate::props::Prop;
use crate::sprite::Billboard;

pub const BASE_MAX: u32 = 10;
pub const BASE_START: u32 = 4;
pub const BASE_DAMAGE: f32 = 160.0;
pub const BASE_RADIUS: f32 = 5.5;
pub const BASE_FORCE: f32 = 22.0;
pub const BASE_FUSE: f32 = 2.1;

/// Soft lob (tap) and fully charged throw speeds.
const SPEED_SOFT: f32 = 13.5;
const SPEED_HARD: f32 = 32.0;
/// Extra upward kick: high for taps (arc), low for charged throws (line drive).
const LOB_SOFT: f32 = 0.58;
const LOB_HARD: f32 = 0.14;
/// Seconds of hold to reach full charge.
const CHARGE_TIME: f32 = 0.85;
/// Arcade bounce: keep horizontal speed, cut vertical.
const BOUNCE_REST: f32 = 0.52;
const BOUNCE_FRICTION: f32 = 0.88;
const STOP_SPEED: f32 = 1.6;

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

    pub fn charge(&self) -> f32 {
        (self.hold_t / CHARGE_TIME).clamp(0.0, 1.0)
    }

    fn try_consume(&mut self) -> bool {
        if self.count == 0 || self.cooldown > 0.0 {
            return false;
        }
        self.count -= 1;
        self.cooldown = 0.45;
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

fn nade_icon(sticky: bool, cluster: bool, force: f32, bomblet: bool) -> ItemIcon {
    if sticky {
        ItemIcon::NadeSticky
    } else if cluster && !bomblet {
        ItemIcon::NadeCluster
    } else if force > BASE_FORCE * 1.25 {
        ItemIcon::NadeConc
    } else {
        ItemIcon::NadeFrag
    }
}

fn nade_glow(icon: ItemIcon) -> Color {
    match icon {
        ItemIcon::NadeSticky => Color::srgb(1.0, 0.25, 0.9),
        ItemIcon::NadeCluster => Color::srgb(1.0, 0.45, 0.1),
        ItemIcon::NadeConc => Color::srgb(0.35, 0.95, 1.0),
        _ => Color::srgb(0.85, 1.0, 0.35),
    }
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
        let charge = nades.charge();
        let bars = (charge * 8.0).round() as usize;
        let meter: String = (0..8)
            .map(|i| if i < bars { '#' } else { '-' })
            .collect();
        cam_fx.banner = if charge >= 0.99 {
            format!("NADE MAX  [{meter}]  x{}", nades.count)
        } else if charge > 0.08 {
            format!("NADE CHARGE [{meter}]  x{}", nades.count)
        } else {
            format!("NADE READY  x{}", nades.count)
        };
        cam_fx.banner_t = cam_fx.banner_t.max(0.12);
    } else if !input.throw_grenade_released {
        nades.holding = false;
        nades.hold_t = 0.0;
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn grenade_throw(
    mut commands: Commands,
    assets: Res<GameAssets>,
    items: Res<ItemSprites>,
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
    // Only throw if this release ends a press we tracked (tap or charged).
    if !nades.holding && nades.hold_t <= 0.0 {
        return;
    }
    let charge = nades.charge();
    nades.holding = false;
    nades.hold_t = 0.0;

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
    let lob = LOB_SOFT + (LOB_HARD - LOB_SOFT) * charge;
    dir.y = (dir.y + lob).clamp(-0.25, 0.85);
    dir = dir.normalize_or_zero();
    let rot = Quat::from_euler(EulerRot::YXZ, pl.yaw, pl.pitch, 0.0);
    let muzzle = eye + rot * Vec3::new(0.22, -0.22, -0.38);

    let speed = SPEED_SOFT + (SPEED_HARD - SPEED_SOFT) * charge;
    let inherit = 0.22 + 0.18 * charge;
    let vel = dir * speed + pl.vel * inherit;

    let damage = BASE_DAMAGE * up.explosive * up.nade_damage * (0.92 + 0.18 * charge);
    let radius = BASE_RADIUS * (0.85 + 0.15 * up.explosive);
    let force = BASE_FORCE * up.nade_force * (0.9 + 0.25 * charge);
    let fuse = (BASE_FUSE * up.nade_fuse).max(0.7);

    spawn_thrown_grenade(
        &mut commands,
        &assets,
        &items,
        muzzle,
        vel,
        damage,
        radius,
        force,
        fuse,
        up.nade_sticky,
        up.nade_cluster,
        false,
    );
    sfx.write(PlaySfx::at(Sfx::Launcher, muzzle));
    cam_fx.punch(0.06 + 0.1 * charge, 1.2 + charge);
    if charge > 0.7 {
        cam_fx.say("HARD THROW");
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_thrown_grenade(
    commands: &mut Commands,
    assets: &GameAssets,
    items: &ItemSprites,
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
    let icon = nade_icon(sticky, cluster, force, bomblet);
    let glow = nade_glow(icon);
    let size = if bomblet { 0.28 } else { 0.42 };
    commands
        .spawn((
            Transform::from_translation(pos),
            Visibility::default(),
            PointLight {
                color: glow,
                intensity: if bomblet { 35_000.0 } else { 70_000.0 },
                range: 3.2,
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
        ))
        .with_children(|p| {
            // Same upright cutout style as world pickups / HUD nade icon.
            let scale = if bomblet { 0.55 } else { 0.85 };
            let world = icon.world_size() * scale;
            p.spawn((
                Mesh3d(assets.quad.clone()),
                MeshMaterial3d(items.mat(icon)),
                Transform::from_xyz(0.0, world.y * 0.5, 0.0)
                    .with_scale(Vec3::new(world.x, world.y, 1.0)),
            ));
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn grenade_update(
    mut commands: Commands,
    mut fx: Fx,
    time: Res<Time>,
    level: Res<Level>,
    assets: Res<GameAssets>,
    items: Res<ItemSprites>,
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
                tf.translation + Vec3::Y * 0.15,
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

        // Slightly floatier than the player so arcs read clearly.
        nade.vel.y -= GRAVITY * 0.88 * dt;
        let steps = 4;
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
                // Nudge out of the wall so we don't tunnel.
                hit_pos = Some(prev + hit_normal * 0.04);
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
                if hit_normal.length_squared() < 0.01 {
                    hit_normal = Vec3::Y;
                }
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
                    nade.vel -= hit_normal * ((1.0 + BOUNCE_REST) * vn);
                }
                // Keep forward momentum; damp only a little.
                let up = hit_normal * nade.vel.dot(hit_normal);
                let along = nade.vel - up;
                nade.vel = along * BOUNCE_FRICTION + up;
                if nade.vel.length() < STOP_SPEED && hit_normal.y > 0.5 {
                    nade.vel = Vec3::ZERO;
                    // Sit just above the floor so the billboard stays readable.
                    tf.translation.y = tf.translation.y.max(0.12);
                }
            }
        }

        nade.trail -= dt;
        if nade.vel.length_squared() > 1.0 && nade.trail <= 0.0 {
            nade.trail = 0.07;
            fx.burst(
                &assets.smoke,
                tf.translation,
                -nade.vel.normalize_or_zero(),
                1,
                1.1,
                0.1,
                0.3,
                -0.15,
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
                let dir = Vec3::new(ang.cos(), 0.65, ang.sin()).normalize_or_zero();
                spawn_thrown_grenade(
                    &mut commands,
                    &assets,
                    &items,
                    pos + dir * 0.35 + Vec3::Y * 0.25,
                    dir * 11.0,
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

    #[test]
    fn charge_ramps_with_hold() {
        let mut nades = GrenadeLoadout::default();
        assert!((nades.charge() - 0.0).abs() < 0.001);
        nades.hold_t = CHARGE_TIME * 0.5;
        assert!((nades.charge() - 0.5).abs() < 0.001);
        nades.hold_t = CHARGE_TIME * 2.0;
        assert!((nades.charge() - 1.0).abs() < 0.001);
    }
}
