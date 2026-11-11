//! Throwable grenade variants — cycle with 5, throw with G.

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{Explode, LevelEntity, PlaySfx, Player, PlayerInput, GRAVITY};
use crate::doors::Door;
use crate::enemy::Enemy;
use crate::fx::{self, GoreBudget};
use crate::level::Level;
use crate::progression::Upgrades;
use crate::projectile::{ProjectileBillboard, ProjectileSprites};
use crate::props::Prop;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum GrenadeKind {
    Frag = 0,
    Sticky = 1,
    Cluster = 2,
    Concussion = 3,
}

pub struct GrenadeDef {
    pub name: &'static str,
    pub damage: f32,
    pub radius: f32,
    pub force: f32,
    pub fuse: f32,
    pub throw_speed: f32,
    pub start_count: u32,
    pub max_count: u32,
    pub sticky: bool,
    pub cluster: bool,
}

const DEFS: [GrenadeDef; 4] = [
    GrenadeDef {
        name: "FRAG",
        damage: 160.0,
        radius: 5.5,
        force: 22.0,
        fuse: 2.1,
        throw_speed: 18.0,
        start_count: 4,
        max_count: 10,
        sticky: false,
        cluster: false,
    },
    GrenadeDef {
        name: "STICKY",
        damage: 195.0,
        radius: 4.8,
        force: 18.0,
        fuse: 1.35,
        throw_speed: 16.5,
        start_count: 3,
        max_count: 8,
        sticky: true,
        cluster: false,
    },
    GrenadeDef {
        name: "CLUSTER",
        damage: 95.0,
        radius: 3.6,
        force: 14.0,
        fuse: 1.7,
        throw_speed: 17.0,
        start_count: 3,
        max_count: 8,
        sticky: false,
        cluster: true,
    },
    GrenadeDef {
        name: "CONCUSSION",
        damage: 70.0,
        radius: 8.5,
        force: 42.0,
        fuse: 1.55,
        throw_speed: 19.0,
        start_count: 3,
        max_count: 8,
        sticky: false,
        cluster: false,
    },
];

impl GrenadeKind {
    pub const ALL: [GrenadeKind; 4] = [
        GrenadeKind::Frag,
        GrenadeKind::Sticky,
        GrenadeKind::Cluster,
        GrenadeKind::Concussion,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn def(self) -> &'static GrenadeDef {
        &DEFS[self as usize]
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }
}

#[derive(Clone, Copy, Default)]
pub struct GrenadeSlot {
    pub owned: bool,
    pub count: u32,
}

/// Tap G shorter than this to cycle; hold longer then release to throw.
pub const THROW_HOLD: f32 = 0.18;

#[derive(Resource)]
pub struct GrenadeLoadout {
    pub slots: [GrenadeSlot; 4],
    pub current: GrenadeKind,
    pub cooldown: f32,
    pub swap_t: f32,
    /// Seconds G has been held this press.
    pub hold_t: f32,
    pub holding: bool,
}

impl Default for GrenadeLoadout {
    fn default() -> Self {
        let mut slots = [GrenadeSlot::default(); 4];
        let frag = GrenadeKind::Frag;
        slots[frag.index()] = GrenadeSlot {
            owned: true,
            count: frag.def().start_count,
        };
        Self {
            slots,
            current: frag,
            cooldown: 0.0,
            swap_t: 0.0,
            hold_t: 0.0,
            holding: false,
        }
    }
}

impl GrenadeLoadout {
    pub fn kind(&self) -> GrenadeKind {
        self.current
    }

    pub fn give(&mut self, kind: GrenadeKind) {
        let i = kind.index();
        let def = kind.def();
        if self.slots[i].owned {
            self.slots[i].count = (self.slots[i].count + def.start_count).min(def.max_count);
        } else {
            self.slots[i] = GrenadeSlot {
                owned: true,
                count: def.start_count,
            };
        }
        self.current = kind;
        self.swap_t = 0.25;
    }

    pub fn add_ammo_all(&mut self, fraction: f32) {
        for kind in GrenadeKind::ALL {
            let slot = &mut self.slots[kind.index()];
            if !slot.owned {
                continue;
            }
            let def = kind.def();
            let add = (def.max_count as f32 * fraction).ceil() as u32;
            slot.count = (slot.count + add).min(def.max_count);
        }
    }

