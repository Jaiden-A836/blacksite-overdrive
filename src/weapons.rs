//! Weapon definitions, ammo, firing, reloading, melee and the first-person viewmodel.

use bevy::prelude::*;
use rand::Rng;

use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{
    CameraFx, GameCamera, Hit, HitKind, Noise, PlaySfx, Player, PlayerInput, RunEntity, Sim, Vitals,
};
use crate::enemy::Enemy;
use crate::fx;
use crate::level::Level;
use crate::progression::Upgrades;
use crate::projectile::spawn_rocket;
use crate::props::Prop;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeaponKind {
    Pistol,
    Smg,
    Rifle,
    Shotgun,
    Sniper,
    Launcher,
    Minigun,
}

pub struct WeaponDef {
    pub name: &'static str,
    pub damage: f32,
    pub pellets: u32,
    pub spread: f32,
    pub interval: f32,
    pub mag: u32,
    pub reload: f32,
    pub recoil: f32,
    pub auto: bool,
    pub knock: f32,
    pub range: f32,
    pub pierce: u32,
    pub rocket: bool,
    pub start_reserve: u32,
    pub max_reserve: u32,
    pub sfx: Sfx,
    pub shake: f32,
}

const DEFS: [WeaponDef; 7] = [
    WeaponDef {
        name: "M9 SIDEARM",
        damage: 26.0,
        pellets: 1,
        spread: 0.4,
        interval: 0.2,
        mag: 12,
        reload: 0.9,
        recoil: 1.8,
        auto: false,
        knock: 3.0,
        range: 120.0,
        pierce: 0,
        rocket: false,
        start_reserve: 96,
        max_reserve: 144,
        sfx: Sfx::Pistol,
        shake: 0.06,
    },
    WeaponDef {
        name: "MP7 SMG",
        damage: 12.0,
        pellets: 1,
        spread: 2.6,
        interval: 0.07,
        mag: 36,
        reload: 1.3,
        recoil: 0.9,
        auto: true,
        knock: 1.0,
        range: 90.0,
        pierce: 0,
        rocket: false,
        start_reserve: 180,
        max_reserve: 324,
        sfx: Sfx::Smg,
        shake: 0.04,
    },
    WeaponDef {
        name: "AR-15 RIFLE",
        damage: 26.0,
        pellets: 1,
        spread: 1.2,
        interval: 0.11,
        mag: 30,
        reload: 1.6,
        recoil: 1.5,
        auto: true,
        knock: 1.8,
        range: 140.0,
        pierce: 0,
        rocket: false,
        start_reserve: 150,
        max_reserve: 270,
        sfx: Sfx::Rifle,
        shake: 0.07,
    },
    WeaponDef {
        name: "SPAS-12 SHOTGUN",
        damage: 11.0,
        pellets: 10,
        spread: 6.5,
        interval: 0.78,
        mag: 6,
        reload: 1.9,
        recoil: 7.0,
        auto: false,
        knock: 2.6,
        range: 45.0,
        pierce: 0,
        rocket: false,
        start_reserve: 36,
        max_reserve: 60,
        sfx: Sfx::Shotgun,
        shake: 0.35,
    },
    WeaponDef {
        name: "RAILGUN SNIPER",
        damage: 150.0,
        pellets: 1,
        spread: 0.0,
        interval: 1.05,
        mag: 5,
        reload: 2.0,
        recoil: 5.0,
        auto: false,
        knock: 14.0,
        range: 300.0,
        pierce: 2,
        rocket: false,
        start_reserve: 20,
        max_reserve: 35,
        sfx: Sfx::Sniper,
        shake: 0.3,
    },
    WeaponDef {
        name: "HELLFIRE LAUNCHER",
        damage: 110.0,
        pellets: 1,
        spread: 0.0,
        interval: 0.85,
        mag: 4,
        reload: 2.0,
        recoil: 6.0,
        auto: false,
        knock: 0.0,
        range: 200.0,
        pierce: 0,
        rocket: true,
        start_reserve: 12,
        max_reserve: 24,
        sfx: Sfx::Launcher,
        shake: 0.3,
    },
    WeaponDef {
        name: "M134 MINIGUN",
        damage: 10.0,
        pellets: 1,
        spread: 3.6,
        interval: 0.045,
        mag: 150,
        reload: 3.2,
        recoil: 0.7,
        auto: true,
        knock: 0.9,
        range: 100.0,
        pierce: 0,
        rocket: false,
        start_reserve: 300,
        max_reserve: 450,
        sfx: Sfx::Minigun,
        shake: 0.05,
    },
];

