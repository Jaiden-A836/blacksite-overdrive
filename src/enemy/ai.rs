//! Enemy navigation, awareness, and attack behaviours.

use bevy::prelude::*;
use rand::Rng;

use super::boss::BossKit;
use super::{Enemy, PlayerField};
use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{
    horizontal, CameraFx, EnemyKind, Explode, LevelEntity, Noise, PlaySfx, Player, PlayerHit,
    GRAVITY,
};
use crate::fx::Fx;
use crate::level::{cell_center, cell_of, Level};
use crate::projectile::{Bolt, Projectiles};

/// Rebuild the flow field toward the player whenever they enter a new cell.
pub(super) fn update_field(
    level: Res<Level>,
    mut field: ResMut<PlayerField>,
    player: Query<&Transform, With<Player>>,
) {
    let Ok(ptf) = player.single() else {
        return;
    };
    let cell = cell_of(ptf.translation);
    if cell != field.cell || field.data.is_empty() {
        let PlayerField {
            data,
            queue,
            cell: slot,
        } = &mut *field;
        level.flow_field_into(cell, data, queue);
        *slot = cell;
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

/// A connecting melee blow: damage, knockback and the swing sound.
fn melee_strike(
    hits: &mut EventWriter<PlayerHit>,
    sfx: &mut EventWriter<PlaySfx>,
    from: Vec3,
    damage: f32,
    knock: f32,
) {
    hits.write(PlayerHit {
        damage,
        from,
        knock,
    });
    sfx.write(PlaySfx::at(Sfx::Melee, from));
}

/// Thin telegraph beam shown while a ranged unit winds up.
fn spawn_laser(
    commands: &mut Commands,
    assets: &GameAssets,
    material: &Handle<StandardMaterial>,
    from: Vec3,
    width: f32,
) -> Entity {
    commands
        .spawn((
            Mesh3d(assets.cube.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(from).with_scale(Vec3::new(width, width, 0.1)),
            LevelEntity,
        ))
        .id()
}

fn aim_laser(commands: &mut Commands, laser: Entity, from: Vec3, to: Vec3, width: f32) {
    let len = from.distance(to);
    if len > 0.1 {
        commands.entity(laser).insert(
            Transform::from_translation((from + to) * 0.5)
                .looking_at(to, Vec3::Y)
                .with_scale(Vec3::new(width, width, len)),
        );
    }
}

fn near_wall(level: &Level, pos: Vec3, radius: f32) -> bool {
    let reach = radius + 0.7;
    for (dx, dz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        if level.solid_at(pos.x + dx * reach, pos.z + dz * reach, 0.12, 1.4) {
            return true;
        }
    }
    false
}

#[allow(clippy::too_many_arguments)]
pub(super) fn enemy_ai(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    field: Res<PlayerField>,
    assets: Res<GameAssets>,
    mut noise: EventReader<Noise>,
    mut player_hits: EventWriter<PlayerHit>,
    mut explosions: EventWriter<Explode>,
    mut sfx: EventWriter<PlaySfx>,
    mut bolts: Projectiles,
    mut fx: Fx,
    mut cam_fx: ResMut<CameraFx>,
    player: Query<(&Transform, &Player), Without<Enemy>>,
    mut enemies: Query<(Entity, &mut Transform, &mut Enemy, Option<&BossKit>)>,
    mut noises: Local<Vec<(Vec3, f32)>>,
    mut woke: Local<Vec<Vec3>>,
) {
    let Ok((ptf, pl)) = player.single() else {
        return;
    };
    let dt = time.delta_secs();
    let mut rng = rand::thread_rng();
    let ppos = ptf.translation;
    let p_eye = ppos + Vec3::Y * 1.4;
    noises.clear();
    noises.extend(noise.read().map(|n| (n.pos, n.radius)));
    woke.clear();

    for (entity, mut tf, mut en, boss) in &mut enemies {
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
            // Far units refresh LOS less often — raycasts dominate AI cost.
            let cadence = if dist > 40.0 {
                0.45
            } else if dist > 22.0 {
                0.22
            } else {
                0.12
            };
            en.los = level.los(eye, p_eye);
            en.los_t = cadence + rng.gen_range(0.0..0.08);
        }

        if !en.awake {
            let heard = noises.iter().any(|(p, r)| p.distance(pos) < *r);
            if (dist < 24.0 && en.los) || dist < 5.0 || heard {
                en.awake = true;
                woke.push(pos);
                sfx.write(PlaySfx::at(Sfx::Alert, pos));
                if let Some(kit) = boss {
                    cam_fx.say(kit.announce(en.kind));
                }
            } else {
                en.vel = Vec3::ZERO;
                continue;
            }
        }

        // Beyond fog / clip range: keep awake state but skip combat AI.
        if dist > 85.0 {
            en.vel = Vec3::ZERO;
            continue;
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

        // Berserkers enrage under half HP.
        if en.kind == EnemyKind::Berserker && en.hp < en.max_hp * 0.5 {
            speed_mul = 1.55;
        }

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
                            bolts.enemy_bolt(
                                muzzle,
                                d.normalize_or_zero() * 21.0,
                                7.0 * en.dmg_scale,
                                0.13,
                                Bolt::Red,
                                false,
                            );
                            sfx.write(PlaySfx::at(Sfx::EnemyShoot, pos));
                            en.burst_left -= 1;
                            en.burst_t = 0.11;
                        }
                    } else if en.attack_cd <= 0.0 && dist < 28.0 {
                        en.burst_left = if en.elite { 4 } else { 3 };
                        en.attack_cd = rng.gen_range(1.5..2.6) / if en.elite { 1.3 } else { 1.0 };
                    }
                } else {
                    move_dir = nav_dir(&level, &field, pos, ppos, direct);
                }
            }
            EnemyKind::Rusher | EnemyKind::Swarm => {
                move_dir = nav_dir(&level, &field, pos, ppos, direct);
                if en.los && dist < 7.0 && en.lunge_cd <= 0.0 {
                    en.lunge = 0.4;
                    en.lunge_cd = rng.gen_range(2.2..3.8);
                }
                if en.lunge > 0.0 {
                    speed_mul = if en.kind == EnemyKind::Swarm {
                        2.6
                    } else {
                        2.3
                    };
                }
                let reach = if en.kind == EnemyKind::Swarm {
                    1.5
                } else {
                    1.8
                };
                if dist < reach && en.attack_cd <= 0.0 && (ppos.y - pos.y).abs() < 1.8 {
                    en.attack_cd = if en.kind == EnemyKind::Swarm {
                        0.55
                    } else {
                        0.75
                    };
                    melee_strike(
                        &mut player_hits,
                        &mut sfx,
                        pos,
                        if en.kind == EnemyKind::Swarm {
                            8.0
                        } else {
                            11.0
                        } * en.dmg_scale,
                        5.0,
                    );
                }
            }
            EnemyKind::Heavy => {
                if en.windup > 0.0 {
                    en.windup -= dt;
                    if en.windup <= 0.0 {
                        let base = (aim_point - muzzle).normalize_or_zero();
                        let shots = if en.elite { 6 } else { 4 };
                        for i in 0..shots {
                            let a = (i as f32 - (shots - 1) as f32 * 0.5) * 0.11;
                            let d = Quat::from_rotation_y(a) * base;
                            bolts.enemy_bolt(
                                muzzle,
                                d * 14.5,
                                8.0 * en.dmg_scale,
                                0.22,
                                Bolt::Fire,
                                true,
                            );
                        }
                        sfx.write(PlaySfx::at(Sfx::EnemyHeavy, pos));
                        en.attack_cd = 2.5;
                    }
                } else if en.los && dist < 26.0 {
                    if dist > 12.0 {
                        move_dir = nav_dir(&level, &field, pos, ppos, true);
                    } else if dist < 6.0 {
                        move_dir = -dir_to * 0.5;
                    }
                    if en.attack_cd <= 0.0 {
                        en.windup = 0.65;
                    }
                } else {
                    move_dir = nav_dir(&level, &field, pos, ppos, direct);
                }
            }
            EnemyKind::Marksman => {
                if en.windup > 0.0 {
                    en.windup -= dt;
                    if let Some(laser) = en.laser {
                        aim_laser(&mut commands, laser, eye, p_eye, 0.025);
                    }
                    if en.windup <= 0.0 {
                        if let Some(l) = en.laser.take() {
                            commands.entity(l).despawn();
                        }
                        if en.los {
                            player_hits.write(PlayerHit {
                                damage: 20.0 * en.dmg_scale,
                                from: pos,
                                knock: 2.5,
                            });
                            fx.tracer(eye, p_eye, 0.07, &assets.red);
                        }
                        sfx.write(PlaySfx::at(Sfx::Sniper, pos));
                        en.attack_cd = 2.4;
                    }
                } else if en.los && dist < 13.0 {
                    move_dir = -dir_to + side * 0.5;
                    speed_mul = 1.15;
                } else if !en.los || dist > 32.0 {
                    move_dir = nav_dir(&level, &field, pos, ppos, direct);
                } else {
                    move_dir = side * 0.3;
                    if en.attack_cd <= 0.0 && dist < 48.0 {
                        en.windup = 1.35;
                        sfx.write(PlaySfx::at(Sfx::Laser, pos));
                        en.laser =
                            Some(spawn_laser(&mut commands, &assets, &assets.red, eye, 0.025));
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
                        radius: 4.2,
                        damage: 28.0 * en.dmg_scale,
                        by_player: false,
                        force: 18.0,
                    });
                    commands.entity(entity).despawn();
                    continue;
                }
            }
            EnemyKind::Spitter => {
                if en.los && dist < 28.0 {
                    move_dir = if dist < 9.0 {
                        -dir_to + side * 0.5
                    } else if dist > 18.0 {
                        nav_dir(&level, &field, pos, ppos, true)
                    } else {
                        side * 0.6
                    };
                    if en.attack_cd <= 0.0 {
                        let arc = (aim_point - muzzle).normalize_or_zero() + Vec3::Y * 0.18;
                        bolts.enemy_bolt(
                            muzzle,
                            arc.normalize_or_zero() * 13.5,
                            12.0 * en.dmg_scale,
                            0.22,
                            Bolt::Green,
                            false,
                        );
                        sfx.write(PlaySfx::at(Sfx::EnemyShoot, pos));
                        en.attack_cd = rng.gen_range(1.1..1.8);
                    }
                } else {
                    move_dir = nav_dir(&level, &field, pos, ppos, direct);
                }
            }
            EnemyKind::Stalker => {
                if en.los && dist < 10.0 {
                    move_dir = nav_dir(&level, &field, pos, ppos, true);
                    speed_mul = 1.35;
                    if dist < 1.9 && en.attack_cd <= 0.0 {
                        en.attack_cd = 0.85;
                        melee_strike(&mut player_hits, &mut sfx, pos, 16.0 * en.dmg_scale, 8.0);
                    }
                } else {
                    // Flank: approach from the side until close.
                    move_dir = nav_dir(&level, &field, pos, ppos, false) + side * 0.8;
                }
            }
            EnemyKind::Berserker => {
                move_dir = nav_dir(&level, &field, pos, ppos, direct);
                if en.los && dist < 8.0 && en.lunge_cd <= 0.0 {
                    en.lunge = 0.5;
                    en.lunge_cd = rng.gen_range(1.8..3.0);
                }
                if en.lunge > 0.0 {
                    speed_mul *= 2.1;
                }
                if dist < 2.0 && en.attack_cd <= 0.0 {
                    en.attack_cd = 0.65;
                    melee_strike(&mut player_hits, &mut sfx, pos, 15.0 * en.dmg_scale, 9.0);
                }
            }
            EnemyKind::Shield => {
                if en.los && dist < 24.0 {
                    move_dir = if dist > 8.0 {
                        nav_dir(&level, &field, pos, ppos, true)
                    } else {
                        side * 0.4
                    };
                    if en.burst_left > 0 {
                        en.burst_t -= dt;
                        if en.burst_t <= 0.0 {
                            let d = (aim_point - muzzle).normalize_or_zero();
                            bolts.enemy_bolt(
                                muzzle,
                                d * 22.0,
                                6.0 * en.dmg_scale,
                                0.14,
                                Bolt::Cyan,
                                false,
                            );
                            sfx.write(PlaySfx::at(Sfx::EnemyShoot, pos));
                            en.burst_left -= 1;
                            en.burst_t = 0.14;
                        }
                    } else if en.attack_cd <= 0.0 {
                        en.burst_left = 3;
                        en.attack_cd = 2.0;
                    }
                } else {
                    move_dir = nav_dir(&level, &field, pos, ppos, direct);
                }
            }
            EnemyKind::Drone => {
                if en.los && dist < 32.0 {
                    move_dir = side * 1.2
                        + if dist > 14.0 {
                            dir_to * 0.4
                        } else if dist < 8.0 {
                            -dir_to
                        } else {
                            Vec3::ZERO
                        };
                    if en.attack_cd <= 0.0 {
                        let d = (aim_point - muzzle).normalize_or_zero();
                        bolts.enemy_bolt(
                            muzzle,
                            d * 28.0,
                            6.5 * en.dmg_scale,
                            0.1,
                            Bolt::Cyan,
                            false,
                        );
                        sfx.write(PlaySfx::at(Sfx::EnemyShoot, pos));
                        en.attack_cd = rng.gen_range(0.55..0.95);
                    }
                } else {
                    move_dir = nav_dir(&level, &field, pos, ppos, direct);
                }
            }
            EnemyKind::Bruiser => {
                move_dir = nav_dir(&level, &field, pos, ppos, direct);
                if en.los && dist < 6.0 && en.lunge_cd <= 0.0 {
                    en.lunge = 0.45;
                    en.lunge_cd = 2.8;
                }
                if en.lunge > 0.0 {
                    speed_mul = 1.9;
                }
                if dist < 2.4 && en.attack_cd <= 0.0 {
                    en.attack_cd = 1.0;
                    melee_strike(&mut player_hits, &mut sfx, pos, 18.0 * en.dmg_scale, 14.0);
                    sfx.write(PlaySfx::at(Sfx::EnemyHeavy, pos));
                }
            }
            EnemyKind::Cannon => {
                if en.los && dist < 34.0 {
                    move_dir = if dist < 12.0 {
                        -dir_to + side * 0.3
                    } else {
                        side * 0.5
                    };
                    if en.windup > 0.0 {
                        en.windup -= dt;
                        if en.windup <= 0.0 {
                            let d = (aim_point - muzzle).normalize_or_zero();
                            bolts.enemy_bolt(
                                muzzle,
                                d * 12.0,
                                16.0 * en.dmg_scale,
                                0.38,
                                Bolt::Fire,
                                true,
                            );
                            sfx.write(PlaySfx::at(Sfx::EnemyHeavy, pos));
                            en.attack_cd = rng.gen_range(1.8..2.8);
                        }
                    } else if en.attack_cd <= 0.0 {
                        en.windup = 0.55;
                        sfx.write(PlaySfx::at(Sfx::Alert, pos));
                    }
                } else {
                    move_dir = nav_dir(&level, &field, pos, ppos, direct);
                }
            }
            EnemyKind::Leaper => {
                move_dir = nav_dir(&level, &field, pos, ppos, direct);
                if en.los && dist < 14.0 && en.lunge_cd <= 0.0 && tf.translation.y < 0.2 {
                    en.lunge = 0.55;
                    en.lunge_cd = rng.gen_range(1.6..2.6);
                    en.vel.y = 9.5;
                }
                if en.lunge > 0.0 {
                    speed_mul = 2.5;
                    move_dir = dir_to;
                }
                if dist < 1.7 && en.attack_cd <= 0.0 {
                    en.attack_cd = 0.65;
                    melee_strike(&mut player_hits, &mut sfx, pos, 12.0 * en.dmg_scale, 8.0);
                }
            }
            EnemyKind::Warden => {
                let kit = boss;
                let slam_range = kit.map_or(5.5, |k| k.slam_range);
                let slam_cd = kit.map_or(2.2, |k| k.slam_cd);
                let slam_windup = kit.map_or(0.4, |k| k.slam_windup);
                let slam_hit = kit.map_or(22.0, |k| k.slam_hit);
                let slam_knock = kit.map_or(18.0, |k| k.slam_knock);
                let slam_radius = kit.map_or(3.6, |k| k.slam_radius);
                let slam_aoe = kit.map_or(10.0, |k| k.slam_aoe);
                let enraged = kit.is_some_and(|k| k.enraged(en.hp, en.max_hp));
                if enraged {
                    speed_mul = 1.4;
                }
                move_dir = nav_dir(&level, &field, pos, ppos, direct);
                // Twin-pulse follow-up.
                if en.burst_left > 0 && en.windup <= 0.0 && en.attack_cd <= 0.0 {
                    en.burst_left = 0;
                    en.windup = slam_windup * 0.55;
                    en.beep = 1.0;
                } else if en.los && dist < slam_range && en.attack_cd <= 0.0 && en.windup <= 0.0
                {
                    en.attack_cd = slam_cd * if enraged { 0.7 } else { 1.0 };
                    en.windup = slam_windup;
                    en.beep = 0.0;
                    sfx.write(PlaySfx::at(Sfx::Alert, pos));
                } else if let Some(k) = kit.filter(|k| k.has_bolt) {
                    if en.los && dist < 26.0 && en.lunge_cd <= 0.0 && en.windup <= 0.0 {
                        en.lunge_cd = rng.gen_range(k.bolt_cd_min..k.bolt_cd_max);
                        let d = (aim_point - muzzle).normalize_or_zero();
                        bolts.enemy_bolt(
                            muzzle,
                            d * k.bolt_speed,
                            k.bolt_dmg * en.dmg_scale,
                            k.bolt_size,
                            k.bolt,
                            false,
                        );
                        sfx.write(PlaySfx::at(Sfx::EnemyHeavy, pos));
                    }
                }
                if en.windup > 0.0 {
                    en.windup -= dt;
                    move_dir = Vec3::ZERO;
                    if en.windup <= 0.0 {
                        let pulse = if en.beep > 0.0 { 0.65 } else { 1.0 };
                        player_hits.write(PlayerHit {
                            damage: slam_hit * en.dmg_scale * pulse,
                            from: pos,
                            knock: slam_knock * pulse,
                        });
                        explosions.write(Explode {
                            pos: pos + Vec3::Y * 0.2,
                            radius: slam_radius * (0.85 + 0.15 * pulse),
                            damage: slam_aoe * en.dmg_scale * pulse,
                            by_player: false,
                            force: 12.0 * pulse,
                        });
                        sfx.write(PlaySfx::at(Sfx::EnemyHeavy, pos));
                        sfx.write(PlaySfx::at(Sfx::Explosion, pos));
                        if kit.is_some_and(|k| k.twin_pulse) && en.beep <= 0.0 {
                            en.burst_left = 1;
                            en.attack_cd = 0.12;
                        }
                        en.beep = 0.0;
                    }
                }
            }
            EnemyKind::Phantom => {
                if en.los && dist < 28.0 {
                    if en.attack_cd <= 0.0 && dist > 4.0 {
                        let blink = ppos - dir_to * 2.2;
                        if !level.solid_at(blink.x, blink.z, en.radius, 0.0) {
                            tf.translation.x = blink.x;
                            tf.translation.z = blink.z;
                            sfx.write(PlaySfx::at(Sfx::Dash, pos));
                            en.attack_cd = rng.gen_range(1.4..2.2);
                        }
                    }
                    move_dir = dir_to;
                    speed_mul = 1.35;
                    if dist < 1.9 && en.lunge_cd <= 0.0 {
                        en.lunge_cd = 0.7;
                        melee_strike(&mut player_hits, &mut sfx, pos, 10.0 * en.dmg_scale, 6.0);
                    }
                } else {
                    move_dir = nav_dir(&level, &field, pos, ppos, direct);
                }
            }
            EnemyKind::Virt => {
                if en.los && dist < 36.0 {
                    move_dir = if dist < 10.0 {
                        -dir_to + side * 0.6
                    } else if dist > 22.0 {
                        dir_to * 0.5 + side * 0.4
                    } else {
                        side * 0.7
                    };
                    if en.windup > 0.0 {
                        en.windup -= dt;
                        move_dir *= 0.2;
                        if en.windup <= 0.0 && en.los {
                            player_hits.write(PlayerHit {
                                damage: 18.0 * en.dmg_scale,
                                from: pos,
                                knock: 4.0,
                            });
                            fx.tracer(eye, p_eye, 0.12, &assets.gold);
                            sfx.write(PlaySfx::at(Sfx::Sniper, pos));
                            en.attack_cd = rng.gen_range(2.2..3.2);
                        }
                    } else if en.attack_cd <= 0.0 {
                        en.windup = 1.1;
                        sfx.write(PlaySfx::at(Sfx::Laser, pos));
                    }
                } else {
                    move_dir = nav_dir(&level, &field, pos, ppos, direct);
                }
            }
            EnemyKind::Crawler => {
                let wall = near_wall(&level, pos, en.radius);
                en.crawl = wall || dist > 6.0;
                if en.crawl {
                    move_dir = side * 1.1 + dir_to * 0.35;
                    speed_mul = 1.15;
                    if dist < 5.0 && en.lunge_cd <= 0.0 && wall {
                        en.crawl = false;
                        en.lunge = 0.55;
                        en.lunge_cd = rng.gen_range(1.8..2.8);
                        en.vel.y = -10.0;
                        move_dir = dir_to;
                        speed_mul = 2.2;
                        sfx.write(PlaySfx::at(Sfx::Dash, pos));
                    }
                } else {
                    move_dir = nav_dir(&level, &field, pos, ppos, true);
                    if en.lunge > 0.0 {
                        speed_mul = 2.4;
                        move_dir = dir_to;
                    }
                }
                if dist < 1.8 && en.attack_cd <= 0.0 {
                    en.attack_cd = 0.7;
                    melee_strike(&mut player_hits, &mut sfx, pos, 13.0 * en.dmg_scale, 7.0);
                }
            }
            EnemyKind::Sentry => {
                // Rooted turret emplacement — tracks and lobs big parryable bolts.
                move_dir = Vec3::ZERO;
                speed_mul = 0.0;
                if en.windup > 0.0 {
                    en.windup -= dt;
                    if let Some(laser) = en.laser {
                        aim_laser(&mut commands, laser, eye, p_eye, 0.045);
                    }
                    if en.windup <= 0.0 {
                        if let Some(l) = en.laser.take() {
                            commands.entity(l).despawn();
                        }
                        if en.los {
                            let d = (aim_point - muzzle).normalize_or_zero();
                            bolts.enemy_bolt(
                                muzzle,
                                d * 16.0,
                                26.0 * en.dmg_scale,
                                0.42,
                                Bolt::Magenta,
                                true,
                            );
                            sfx.write(PlaySfx::at(Sfx::Launcher, pos));
                        }
                        en.attack_cd = rng.gen_range(1.8..2.8);
                    }
                } else if en.attack_cd <= 0.0 && en.los && dist < 38.0 {
                    en.windup = 1.1;
                    sfx.write(PlaySfx::at(Sfx::Laser, pos));
                    en.laser = Some(spawn_laser(
                        &mut commands,
                        &assets,
                        &assets.magenta,
                        eye,
                        0.045,
                    ));
                }
            }
            EnemyKind::Flayer => {
                if en.los && dist < 30.0 {
                    if en.attack_cd <= 0.0 && dist > 5.0 && rng.gen_bool(0.55) {
                        let blink = ppos + side * 6.0 + Vec3::Y * 1.5;
                        if !level.solid_at(blink.x, blink.z, en.radius, 1.0) {
                            tf.translation.x = blink.x;
                            tf.translation.z = blink.z;
                            tf.translation.y = blink.y.max(1.4);
                            sfx.write(PlaySfx::at(Sfx::Dash, pos));
                        }
                    }
                    move_dir = side * 1.1
                        + if dist > 14.0 {
                            dir_to * 0.5
                        } else if dist < 7.0 {
                            -dir_to
                        } else {
                            Vec3::ZERO
                        };
                    if en.burst_left > 0 {
                        en.burst_t -= dt;
                        if en.burst_t <= 0.0 {
                            let d = (aim_point - muzzle).normalize_or_zero();
                            bolts.enemy_bolt(
                                muzzle,
                                d * 24.0,
                                7.0 * en.dmg_scale,
                                0.12,
                                Bolt::Magenta,
                                false,
                            );
                            sfx.write(PlaySfx::at(Sfx::EnemyShoot, pos));
                            en.burst_left -= 1;
                            en.burst_t = 0.1;
                        }
                    } else if en.attack_cd <= 0.0 {
                        en.burst_left = if en.elite { 5 } else { 4 };
                        en.attack_cd = rng.gen_range(1.3..2.0);
                    }
                } else {
                    move_dir = nav_dir(&level, &field, pos, ppos, direct);
                }
            }
            EnemyKind::Goliath => {
                let kit = boss;
                let slam_range = kit.map_or(8.0, |k| k.slam_range);
                let slam_cd = kit.map_or(2.6, |k| k.slam_cd);
                let slam_windup = kit.map_or(0.55, |k| k.slam_windup);
                let slam_hit = kit.map_or(26.0, |k| k.slam_hit);
                let slam_knock = kit.map_or(22.0, |k| k.slam_knock);
                let slam_radius = kit.map_or(4.4, |k| k.slam_radius);
                let slam_aoe = kit.map_or(14.0, |k| k.slam_aoe);
                let enraged = kit.is_some_and(|k| k.enraged(en.hp, en.max_hp));
                if enraged {
                    speed_mul = 1.35;
                }
                move_dir = nav_dir(&level, &field, pos, ppos, direct);
                if en.burst_left > 0 && en.windup <= 0.0 && en.attack_cd <= 0.0 {
                    en.burst_left = 0;
                    en.windup = slam_windup * 0.55;
                    en.beep = 1.0;
                } else if en.los && dist < slam_range && en.attack_cd <= 0.0 && en.windup <= 0.0
                {
                    en.attack_cd = slam_cd * if enraged { 0.72 } else { 1.0 };
                    en.windup = slam_windup;
                    en.beep = 0.0;
                    sfx.write(PlaySfx::at(Sfx::Alert, pos));
                } else if kit.map_or(true, |k| k.has_bolt)
                    && en.los
                    && dist < 28.0
                    && en.lunge_cd <= 0.0
                    && en.windup <= 0.0
                {
                    let (bd, bs, bmin, bmax, bsz, bolt) = kit.map_or(
                        (14.0, 11.0, 2.4, 3.4, 0.36, Bolt::Fire),
                        |k| {
                            (
                                k.bolt_dmg,
                                k.bolt_speed,
                                k.bolt_cd_min,
                                k.bolt_cd_max,
                                k.bolt_size,
                                k.bolt,
                            )
                        },
                    );
                    en.lunge_cd = rng.gen_range(bmin..bmax) * if enraged { 0.75 } else { 1.0 };
                    let d = (aim_point - muzzle).normalize_or_zero();
                    bolts.enemy_bolt(
                        muzzle,
                        d * bs,
                        bd * en.dmg_scale,
                        bsz,
                        bolt,
                        false,
                    );
                    sfx.write(PlaySfx::at(Sfx::EnemyHeavy, pos));
                }
                if en.windup > 0.0 {
                    en.windup -= dt;
                    move_dir = Vec3::ZERO;
                    if en.windup <= 0.0 {
                        let pulse = if en.beep > 0.0 { 0.65 } else { 1.0 };
                        player_hits.write(PlayerHit {
                            damage: slam_hit * en.dmg_scale * pulse,
                            from: pos,
                            knock: slam_knock * pulse,
                        });
                        explosions.write(Explode {
                            pos: pos + Vec3::Y * 0.2,
                            radius: slam_radius * (0.85 + 0.15 * pulse),
                            damage: slam_aoe * en.dmg_scale * pulse,
                            by_player: false,
                            force: 16.0 * pulse,
                        });
                        sfx.write(PlaySfx::at(Sfx::EnemyHeavy, pos));
                        sfx.write(PlaySfx::at(Sfx::Explosion, pos));
                        if kit.is_some_and(|k| k.twin_pulse) && en.beep <= 0.0 {
                            en.burst_left = 1;
                            en.attack_cd = 0.12;
                        }
                        en.beep = 0.0;
                    }
                }
            }
        }

        let control = en.stagger <= 0.0;
        let hv = horizontal(en.vel);
        let accel = match en.kind {
            EnemyKind::Heavy
            | EnemyKind::Shield
            | EnemyKind::Bruiser
            | EnemyKind::Cannon
            | EnemyKind::Warden
            | EnemyKind::Goliath
            | EnemyKind::Sentry => 12.0,
            _ => 26.0,
        };
        let new_hv = if control {
            hv.move_towards(
                move_dir.normalize_or_zero() * en.speed * speed_mul,
                accel * dt,
            )
        } else {
            hv * (1.0 - dt * 3.0).max(0.0)
        };
        en.vel.x = new_hv.x;
        en.vel.z = new_hv.z;
        if en.hover {
            let base_y = match en.kind {
                EnemyKind::Virt => 3.1,
                EnemyKind::Flayer => 2.0,
                _ => 1.15,
            };
            let hover_y = base_y + (en.anim * 2.5).sin() * 0.28;
            tf.translation.y += (hover_y - tf.translation.y) * (4.0 * dt).min(1.0);
            en.vel.y = 0.0;
        } else if en.crawl && en.kind == EnemyKind::Crawler {
            let wall = near_wall(&level, pos, en.radius);
            let target_y = if wall {
                2.85 + (en.anim * 3.0).sin() * 0.2
            } else {
                0.0
            };
            tf.translation.y += (target_y - tf.translation.y) * (5.0 * dt).min(1.0);
            en.vel.y = 0.0;
        } else {
            en.vel.y -= GRAVITY * dt;
            tf.translation.y += en.vel.y * dt;
            if tf.translation.y <= 0.0 {
                tf.translation.y = 0.0;
                en.vel.y = 0.0;
            }
        }
        let (moved, blocked) = level.slide_move(pos, new_hv * dt, en.radius);
        tf.translation.x = moved.x;
        tf.translation.z = moved.z;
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
        for (_, tf, mut en, _) in &mut enemies {
            if !en.awake
                && woke
                    .iter()
                    .any(|p| p.distance_squared(tf.translation) < 196.0)
            {
                en.awake = true;
            }
        }
    }
}

pub(super) fn enemy_separation(
    mut enemies: Query<(&mut Transform, &Enemy)>,
    level: Res<Level>,
    time: Res<Time>,
    mut points: Local<Vec<(Vec3, f32)>>,
    mut grid: Local<crate::spatial::SpatialGrid>,
) {
    let dt = time.delta_secs();
    points.clear();
    points.extend(enemies.iter().map(|(t, e)| (t.translation, e.radius)));
    grid.build(&points);
    let kick = (dt * 8.0).min(1.0) * 0.5;
    for (i, (mut tf, en)) in enemies.iter_mut().enumerate() {
        let mut push = Vec3::ZERO;
        let origin = tf.translation;
        grid.for_neighbors(origin, 1, |j, p, r| {
            if i == j {
                return;
            }
            let d = horizontal(origin - p);
            let reach = en.radius + r;
            let len_sq = d.length_squared();
            if len_sq < reach * reach && len_sq > 0.000001 {
                let len = len_sq.sqrt();
                push += d / len * (reach - len);
            }
        });
        if push != Vec3::ZERO {
            let (moved, _) = level.slide_move(origin, push * kick, en.radius);
            tf.translation = moved;
        }
    }
}