    /// Ultrakill-style: press 5 to select / cycle owned grenade variants.
    pub fn select_cycle(&mut self) -> bool {
        let owned: Vec<GrenadeKind> = GrenadeKind::ALL
            .iter()
            .copied()
            .filter(|k| self.slots[k.index()].owned)
            .collect();
        if owned.is_empty() {
            return false;
        }
        if owned.len() == 1 {
            if self.current != owned[0] {
                self.current = owned[0];
                self.swap_t = 0.2;
                return true;
            }
            return false;
        }
        let pos = owned.iter().position(|k| *k == self.current).unwrap_or(0);
        let next = owned[(pos + 1) % owned.len()];
        if next == self.current {
            return false;
        }
        self.current = next;
        self.swap_t = 0.22;
        true
    }

    fn try_consume(&mut self) -> Option<&'static GrenadeDef> {
        let i = self.current.index();
        let slot = &mut self.slots[i];
        if !slot.owned || slot.count == 0 || self.cooldown > 0.0 {
            return None;
        }
        slot.count -= 1;
        self.cooldown = 0.55;
        Some(self.current.def())
    }
}

#[derive(Component)]
pub(super) struct ThrownGrenade {
    kind: GrenadeKind,
    vel: Vec3,
    fuse: f32,
    damage: f32,
    radius: f32,
    force: f32,
    sticky: bool,
    stuck: bool,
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
    nades.swap_t = (nades.swap_t - dt).max(0.0);