impl WeaponKind {
    pub const ALL: [WeaponKind; 7] = [
        WeaponKind::Pistol,
        WeaponKind::Smg,
        WeaponKind::Rifle,
        WeaponKind::Shotgun,
        WeaponKind::Sniper,
        WeaponKind::Launcher,
        WeaponKind::Minigun,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn def(self) -> &'static WeaponDef {
        &DEFS[self as usize]
    }
}

#[derive(Clone, Copy, Default)]
pub struct Slot {
    pub owned: bool,
    pub mag: u32,
    pub reserve: u32,
}

#[derive(Resource)]
pub struct Arsenal {
    pub slots: [Slot; 7],
    pub current: usize,
    pub cooldown: f32,
    pub reload_left: f32,
    pub swap_t: f32,
    pub spin: f32,
    pub kick: f32,
    pub melee_t: f32,
}

impl Default for Arsenal {
    fn default() -> Self {
        let mut a = Self {
            slots: [Slot::default(); 7],
            current: 0,
            cooldown: 0.0,
            reload_left: 0.0,
            swap_t: 0.0,
            spin: 0.0,
            kick: 0.0,
            melee_t: 0.0,
        };
        for kind in [WeaponKind::Pistol, WeaponKind::Smg] {
            let def = kind.def();
            a.slots[kind.index()] = Slot {
                owned: true,
                mag: def.mag,
                reserve: def.start_reserve,
            };
        }
        a.current = WeaponKind::Smg.index();
        a
    }
}

impl Arsenal {
    pub fn kind(&self) -> WeaponKind {
        WeaponKind::ALL[self.current]
    }

    pub fn cap(kind: WeaponKind, mult: f32) -> u32 {
        (kind.def().max_reserve as f32 * mult) as u32
    }

    pub fn give(&mut self, kind: WeaponKind, mult: f32) {
        let i = kind.index();
        let def = kind.def();
        if self.slots[i].owned {
            let add = def.start_reserve / 2 + def.mag;
            self.slots[i].reserve = (self.slots[i].reserve + add).min(Self::cap(kind, mult));
        } else {
            self.slots[i] = Slot {
                owned: true,
                mag: def.mag,
                reserve: def.start_reserve,
            };
            self.current = i;
            self.reload_left = 0.0;
            self.swap_t = 0.3;
        }
    }

    pub fn add_ammo_all(&mut self, fraction: f32, mult: f32) {
        for kind in WeaponKind::ALL {
            let slot = &mut self.slots[kind.index()];
            if slot.owned {
                let add = (Self::cap(kind, mult) as f32 * fraction).ceil() as u32;
                slot.reserve = (slot.reserve + add).min(Self::cap(kind, mult));
            }
        }
    }

    fn select(&mut self, i: usize) -> bool {
        if i == self.current || !self.slots[i].owned {
            return false;
        }
        self.current = i;
        self.reload_left = 0.0;
        self.swap_t = 0.28;
        self.spin = 0.0;
        true
    }
}

struct Target {
    entity: Entity,
    base: Vec3,
    radius: f32,
    height: f32,
    head: Option<(Vec3, f32)>,
}

fn ray_sphere(o: Vec3, d: Vec3, c: Vec3, r: f32) -> Option<f32> {
    let oc = o - c;
    let b = oc.dot(d);
    let disc = b * b - (oc.dot(oc) - r * r);
    if disc < 0.0 {
        return None;
    }
    let t = -b - disc.sqrt();
    if t >= 0.0 {
        Some(t)
    } else {
        let t2 = -b + disc.sqrt();
        (t2 >= 0.0).then_some(0.0)
    }
}

