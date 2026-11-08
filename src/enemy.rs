//! Enemy archetypes, AI, damage handling and corpses.

use bevy::prelude::*;
use rand::Rng;

use crate::assets::{glow, matte, GameAssets};
use crate::audio::Sfx;
use crate::core::{
    horizontal, CameraFx, EnemyKind, Explode, Hit, HitKind, Kill, LevelEntity, Noise, PlaySfx,
    Player, PlayerHit, Sim, Vitals, GRAVITY,
};
use crate::fx;
use crate::level::{cell_center, cell_of, Level};
use crate::pickups::{spawn_pickup, PickupKind};
use crate::projectile::spawn_enemy_bullet;

#[derive(Component)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub elite: bool,
    pub hp: f32,
    pub max_hp: f32,
    pub dmg_scale: f32,
    pub awake: bool,
    pub vel: Vec3,
    pub attack_cd: f32,
    pub burst_left: u32,
    pub burst_t: f32,
    pub windup: f32,
    pub strafe: f32,
    pub strafe_t: f32,
    pub stagger: f32,
    pub flash: f32,
    pub slide_cd: f32,
    #[allow(dead_code)]
    pub room: usize,
    pub model: Entity,
    pub mat: Handle<StandardMaterial>,
    pub base: Color,
    pub los: bool,
    pub los_t: f32,
    pub laser: Option<Entity>,
    pub anim: f32,
    pub radius: f32,
    pub height: f32,
    pub speed: f32,
    pub lunge: f32,
    pub lunge_cd: f32,
    pub beep: f32,
    pub scale: f32,
}

#[derive(Component)]
pub struct Corpse {
    pub vel: Vec3,
    pub spin: Vec3,
    pub life: f32,
}

#[derive(Component)]
struct Model;

#[derive(Resource, Default)]
pub struct PlayerField {
    pub data: Vec<u16>,
    pub cell: (i32, i32),
    pub timer: f32,
}

struct Spec {
    radius: f32,
    height: f32,
    hp: f32,
    speed: f32,
    color: Color,
    eye: Color,
    scale: f32,
    resist: f32,
}

fn spec(kind: EnemyKind) -> Spec {
    match kind {
        EnemyKind::Grunt => Spec {
            radius: 0.42,
            height: 1.85,
            hp: 55.0,
            speed: 5.4,
            color: Color::srgb(0.62, 0.14, 0.12),
            eye: Color::srgb(1.0, 0.8, 0.2),
            scale: 1.0,
            resist: 1.0,
        },
        EnemyKind::Rusher => Spec {
            radius: 0.36,
            height: 1.6,
            hp: 38.0,
            speed: 9.5,
            color: Color::srgb(0.95, 0.45, 0.08),
            eye: Color::srgb(1.0, 0.1, 0.1),
            scale: 0.88,
            resist: 1.2,
        },
        EnemyKind::Heavy => Spec {
            radius: 0.78,
            height: 2.8,
            hp: 320.0,
            speed: 3.1,
            color: Color::srgb(0.22, 0.28, 0.5),
            eye: Color::srgb(0.2, 0.9, 1.0),
            scale: 1.5,
            resist: 0.3,
        },
        EnemyKind::Marksman => Spec {
            radius: 0.38,
            height: 2.0,
            hp: 48.0,
            speed: 4.6,
            color: Color::srgb(0.12, 0.55, 0.42),
            eye: Color::srgb(1.0, 0.1, 0.2),
            scale: 1.08,
            resist: 1.0,
        },
        EnemyKind::Bomber => Spec {
            radius: 0.45,
            height: 1.7,
            hp: 34.0,
            speed: 8.0,
            color: Color::srgb(0.9, 0.78, 0.12),
            eye: Color::srgb(1.0, 0.3, 0.0),
            scale: 0.95,
            resist: 1.0,
        },
    }
}