    if input.throw_grenade_held {
        if !nades.holding {
            nades.holding = true;
            nades.hold_t = 0.0;
        }
        nades.hold_t += dt;
        if nades.hold_t >= THROW_HOLD {
            let count = nades.slots[nades.current.index()].count;
            cam_fx.banner = format!("READY {} x{}", nades.current.name(), count);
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

    // Quick tap cycles owned grenade variants.
    if held < THROW_HOLD {
        if nades.select_cycle() {
            sfx.write(PlaySfx::ui(Sfx::Switch));
            cam_fx.say(format!("NADE: {}", nades.current.name()));
        }
        return;
    }

    let Ok((ptf, pl)) = player.single() else {
        return;
    };
    let Some(def) = nades.try_consume() else {
        let slot = nades.slots[nades.current.index()];
        if slot.count == 0 {
            cam_fx.say(format!("NO {} LEFT", nades.current.name()));
            sfx.write(PlaySfx::ui(Sfx::Empty));
        }
        return;
    };
    let eye = pl.eye_pos(ptf.translation);
    let mut dir = pl.look_dir();
    dir.y = (dir.y + 0.28).clamp(-0.35, 0.75);
    dir = dir.normalize_or_zero();
    let rot = Quat::from_euler(EulerRot::YXZ, pl.yaw, pl.pitch, 0.0);
    // Leave the hand from lower-right of the view (not from eye center).
    let muzzle = eye + rot * Vec3::new(0.26, -0.28, -0.42);
    let damage = def.damage * up.explosive;
    spawn_thrown_grenade(
        &mut commands,
        &assets,
        &sprites,
        nades.current,
        muzzle,
        dir * def.throw_speed + pl.vel * 0.35,
        damage,
        def.radius,
        def.force,
        def.fuse,
        def.sticky,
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
    kind: GrenadeKind,
    pos: Vec3,
    vel: Vec3,
    damage: f32,
    radius: f32,
    force: f32,
    fuse: f32,
    sticky: bool,
    bomblet: bool,
) {
    let size = if bomblet { 0.14 } else { 0.22 };
    let tint = match kind {
        GrenadeKind::Frag => assets.gold.clone(),
        GrenadeKind::Sticky => assets.magenta.clone(),
        GrenadeKind::Cluster => assets.fire.clone(),
        GrenadeKind::Concussion => assets.cyan.clone(),
    };
    let s = size * 2.4;
    commands.spawn((
        Mesh3d(assets.quad.clone()),
        MeshMaterial3d(sprites.bolt_for(assets, &tint)),
        Transform::from_translation(pos).with_scale(Vec3::new(s, s, 1.0)),
        PointLight {
            color: match kind {
                GrenadeKind::Frag => Color::srgb(1.0, 0.75, 0.2),
                GrenadeKind::Sticky => Color::srgb(1.0, 0.2, 0.85),
                GrenadeKind::Cluster => Color::srgb(1.0, 0.4, 0.05),
                GrenadeKind::Concussion => Color::srgb(0.3, 0.9, 1.0),
            },
            intensity: if bomblet { 40_000.0 } else { 90_000.0 },
            range: 3.5,
            shadows_enabled: false,
            ..default()
        },
        ThrownGrenade {
            kind,
            vel,
            fuse,
            damage,
            radius,
            force,
            sticky,
            stuck: false,
            bomblet,
            size,
            trail: 0.0,
        },
        ProjectileBillboard,
        LevelEntity,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_and_consume_owned_frags() {
        let mut nades = GrenadeLoadout::default();
        assert_eq!(nades.kind(), GrenadeKind::Frag);
        assert_eq!(nades.slots[GrenadeKind::Frag.index()].count, 4);
        assert!(nades.try_consume().is_some());
        assert_eq!(nades.slots[GrenadeKind::Frag.index()].count, 3);
        // Sticky not owned yet — cycling stays on Frag.
        assert!(!nades.select_cycle());
        nades.give(GrenadeKind::Sticky);
        assert_eq!(nades.kind(), GrenadeKind::Sticky);
        assert!(nades.select_cycle());
        assert_eq!(nades.kind(), GrenadeKind::Frag);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn grenade_update(
    mut commands: Commands,
    mut fx: ResMut<crate::fx::FxPool>,
    time: Res<Time>,
    level: Res<Level>,
    assets: Res<GameAssets>,
    sprites: Res<ProjectileSprites>,
    mut gore: ResMut<GoreBudget>,
    mut explosions: EventWriter<Explode>,
    mut nades: Query<(Entity, &mut Transform, &mut ThrownGrenade)>,
    enemies: Query<(&Transform, &Enemy), Without<ThrownGrenade>>,
    props: Query<(&Transform, &Prop), (Without<ThrownGrenade>, Without<Enemy>)>,
    doors: Query<(&Transform, &Door), (Without<ThrownGrenade>, Without<Enemy>, Without<Prop>)>,
) {
    let dt = time.delta_secs();
    let mut detonate: Vec<(Entity, Vec3, GrenadeKind, f32, f32, f32, bool)> = Vec::new();

    for (entity, mut tf, mut nade) in &mut nades {
        nade.fuse -= dt;
        if nade.fuse <= 0.0 {
            detonate.push((
                entity,
                tf.translation,
                nade.kind,
                nade.damage,
                nade.radius,
                nade.force,
                nade.kind.def().cluster && !nade.bomblet,
            ));
            continue;
        }

        if nade.stuck {
            fx::burst(
                &mut commands,
                &mut fx,
                &assets,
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
                // Push back slightly and bounce / stick.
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
                crate::projectile::cylinder_contains(
                    etf.translation,
                    e.radius,
                    e.height,
                    next,
                    nade.size,
                )
            });
            let prop_hit = props.iter().any(|(ptf, p)| {
                crate::projectile::cylinder_contains(
                    ptf.translation - Vec3::Y * p.height * 0.5,
                    p.radius,
                    p.height,
                    next,
                    nade.size,
                )
            });
            let door_hit = doors.iter().any(|(dtf, d)| {
                crate::projectile::cylinder_contains(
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
                // Arm a short stick fuse if still long.
                nade.fuse = nade.fuse.min(1.1);
            } else {
                // Bounce with damping.
                let vn = nade.vel.dot(hit_normal);
                if vn < 0.0 {
                    nade.vel -= hit_normal * (1.65 * vn);
                }
                nade.vel *= 0.55;
                if nade.vel.length() < 1.2 {
                    nade.vel = Vec3::ZERO;
                    // Resting on ground — still waits out fuse.
                }
            }
        }

        nade.trail -= dt;
        if nade.vel.length_squared() > 0.8 && nade.trail <= 0.0 {
            nade.trail = 0.06;
            fx::burst(
                &mut commands,
                &mut fx,
                &assets,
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

    for (entity, pos, kind, damage, radius, force, spawn_cluster) in detonate {
        commands.entity(entity).despawn();
        explosions.write(Explode {
            pos,
            radius,
            damage,
            by_player: true,
            force,
        });
        fx::spawn_impact_decal(
            &mut commands,
            &mut fx,
            &assets,
            &level,
            &mut gore,
            pos,
            Vec3::Y,
            true,
        );
        if spawn_cluster {
            for i in 0..5 {
                let ang = i as f32 * std::f32::consts::TAU / 5.0 + 0.4;
                let dir = Vec3::new(ang.cos(), 0.55, ang.sin()).normalize_or_zero();
                spawn_thrown_grenade(
                    &mut commands,
                    &assets,
                    &sprites,
                    kind,
                    pos + dir * 0.35 + Vec3::Y * 0.2,
                    dir * 9.5,
                    damage * 0.55,
                    radius * 0.7,
                    force * 0.7,
                    0.55 + i as f32 * 0.08,
                    false,
                    true,
                );
            }
        }
    }
}