fn ray_cylinder(o: Vec3, d: Vec3, base: Vec3, r: f32, h: f32) -> Option<f32> {
    let ox = o.x - base.x;
    let oz = o.z - base.z;
    let a = d.x * d.x + d.z * d.z;
    if a < 1e-6 {
        return None;
    }
    let b = 2.0 * (ox * d.x + oz * d.z);
    let c = ox * ox + oz * oz - r * r;
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return None;
    }
    let sq = disc.sqrt();
    for t in [(-b - sq) / (2.0 * a), (-b + sq) / (2.0 * a)] {
        if t < 0.0 {
            continue;
        }
        let y = o.y + d.y * t;
        if y >= base.y && y <= base.y + h {
            return Some(t);
        }
    }
    None
}

fn aim_ray(origin: Vec3, dir: Vec3, targets: &[Target], wall_t: f32) -> Vec<(f32, Entity, bool)> {
    let mut out = Vec::new();
    for t in targets {
        let head = t.head.and_then(|(c, r)| ray_sphere(origin, dir, c, r));
        let body = ray_cylinder(origin, dir, t.base, t.radius, t.height);
        let (dist, is_head) = match (head, body) {
            (Some(h), Some(b)) => (h.min(b), h <= b + 0.1),
            (Some(h), None) => (h, true),
            (None, Some(b)) => (b, false),
            (None, None) => continue,
        };
        if dist < wall_t {
            out.push((dist, t.entity, is_head));
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

fn weapon_handling(
    time: Res<Time>,
    input: Res<PlayerInput>,
    mut arsenal: ResMut<Arsenal>,
    up: Res<Upgrades>,
    mut sfx: EventWriter<PlaySfx>,
) {
    let dt = time.delta_secs();
    arsenal.cooldown = (arsenal.cooldown - dt).max(0.0);
    arsenal.swap_t = (arsenal.swap_t - dt).max(0.0);
    arsenal.kick = (arsenal.kick - dt * 10.0).max(0.0);
    arsenal.melee_t = (arsenal.melee_t - dt).max(0.0);

    if let Some(i) = input.select {
        if arsenal.select(i) {
            sfx.write(PlaySfx::ui(Sfx::Switch));
        }
    }
    if input.scroll != 0 {
        let n = WeaponKind::ALL.len() as i32;
        let mut i = arsenal.current as i32;
        for _ in 0..n {
            i = (i + input.scroll.signum()).rem_euclid(n);
            if arsenal.select(i as usize) {
                sfx.write(PlaySfx::ui(Sfx::Switch));
                break;
            }
        }
    }

    let kind = arsenal.kind();
    let def = kind.def();
    if arsenal.reload_left > 0.0 {
        arsenal.reload_left -= dt;
        if arsenal.reload_left <= 0.0 {
            arsenal.reload_left = 0.0;
            let slot = &mut arsenal.slots[kind.index()];
            let need = def.mag - slot.mag;
            let take = need.min(slot.reserve);
            slot.mag += take;
            slot.reserve -= take;
        }
    }
    let slot = arsenal.slots[kind.index()];
    let wants_reload = input.reload || (slot.mag == 0 && (input.fire_held || input.fire_pressed));
    if wants_reload
        && arsenal.reload_left <= 0.0
        && slot.mag < def.mag
        && slot.reserve > 0
        && arsenal.swap_t <= 0.0
    {
        arsenal.reload_left = def.reload * up.reload;
        sfx.write(PlaySfx::ui(Sfx::Reload));
    }

    if kind == WeaponKind::Minigun {
        if input.fire_held && arsenal.reload_left <= 0.0 {
            arsenal.spin = (arsenal.spin + dt * 2.4).min(1.0);
        } else {
            arsenal.spin = (arsenal.spin - dt * 3.0).max(0.0);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn weapon_fire(
    mut commands: Commands,
    input: Res<PlayerInput>,
    mut arsenal: ResMut<Arsenal>,
    up: Res<Upgrades>,
    vitals: Res<Vitals>,
    level: Res<Level>,
    assets: Res<GameAssets>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    mut hits: EventWriter<Hit>,
    mut noise: EventWriter<Noise>,
    mut player: Query<(&Transform, &mut Player)>,
    enemies: Query<(Entity, &Transform, &Enemy)>,
    props: Query<(Entity, &Transform, &Prop), Without<Enemy>>,
) {
    let Ok((ptf, mut pl)) = player.single_mut() else {
        return;
    };
    let kind = arsenal.kind();
    let def = kind.def();
    let wants = if def.auto {
        input.fire_held
    } else {
        input.fire_pressed
    };
    cam_fx.zoom = kind == WeaponKind::Sniper && input.aim_held;
    if !wants || arsenal.cooldown > 0.0 || arsenal.swap_t > 0.0 || arsenal.reload_left > 0.0 {
        return;
    }
    if kind == WeaponKind::Minigun && arsenal.spin < 0.6 {
        return;
    }
    let slot = &mut arsenal.slots[kind.index()];
    if slot.mag == 0 {
        if input.fire_pressed {
            sfx.write(PlaySfx::ui(Sfx::Empty));
        }
        return;
    }
    slot.mag -= 1;
    arsenal.cooldown = def.interval / up.fire_rate;
    arsenal.kick = (arsenal.kick + 0.6 + def.recoil * 0.08).min(1.6);

    let mut rng = rand::thread_rng();
    let origin = pl.eye_pos(ptf.translation);
    let rot = Quat::from_euler(EulerRot::YXZ, pl.yaw, pl.pitch, 0.0);
    let forward = rot * Vec3::NEG_Z;
    let muzzle = origin + rot * Vec3::new(0.22, -0.18, -0.9);

    let aiming = cam_fx.zoom;
    cam_fx.recoil += def.recoil * if aiming { 0.5 } else { 1.0 };
    pl.pitch = (pl.pitch + def.recoil.to_radians() * 0.22).min(1.5);
    cam_fx.shake(def.shake);
    cam_fx.muzzle = 1.0;
    sfx.write(PlaySfx::ui(def.sfx));
    noise.write(Noise {
        pos: ptf.translation,
        radius: 36.0,
    });

    let mut damage_mult = up.damage * if vitals.dmg_boost > 0.0 { 1.5 } else { 1.0 };
    match kind {
        WeaponKind::Shotgun => damage_mult *= up.shotgun,
        WeaponKind::Smg | WeaponKind::Rifle | WeaponKind::Minigun => damage_mult *= up.suppressor,
        _ => {}
    }

    if def.rocket {
        spawn_rocket(
            &mut commands,
            &assets,
            muzzle,
            forward,
            def.damage * damage_mult,
        );
        return;
    }

    let mut targets: Vec<Target> = enemies
        .iter()
        .map(|(entity, tf, e)| Target {
            entity,
            base: tf.translation,
            radius: e.radius,
            height: e.height,
            head: Some((
                tf.translation + Vec3::Y * (e.height - 0.28 * (e.height / 1.85)),
                0.27 * (e.height / 1.85),
            )),
        })
        .collect();
    targets.extend(props.iter().map(|(entity, tf, p)| Target {
        entity,
        base: tf.translation - Vec3::Y * p.height * 0.5,
        radius: p.radius,
        height: p.height,
        head: None,
    }));

    let pellets = def.pellets
        + if kind == WeaponKind::Shotgun {
            up.shotgun_pellets
        } else {
            0
        };
    let spread = if aiming { def.spread * 0.3 } else { def.spread };
    for n in 0..pellets {
        let dir = if spread > 0.0 {
            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
            let radius = rng.gen::<f32>().sqrt() * spread.to_radians();
            let offset =
                rot * Vec3::new(angle.cos() * radius.tan(), angle.sin() * radius.tan(), 0.0);
            (forward + offset).normalize()
        } else {
            forward
        };
        let wall_t = level.ray(origin, dir, def.range);
        let found = aim_ray(origin, dir, &targets, wall_t);
        let mut end_t = wall_t;
        for (pierced, (t, entity, head)) in found.into_iter().enumerate() {
            let mut dmg = def.damage * damage_mult;
            if kind == WeaponKind::Shotgun || kind == WeaponKind::Smg {
                dmg *= (1.0 - 0.55 * t / def.range).max(0.35);
            }
            if head {
                dmg *= 1.8 * up.headshot;
            }
            if rng.gen::<f32>() < up.crit {
                dmg *= 1.8;
            }
            hits.write(Hit {
                target: entity,
                damage: dmg,
                dir,
                knockback: def.knock,
                headshot: head,
                point: origin + dir * t,
                kind: HitKind::Bullet,
            });
            if pierced >= def.pierce as usize {
                end_t = t;
                break;
            }
        }
        let end = origin + dir * end_t;
        if n < 4 || pellets == 1 {
            let width = if kind == WeaponKind::Sniper {
                0.06
            } else {
                0.025
            };
            let mat = if kind == WeaponKind::Sniper {
                &assets.cyan
            } else {
                &assets.spark
            };
            fx::spawn_tracer(&mut commands, &assets, muzzle, end, width, mat);
        }
        if end_t >= wall_t - 0.01 && wall_t < def.range {
            let normal = -dir;
            fx::burst(
                &mut commands,
                &assets,
                &assets.spark,
                end,
                normal,
                3,
                5.0,
                0.07,
                0.3,
                14.0,
                false,
            );
            if n < 3 {
                fx::burst(
                    &mut commands,
                    &assets,
                    &assets.smoke,
                    end,
                    normal,
                    1,
                    1.0,
                    0.18,
                    0.5,
                    -0.5,
                    false,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn melee_attack(
    input: Res<PlayerInput>,
    up: Res<Upgrades>,
    vitals: Res<Vitals>,
    mut arsenal: ResMut<Arsenal>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    mut hits: EventWriter<Hit>,
    mut player: Query<(&Transform, &mut Player)>,
    enemies: Query<(Entity, &Transform, &Enemy)>,
    props: Query<(Entity, &Transform, &Prop), Without<Enemy>>,
) {
    let Ok((ptf, mut pl)) = player.single_mut() else {
        return;
    };
    pl.melee_cd = (pl.melee_cd - 0.0).max(0.0);
    if !input.melee || pl.melee_cd > 0.0 {
        return;
    }
    pl.melee_cd = 0.5;
    arsenal.melee_t = 0.25;
    sfx.write(PlaySfx::ui(Sfx::Melee));
    let origin = pl.eye_pos(ptf.translation);
    let forward = pl.look_dir();
    let flat = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
    let damage = 60.0 * up.melee * if vitals.dmg_boost > 0.0 { 1.5 } else { 1.0 };
    let mut connected = false;
    let candidates = enemies
        .iter()
        .map(|(e, tf, en)| (e, tf.translation + Vec3::Y * en.height * 0.5, en.radius))
        .chain(props.iter().map(|(e, tf, p)| (e, tf.translation, p.radius)));
    for (entity, center, radius) in candidates {
        let to = center - origin;
        let dist = to.length();
        if dist > 3.4 + radius || to.normalize_or_zero().dot(forward) < 0.35 {
            continue;
        }
        connected = true;
        hits.write(Hit {
            target: entity,
            damage,
            dir: (flat + Vec3::Y * 0.15).normalize_or_zero(),
            knockback: 17.0,
            headshot: false,
            point: center,
            kind: HitKind::Melee,
        });
    }
    if connected {
        cam_fx.shake(0.3);
    }
}

#[derive(Component)]
pub struct ViewModel {
    kind: usize,
}

#[derive(Component)]
struct MuzzleFlash;

#[derive(Component)]
struct MuzzleLight;

const VIEW_BASE: Vec3 = Vec3::new(0.27, -0.27, -0.55);

fn viewmodel_parts(kind: WeaponKind) -> (Vec<(Vec3, Vec3, u8)>, f32) {
    // (offset, size, material: 0 dark, 1 mid, 2 accent); returns muzzle z.
    match kind {
        WeaponKind::Pistol => (
            vec![
                (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.06, 0.07, 0.3), 0),
                (Vec3::new(0.0, -0.09, 0.08), Vec3::new(0.05, 0.13, 0.07), 1),
                (Vec3::new(0.0, 0.045, -0.05), Vec3::new(0.02, 0.02, 0.02), 2),
            ],
            -0.17,
        ),
        WeaponKind::Smg => (
            vec![
                (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.07, 0.09, 0.4), 0),
                (Vec3::new(0.0, -0.12, 0.04), Vec3::new(0.04, 0.16, 0.06), 1),
                (Vec3::new(0.0, -0.07, 0.14), Vec3::new(0.05, 0.1, 0.06), 1),
                (Vec3::new(0.0, 0.0, -0.3), Vec3::new(0.03, 0.03, 0.2), 1),
                (Vec3::new(0.0, 0.065, 0.0), Vec3::new(0.03, 0.03, 0.25), 2),
            ],
            -0.42,
        ),
        WeaponKind::Rifle => (
            vec![
                (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.07, 0.1, 0.55), 0),
                (Vec3::new(0.0, 0.0, -0.45), Vec3::new(0.035, 0.035, 0.38), 1),
                (Vec3::new(0.0, -0.1, 0.0), Vec3::new(0.05, 0.16, 0.08), 1),
                (Vec3::new(0.0, -0.02, 0.4), Vec3::new(0.06, 0.12, 0.28), 1),
                (Vec3::new(0.0, 0.08, -0.05), Vec3::new(0.04, 0.05, 0.2), 2),
            ],
            -0.66,
        ),
        WeaponKind::Shotgun => (
            vec![
                (Vec3::new(0.0, 0.0, -0.1), Vec3::new(0.06, 0.06, 0.8), 1),
                (Vec3::new(0.0, -0.06, -0.08), Vec3::new(0.05, 0.05, 0.7), 0),
                (Vec3::new(0.0, -0.06, -0.22), Vec3::new(0.08, 0.07, 0.22), 2),
                (Vec3::new(0.0, -0.03, 0.4), Vec3::new(0.07, 0.12, 0.3), 1),
            ],
            -0.52,
        ),
        WeaponKind::Sniper => (
            vec![
                (Vec3::new(0.0, 0.0, -0.1), Vec3::new(0.07, 0.1, 0.6), 0),
                (Vec3::new(0.0, 0.0, -0.7), Vec3::new(0.035, 0.035, 0.7), 1),
                (Vec3::new(0.0, 0.1, -0.1), Vec3::new(0.06, 0.06, 0.28), 2),
                (Vec3::new(0.0, -0.02, 0.4), Vec3::new(0.07, 0.14, 0.3), 1),
            ],
            -1.05,
        ),
        WeaponKind::Launcher => (
            vec![
                (Vec3::new(0.0, 0.02, -0.15), Vec3::new(0.17, 0.17, 0.85), 1),
                (Vec3::new(0.0, 0.02, -0.6), Vec3::new(0.2, 0.2, 0.1), 2),
                (Vec3::new(0.0, -0.13, 0.05), Vec3::new(0.05, 0.14, 0.07), 0),
                (Vec3::new(0.0, 0.14, -0.1), Vec3::new(0.04, 0.05, 0.2), 0),
            ],
            -0.68,
        ),
        WeaponKind::Minigun => (
            vec![
                (Vec3::new(0.0, 0.0, 0.05), Vec3::new(0.14, 0.14, 0.4), 0),
                (
                    Vec3::new(0.035, 0.035, -0.4),
                    Vec3::new(0.035, 0.035, 0.5),
                    1,
                ),
                (
                    Vec3::new(-0.035, 0.035, -0.4),
                    Vec3::new(0.035, 0.035, 0.5),
                    1,
                ),
                (
                    Vec3::new(0.035, -0.035, -0.4),
                    Vec3::new(0.035, 0.035, 0.5),
                    1,
                ),
                (
                    Vec3::new(-0.035, -0.035, -0.4),
                    Vec3::new(0.035, 0.035, 0.5),
                    1,
                ),
                (Vec3::new(0.0, 0.12, 0.05), Vec3::new(0.05, 0.08, 0.3), 2),
            ],
            -0.66,
        ),
    }
}

fn viewmodel_sync(
    mut commands: Commands,
    arsenal: Res<Arsenal>,
    assets: Res<GameAssets>,
    camera: Query<Entity, With<GameCamera>>,
    views: Query<(Entity, &ViewModel)>,
) {
    let Ok(cam) = camera.single() else {
        return;
    };
    if views.iter().any(|(_, v)| v.kind == arsenal.current) && views.iter().count() == 1 {
        return;
    }
    for (e, _) in &views {
        commands.entity(e).despawn();
    }
    let (parts, muzzle_z) = viewmodel_parts(arsenal.kind());
    let root = commands
        .spawn((
            Transform::from_translation(VIEW_BASE),
            Visibility::default(),
            ViewModel {
                kind: arsenal.current,
            },
            RunEntity,
        ))
        .with_children(|p| {
            for (offset, size, mat) in parts {
                let material = match mat {
                    0 => assets.gun_dark.clone(),
                    1 => assets.gun_mid.clone(),
                    _ => assets.gold.clone(),
                };
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(material),
                    Transform::from_translation(offset).with_scale(size),
                ));
            }
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(assets.spark.clone()),
                Transform::from_xyz(0.0, 0.0, muzzle_z - 0.05).with_scale(Vec3::splat(0.14)),
                Visibility::Hidden,
                MuzzleFlash,
            ));
            p.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.8, 0.45),
                    intensity: 0.0,
                    range: 14.0,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, 0.05, muzzle_z - 0.3),
                MuzzleLight,
            ));
        })
        .id();
    commands.entity(cam).add_child(root);
}