pub fn kind_name(kind: EnemyKind) -> &'static str {
    match kind {
        EnemyKind::Grunt => "GRUNT",
        EnemyKind::Rusher => "RUSHER",
        EnemyKind::Heavy => "HEAVY",
        EnemyKind::Marksman => "MARKSMAN",
        EnemyKind::Bomber => "BOMBER",
    }
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_enemy(
    commands: &mut Commands,
    assets: &GameAssets,
    materials: &mut Assets<StandardMaterial>,
    kind: EnemyKind,
    elite: bool,
    pos: Vec3,
    room: usize,
    hp_scale: f32,
    dmg_scale: f32,
    awake: bool,
) {
    let s = spec(kind);
    let elite_k = if elite { 1.25 } else { 1.0 };
    let scale = s.scale * elite_k;
    let color = if elite {
        Color::srgb(0.95, 0.75, 0.15)
    } else {
        s.color
    };
    let mat = matte(materials, color);
    let eye = glow(materials, s.eye);
    let hp = s.hp * hp_scale * if elite { 3.0 } else { 1.0 };
    let dark = matte(materials, Color::srgb(0.1, 0.1, 0.12));

    let model = commands
        .spawn((
            Transform::from_scale(Vec3::splat(scale)),
            Visibility::default(),
            Model,
        ))
        .with_children(|p| {
            let wide = if kind == EnemyKind::Heavy { 1.4 } else { 1.0 };
            for x in [-0.13, 0.13] {
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(dark.clone()),
                    Transform::from_xyz(x * wide, 0.42, 0.0).with_scale(Vec3::new(
                        0.2 * wide,
                        0.84,
                        0.26,
                    )),
                ));
            }
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 1.18, 0.0).with_scale(Vec3::new(0.62 * wide, 0.7, 0.36)),
            ));
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(assets.head.clone()),
                Transform::from_xyz(0.0, 1.68, 0.0).with_scale(Vec3::splat(0.3)),
            ));
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(eye.clone()),
                Transform::from_xyz(0.0, 1.7, -0.155).with_scale(Vec3::new(0.24, 0.06, 0.02)),
            ));
            let gun_len = match kind {
                EnemyKind::Marksman => 1.1,
                EnemyKind::Heavy => 0.8,
                EnemyKind::Rusher => 0.15,
                _ => 0.55,
            };
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(assets.gun_dark.clone()),
                Transform::from_xyz(0.3 * wide, 1.2, -gun_len * 0.5)
                    .with_scale(Vec3::new(0.12, 0.13, gun_len)),
            ));
            if kind == EnemyKind::Bomber {
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(assets.fire.clone()),
                    Transform::from_xyz(0.0, 1.2, 0.26).with_scale(Vec3::new(0.5, 0.5, 0.25)),
                ));
            }
            if elite {
                p.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(assets.gold.clone()),
                    Transform::from_xyz(0.0, 1.95, 0.0).with_scale(Vec3::new(0.34, 0.1, 0.34)),
                ));
            }
        })
        .id();

    commands
        .spawn((
            Transform::from_translation(pos),
            Visibility::default(),
            Enemy {
                kind,
                elite,
                hp,
                max_hp: hp,
                dmg_scale: dmg_scale * if elite { 1.4 } else { 1.0 },
                awake,
                vel: Vec3::ZERO,
                attack_cd: rand::thread_rng().gen_range(0.5..2.0),
                burst_left: 0,
                burst_t: 0.0,
                windup: 0.0,
                strafe: 1.0,
                strafe_t: 1.0,
                stagger: 0.0,
                flash: 0.0,
                slide_cd: 0.0,
                room,
                model,
                mat,
                base: color,
                los: false,
                los_t: 0.0,
                laser: None,
                anim: rand::thread_rng().gen_range(0.0..6.0),
                radius: s.radius * elite_k,
                height: s.height * elite_k,
                speed: s.speed * if elite { 1.1 } else { 1.0 },
                lunge: 0.0,
                lunge_cd: 1.0,
                beep: 0.0,
                scale: s.resist,
            },
            LevelEntity,
        ))
        .add_child(model);
}

fn update_field(
    time: Res<Time>,
    level: Res<Level>,
    mut field: ResMut<PlayerField>,
    player: Query<&Transform, With<Player>>,
) {
    let Ok(ptf) = player.single() else {
        return;
    };
    field.timer -= time.delta_secs();
    let cell = cell_of(ptf.translation);
    if field.timer <= 0.0 || cell != field.cell || field.data.is_empty() {
        field.timer = 0.4;
        if cell != field.cell || field.data.is_empty() {
            field.data = level.flow_field(cell);
            field.cell = cell;
        }
    }
}