#[allow(clippy::type_complexity)]
fn viewmodel_anim(
    time: Res<Time>,
    arsenal: Res<Arsenal>,
    cam_fx: Res<CameraFx>,
    player: Query<&Player>,
    mut views: Query<&mut Transform, (With<ViewModel>, Without<MuzzleFlash>, Without<MuzzleLight>)>,
    mut flashes: Query<
        (&mut Visibility, &mut Transform),
        (With<MuzzleFlash>, Without<ViewModel>, Without<MuzzleLight>),
    >,
    mut lights: Query<&mut PointLight, With<MuzzleLight>>,
) {
    let Ok(mut tf) = views.single_mut() else {
        return;
    };
    let t = time.elapsed_secs();
    let (speed, bob, sliding) = player
        .single()
        .map(|p| {
            (
                Vec3::new(p.vel.x, 0.0, p.vel.z).length(),
                p.bob,
                p.slide_t > 0.0,
            )
        })
        .unwrap_or((0.0, 0.0, false));
    let move_k = (speed / 10.0).min(1.3);
    let kind = arsenal.kind();
    let def = kind.def();
    let mut pos = VIEW_BASE;
    pos.x += (bob * 0.5).cos() * 0.012 * move_k;
    pos.y += (bob).sin().abs() * 0.015 * move_k + (t * 1.3).sin() * 0.003;
    pos.z += arsenal.kick * 0.045;
    let mut pitch = arsenal.kick * 0.045 * (1.0 + def.recoil * 0.1);
    let mut roll = 0.0;
    let mut yaw = 0.0;

    if arsenal.swap_t > 0.0 {
        let k = (arsenal.swap_t / 0.28).min(1.0);
        pos.y -= k * 0.3;
        pitch -= k * 0.5;
    }
    if arsenal.reload_left > 0.0 {
        let total = def.reload.max(0.1);
        let phase = (1.0 - arsenal.reload_left / total).clamp(0.0, 1.0);
        let dip = (phase * std::f32::consts::PI).sin();
        pos.y -= dip * 0.22;
        pitch -= dip * 0.55;
        roll += dip * 0.5;
    }
    if arsenal.melee_t > 0.0 {
        let k = 1.0 - arsenal.melee_t / 0.25;
        let swing = (k * std::f32::consts::PI).sin();
        pos.x -= swing * 0.3;
        pos.z -= swing * 0.25;
        yaw += swing * 0.9;
        roll -= swing * 0.5;
    }
    if sliding {
        roll += 0.25;
        pos.y -= 0.03;
    }
    tf.translation = pos;
    tf.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);

    for (mut vis, mut ftf) in &mut flashes {
        *vis = if cam_fx.muzzle > 0.4 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        ftf.rotation = Quat::from_rotation_z(t * 40.0);
        ftf.scale = Vec3::splat(0.1 + cam_fx.muzzle * 0.12);
    }
    for mut light in &mut lights {
        light.intensity = cam_fx.muzzle * 600_000.0;
    }
}

pub struct WeaponPlugin;

impl Plugin for WeaponPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Arsenal>()
            .add_systems(
                Update,
                (weapon_handling, weapon_fire, melee_attack)
                    .chain()
                    .in_set(Sim::Combat),
            )
            .add_systems(
                Update,
                (viewmodel_sync, viewmodel_anim).chain().in_set(Sim::Camera),
            );
    }
}