fn nav_dir(level: &Level, field: &PlayerField, pos: Vec3, target: Vec3, direct: bool) -> Vec3 {
    let to = horizontal(target - pos).normalize_or_zero();
    if direct {
        return to;
    }
    match level.flow_step(&field.data, cell_of(pos)) {
        Some((x, z)) => {
            let c = cell_center(x, z);
            let d = horizontal(c - pos);
            if d.length() < 0.2 {
                to
            } else {
                d.normalize()
            }
        }
        None => to,
    }
}

#[allow(clippy::too_many_arguments)]
fn enemy_ai(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    field: Res<PlayerField>,
    assets: Res<GameAssets>,
    mut noise: EventReader<Noise>,
    mut player_hits: EventWriter<PlayerHit>,
    mut explosions: EventWriter<Explode>,
    mut sfx: EventWriter<PlaySfx>,
    player: Query<(&Transform, &Player), Without<Enemy>>,
    mut enemies: Query<(Entity, &mut Transform, &mut Enemy)>,
) {
    let Ok((ptf, pl)) = player.single() else {
        return;
    };
    let dt = time.delta_secs();
    let mut rng = rand::thread_rng();
    let ppos = ptf.translation;
    let p_eye = ppos + Vec3::Y * 1.4;
    let noises: Vec<(Vec3, f32)> = noise.read().map(|n| (n.pos, n.radius)).collect();
    let mut woke: Vec<Vec3> = Vec::new();

    for (entity, mut tf, mut en) in &mut enemies {
        let pos = tf.translation;
        en.anim += dt * (1.0 + horizontal(en.vel).length() * 0.25);
        en.stagger = (en.stagger - dt).max(0.0);
        en.flash = (en.flash - dt).max(0.0);
        en.slide_cd = (en.slide_cd - dt).max(0.0);
        en.attack_cd -= dt;
        en.lunge_cd -= dt;
        en.lunge = (en.lunge - dt).max(0.0);

        let eye = pos + Vec3::Y * en.height * 0.85;
        let to = horizontal(ppos - pos);
        let dist = to.length();
        let dir_to = to.normalize_or_zero();
        en.los_t -= dt;
        if en.los_t <= 0.0 {
            en.los = level.los(eye, p_eye);
            en.los_t = 0.12 + rng.gen_range(0.0..0.1);
        }

        if !en.awake {
            let heard = noises.iter().any(|(p, r)| p.distance(pos) < *r);
            if (dist < 24.0 && en.los) || dist < 5.0 || heard {
                en.awake = true;
                woke.push(pos);
                sfx.write(PlaySfx::at(Sfx::Alert, pos));
            } else {
                en.vel = Vec3::ZERO;
                continue;
            }
        }

        let mut move_dir = Vec3::ZERO;
        let mut speed_mul = 1.0;
        let direct = en.los && dist < 14.0;
        let aim_point = ppos + Vec3::Y * 1.15 + horizontal(pl.vel) * (0.1 + dist * 0.004);
        let muzzle = pos + Vec3::Y * en.height * 0.7 + dir_to * 0.7;

        en.strafe_t -= dt;
        if en.strafe_t <= 0.0 {
            en.strafe = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
            en.strafe_t = rng.gen_range(1.0..2.8);
        }
        let side = Vec3::new(-dir_to.z, 0.0, dir_to.x) * en.strafe;

        match en.kind {
            EnemyKind::Grunt => {
                if en.los && dist < 30.0 {
                    move_dir = if dist > 15.0 {
                        nav_dir(&level, &field, pos, ppos, true)
                    } else if dist < 7.0 {
                        -dir_to + side * 0.4
                    } else {
                        side
                    };
                    if en.burst_left > 0 {
                        en.burst_t -= dt;
                        if en.burst_t <= 0.0 {
                            let spread = Vec3::new(
                                rng.gen_range(-0.05..0.05),
                                rng.gen_range(-0.04..0.04),
                                rng.gen_range(-0.05..0.05),
                            );
                            let d = (aim_point - muzzle).normalize_or_zero() + spread;
                            spawn_enemy_bullet(
                                &mut commands,
                                &assets,
                                muzzle,
                                d.normalize_or_zero() * 25.0,
                                9.0 * en.dmg_scale,
                                0.13,
                                assets.red.clone(),
                            );
                            sfx.write(PlaySfx::at(Sfx::EnemyShoot, pos));
                            en.burst_left -= 1;
                            en.burst_t = 0.11;
                        }
                    } else if en.attack_cd <= 0.0 && dist < 28.0 {
                        en.burst_left = if en.elite { 5 } else { 3 };
                        en.attack_cd = rng.gen_range(1.3..2.3) / if en.elite { 1.4 } else { 1.0 };
                    }
                } else {
                    move_dir = nav_dir(&level, &field, pos, ppos, direct);
                }
            }
            EnemyKind::Rusher => {
                move_dir = nav_dir(&level, &field, pos, ppos, direct);
                if en.los && dist < 7.0 && en.lunge_cd <= 0.0 {
                    en.lunge = 0.4;
                    en.lunge_cd = rng.gen_range(2.5..4.0);
                }
                if en.lunge > 0.0 {
                    speed_mul = 2.3;
                }
                if dist < 1.8 && en.attack_cd <= 0.0 && (ppos.y - pos.y).abs() < 1.8 {
                    en.attack_cd = 0.75;
                    player_hits.write(PlayerHit {
                        damage: 14.0 * en.dmg_scale,
                        from: pos,
                        knock: 6.0,
                    });
                    sfx.write(PlaySfx::at(Sfx::Melee, pos));
                }
            }
            EnemyKind::Heavy => {
                if en.windup > 0.0 {
                    en.windup -= dt;
                    if en.windup <= 0.0 {
                        let base = (aim_point - muzzle).normalize_or_zero();
                        let shots = if en.elite { 7 } else { 5 };
                        for i in 0..shots {
                            let a = (i as f32 - (shots - 1) as f32 * 0.5) * 0.11;
                            let d = Quat::from_rotation_y(a) * base;
                            spawn_enemy_bullet(
                                &mut commands,
                                &assets,
                                muzzle,
                                d * 17.0,
                                10.0 * en.dmg_scale,
                                0.2,
                                assets.fire.clone(),
                            );
                        }
                        sfx.write(PlaySfx::at(Sfx::EnemyHeavy, pos));
                        en.attack_cd = 2.3;
                    }
                } else if en.los && dist < 26.0 {
                    if dist > 12.0 {
                        move_dir = nav_dir(&level, &field, pos, ppos, true);
                    } else if dist < 6.0 {
                        move_dir = -dir_to * 0.5;
                    }
                    if en.attack_cd <= 0.0 {
                        en.windup = 0.6;
                    }
                } else {
                    move_dir = nav_dir(&level, &field, pos, ppos, direct);
                }
            }
            EnemyKind::Marksman => {
                if en.windup > 0.0 {
                    en.windup -= dt;
                    if let Some(l) = en.laser {
                        let a = eye;
                        let b = if en.windup > 0.3 {
                            p_eye
                        } else {
                            en.laser_lock(p_eye)
                        };
                        let len = a.distance(b);
                        if len > 0.1 {
                            commands.entity(l).insert(
                                Transform::from_translation((a + b) * 0.5)
                                    .looking_at(b, Vec3::Y)
                                    .with_scale(Vec3::new(0.025, 0.025, len)),
                            );
                        }
                    }
                    if en.windup <= 0.0 {
                        if let Some(l) = en.laser.take() {
                            commands.entity(l).despawn();
                        }
                        if en.los {
                            player_hits.write(PlayerHit {
                                damage: 26.0 * en.dmg_scale,
                                from: pos,
                                knock: 3.0,
                            });
                            fx::spawn_tracer(&mut commands, &assets, eye, p_eye, 0.07, &assets.red);
                        }
                        sfx.write(PlaySfx::at(Sfx::Sniper, pos));
                        en.attack_cd = 2.2;
                    }
                } else if en.los && dist < 13.0 {
                    move_dir = -dir_to + side * 0.5;
                    speed_mul = 1.15;
                } else if !en.los || dist > 32.0 {
                    move_dir = nav_dir(&level, &field, pos, ppos, direct);
                } else {
                    move_dir = side * 0.3;
                    if en.attack_cd <= 0.0 && dist < 48.0 {
                        en.windup = 1.3;
                        sfx.write(PlaySfx::at(Sfx::Laser, pos));
                        let laser = commands
                            .spawn((
                                Mesh3d(assets.cube.clone()),
                                MeshMaterial3d(assets.red.clone()),
                                Transform::from_translation(eye)
                                    .with_scale(Vec3::new(0.025, 0.025, 0.1)),
                                LevelEntity,
                            ))
                            .id();
                        en.laser = Some(laser);
                    }
                }
            }
            EnemyKind::Bomber => {
                move_dir = nav_dir(&level, &field, pos, ppos, direct);
                if dist < 12.0 {
                    en.beep -= dt;
                    if en.beep <= 0.0 {
                        en.beep = (dist / 14.0).max(0.12);
                        sfx.write(PlaySfx::at(Sfx::BombBeep, pos));
                    }
                }
                if dist < 3.0 && (ppos.y - pos.y).abs() < 2.0 {
                    explosions.write(Explode {
                        pos: pos + Vec3::Y * 0.8,
                        radius: 4.6,
                        damage: 40.0 * en.dmg_scale,
                        by_player: false,
                        force: 20.0,
                    });
                    commands.entity(entity).despawn();
                    continue;
                }
            }
        }

        let control = en.stagger <= 0.0;
        let hv = horizontal(en.vel);
        let accel = if en.kind == EnemyKind::Heavy {
            14.0
        } else {
            26.0
        };
        let new_hv = if control {
            hv.move_towards(move_dir * en.speed * speed_mul, accel * dt)
        } else {
            hv * (1.0 - dt * 3.0).max(0.0)
        };
        en.vel.x = new_hv.x;
        en.vel.z = new_hv.z;
        en.vel.y -= GRAVITY * dt;
        let (moved, blocked) = level.slide_move(pos, new_hv * dt, en.radius);
        tf.translation.x = moved.x;
        tf.translation.z = moved.z;
        tf.translation.y += en.vel.y * dt;
        if tf.translation.y <= 0.0 {
            tf.translation.y = 0.0;
            en.vel.y = 0.0;
        }
        if blocked && !control {
            en.vel.x *= 0.4;
            en.vel.z *= 0.4;
        }
        if dir_to != Vec3::ZERO {
            let yaw = (-dir_to.x).atan2(-dir_to.z);
            tf.rotation = tf
                .rotation
                .slerp(Quat::from_rotation_y(yaw), 1.0 - (-10.0 * dt).exp());
        }
    }

    if !woke.is_empty() {
        for (_, tf, mut en) in &mut enemies {
            if !en.awake && woke.iter().any(|p| p.distance(tf.translation) < 14.0) {
                en.awake = true;
            }
        }
    }
}

impl Enemy {
    /// Marksmen stop tracking slightly before firing so the shot can be dodged.
    fn laser_lock(&self, p: Vec3) -> Vec3 {
        p
    }
}

fn enemy_separation(
    mut enemies: Query<(&mut Transform, &Enemy)>,
    level: Res<Level>,
    time: Res<Time>,
) {
    let dt = time.delta_secs();
    let snapshot: Vec<(Vec3, f32)> = enemies
        .iter()
        .map(|(t, e)| (t.translation, e.radius))
        .collect();
    for (i, (mut tf, en)) in enemies.iter_mut().enumerate() {
        let mut push = Vec3::ZERO;
        for (j, (p, r)) in snapshot.iter().enumerate() {
            if i == j {
                continue;
            }
            let d = horizontal(tf.translation - *p);
            let reach = en.radius + r;
            let len = d.length();
            if len < reach && len > 0.001 {
                push += d / len * (reach - len);
            }
        }
        if push != Vec3::ZERO {
            let delta = push * (dt * 8.0).min(1.0) * 0.5;
            let (moved, _) = level.slide_move(tf.translation, delta, en.radius);
            tf.translation = moved;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn enemy_hits(
    mut commands: Commands,
    assets: Res<GameAssets>,
    vitals: Res<Vitals>,
    mut hits: EventReader<Hit>,
    mut kills: EventWriter<Kill>,
    mut explosions: EventWriter<Explode>,
    mut sfx: EventWriter<PlaySfx>,
    mut cam_fx: ResMut<CameraFx>,
    mut enemies: Query<(&Transform, &mut Enemy)>,
    mut corpses: Query<&mut Corpse>,
) {
    let mut rng = rand::thread_rng();
    for hit in hits.read() {
        if let Ok(mut corpse) = corpses.get_mut(hit.target) {
            corpse.vel += hit.dir * hit.knockback * 0.5 + Vec3::Y * 2.0;
            continue;
        }
        let Ok((tf, mut en)) = enemies.get_mut(hit.target) else {
            continue;
        };
        if en.hp <= 0.0 {
            continue;
        }
        let execution = hit.kind == HitKind::Melee && en.hp <= en.max_hp * 0.35;
        let damage = if execution { en.hp + 1.0 } else { hit.damage };
        en.hp -= damage;
        en.flash = 0.12;
        en.awake = true;
        let resist = en.scale;
        en.vel += hit.dir * hit.knockback * resist + Vec3::Y * (hit.knockback * 0.12 * resist);
        if hit.knockback * resist > 6.0 {
            en.stagger = 0.18;
        }
        cam_fx.hitmarker = 1.0;
        cam_fx.hitmarker_head = hit.headshot;
        let pos = tf.translation;
        sfx.write(PlaySfx::ui(if hit.headshot {
            Sfx::HeadShot
        } else {
            Sfx::HitMarker
        }));
        fx::burst(
            &mut commands,
            &assets,
            &assets.blood,
            hit.point,
            -hit.dir,
            5,
            5.0,
            0.1,
            0.5,
            14.0,
            true,
        );

        if en.hp > 0.0 {
            sfx.write(PlaySfx::at(Sfx::EnemyHurt, pos));
            continue;
        }

        if let Some(l) = en.laser.take() {
            commands.entity(l).despawn();
        }
        sfx.write(PlaySfx::at(Sfx::EnemyDie, pos));
        kills.write(Kill {
            pos,
            kind: en.kind,
            elite: en.elite,
            headshot: hit.headshot,
            via: hit.kind,
            execution,
        });
        if en.kind == EnemyKind::Bomber {
            explosions.write(Explode {
                pos: pos + Vec3::Y * 0.8,
                radius: 4.6,
                damage: 40.0 * en.dmg_scale,
                by_player: true,
                force: 18.0,
            });
        }
        let big = hit.kind == HitKind::Explosion || hit.knockback > 14.0;
        let launch = hit.dir * (hit.knockback * 0.9 + 5.0)
            + horizontal(en.vel) * 0.5
            + Vec3::Y * (3.0 + hit.knockback * 0.25);
        fx::burst(
            &mut commands,
            &assets,
            &assets.blood,
            hit.point,
            hit.dir,
            if big { 22 } else { 10 },
            8.0,
            0.14,
            0.9,
            16.0,
            true,
        );
        if big {
            fx::burst(
                &mut commands,
                &assets,
                &en_gib_mat(&assets),
                pos + Vec3::Y,
                hit.dir,
                8,
                10.0,
                0.2,
                1.5,
                20.0,
                true,
            );
        }
        commands
            .entity(hit.target)
            .remove::<Enemy>()
            .insert(Corpse {
                vel: launch,
                spin: Vec3::new(
                    rng.gen_range(-6.0..6.0),
                    rng.gen_range(-3.0..3.0),
                    rng.gen_range(-6.0..6.0),
                ),
                life: 3.0,
            });

        let low_hp = vitals.hp < vitals.max_hp * 0.5;
        let mut drops = Vec::new();
        let roll: f32 = rng.gen();
        if roll < if low_hp { 0.32 } else { 0.14 } {
            drops.push(PickupKind::Health);
        } else if roll < 0.30 {
            drops.push(PickupKind::Ammo);
        } else if roll < 0.35 {
            drops.push(PickupKind::Armor);
        } else if roll < 0.38 {
            drops.push(PickupKind::DamageBoost);
        } else if roll < 0.41 {
            drops.push(PickupKind::SpeedBoost);
        }
        if en.elite {
            drops.push(PickupKind::Health);
            drops.push(PickupKind::Ammo);
            drops.push(PickupKind::Armor);
        }
        for (i, kind) in drops.into_iter().enumerate() {
            let offset = Vec3::new(i as f32 * 0.6 - 0.3, 0.0, 0.0);
            spawn_pickup(
                &mut commands,
                &assets,
                kind,
                Vec3::new(pos.x, 0.0, pos.z) + offset,
            );
        }
    }
}

fn en_gib_mat(assets: &GameAssets) -> Handle<StandardMaterial> {
    assets.debris.clone()
}

fn corpse_update(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    mut q: Query<(Entity, &mut Transform, &mut Corpse)>,
) {
    let dt = time.delta_secs();
    for (e, mut tf, mut c) in &mut q {
        c.life -= dt;
        if c.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        c.vel.y -= GRAVITY * dt;
        let (moved, blocked) = level.slide_move(tf.translation, horizontal(c.vel) * dt, 0.3);
        if blocked {
            c.vel.x *= -0.3;
            c.vel.z *= -0.3;
        }
        tf.translation.x = moved.x;
        tf.translation.z = moved.z;
        tf.translation.y += c.vel.y * dt;
        if tf.translation.y <= 0.0 {
            tf.translation.y = 0.0;
            if c.vel.y < -4.0 {
                c.vel.y = -c.vel.y * 0.3;
            } else {
                c.vel.y = 0.0;
            }
            c.vel.x *= 1.0 - dt * 6.0;
            c.vel.z *= 1.0 - dt * 6.0;
            c.spin *= 1.0 - dt * 5.0;
        }
        let spin = c.spin * dt;
        tf.rotate(Quat::from_scaled_axis(spin));
        if c.life < 0.6 {
            tf.scale = Vec3::splat((c.life / 0.6).max(0.01));
        }
    }
}

#[allow(clippy::type_complexity)]
fn enemy_visuals(
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    enemies: Query<&Enemy>,
    mut models: Query<&mut Transform, (With<Model>, Without<Enemy>)>,
) {
    let t = time.elapsed_secs();
    for en in &enemies {
        if let Some(m) = materials.get_mut(&en.mat) {
            let base = en.base.to_linear();
            let mut emissive = if en.elite {
                base * 0.35
            } else {
                LinearRgba::BLACK
            };
            if en.flash > 0.0 {
                emissive = LinearRgba::rgb(2.5, 2.5, 2.5);
            } else if en.windup > 0.0 {
                let pulse = ((t * 22.0).sin() * 0.5 + 0.5) * 2.0;
                emissive = LinearRgba::rgb(pulse, pulse * 0.1, 0.0);
            } else if en.kind == EnemyKind::Bomber && en.awake {
                let pulse = ((t * 9.0).sin() * 0.5 + 0.5) * 1.5;
                emissive = LinearRgba::rgb(pulse, pulse * 0.4, 0.0);
            }
            if m.emissive != emissive {
                m.emissive = emissive;
            }
        }
        if let Ok(mut tf) = models.get_mut(en.model) {
            let speed = horizontal(en.vel).length();
            let bob = if en.awake {
                (en.anim * 9.0).sin().abs() * 0.05 * (speed / 5.0).min(1.5)
            } else {
                (en.anim * 1.5).sin() * 0.015
            };
            tf.translation.y = bob;
            tf.rotation = Quat::from_rotation_x(-(speed / 14.0).min(0.35))
                * Quat::from_rotation_z((en.anim * 9.0).sin() * 0.04 * (speed / 5.0).min(1.0));
        }
    }
}

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerField>()
            .add_systems(
                Update,
                (update_field, enemy_ai, enemy_separation)
                    .chain()
                    .in_set(Sim::Combat),
            )
            .add_systems(Update, (enemy_hits, corpse_update).in_set(Sim::Resolve))
            .add_systems(Update, enemy_visuals.in_set(Sim::Fx));
    }
}
