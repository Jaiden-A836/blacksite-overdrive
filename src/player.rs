//! Player input, movement (run, jump, slide, dash), damage intake and the camera rig.

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;

use crate::audio::Sfx;
use crate::core::{
    horizontal, BotMode, CameraFx, DebugCheats, GameCamera, Hit, HitKind, Phase, PlaySfx, Player,
    PlayerHit, PlayerInput, Settings, Sim, Vitals, AIR_JUMPS, COVER_H, EYE_H, GRAVITY,
    PLAYER_RADIUS, WALL_H,
};
use crate::enemy::Enemy;
use crate::level::Level;
use crate::progression::Upgrades;

const RUN_SPEED: f32 = 9.0;

#[allow(clippy::too_many_arguments)]
fn gather_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    settings: Res<Settings>,
    cam_fx: Res<CameraFx>,
    phase: Option<Res<State<Phase>>>,
    catalog: Option<Res<crate::shop::ShopCatalogOpen>>,
    debug: Res<DebugCheats>,
    bot: Option<Res<BotMode>>,
    mut input: ResMut<PlayerInput>,
) {
    if bot.is_some() {
        return;
    }
    let mut axis = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        axis.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        axis.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        axis.x += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        axis.x -= 1.0;
    }
    let zoom = if cam_fx.zoom { 0.4 } else { 1.0 };
    // Ultrakill-style: 1-5 select weapon families (variants cycle on repeat / scroll).
    let select = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
    ]
    .iter()
    .position(|k| keys.just_pressed(*k));
    let pointer = crate::ui::pointer_ui_active(
        &keys,
        phase.as_deref(),
        catalog.as_ref().is_some_and(|c| c.0),
        debug.open,
    );
    let look = if pointer {
        Vec2::ZERO
    } else {
        motion.delta * 0.0022 * settings.sensitivity * zoom
    };
    let fire_ok = !pointer;
    *input = PlayerInput {
        axis,
        look,
        jump_pressed: keys.just_pressed(KeyCode::Space),
        jump_held: keys.pressed(KeyCode::Space),
        sprint: keys.pressed(KeyCode::ShiftLeft),
        slide_pressed: keys.just_pressed(KeyCode::ControlLeft) || keys.just_pressed(KeyCode::KeyC),
        slide_held: keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::KeyC),
        dash: keys.just_pressed(KeyCode::KeyQ) || keys.just_pressed(KeyCode::KeyE),
        fire_pressed: fire_ok && mouse.just_pressed(MouseButton::Left),
        fire_held: fire_ok && mouse.pressed(MouseButton::Left),
        secondary_pressed: fire_ok && mouse.just_pressed(MouseButton::Right),
        secondary_held: fire_ok && mouse.pressed(MouseButton::Right),
        chainsaw_held: !pointer && keys.pressed(KeyCode::KeyR),
        // Keep F for nearby world buys even in shop pointer mode.
        melee: keys.just_pressed(KeyCode::KeyF) || (!pointer && keys.just_pressed(KeyCode::KeyV)),
        melee_held: !pointer && (keys.pressed(KeyCode::KeyF) || keys.pressed(KeyCode::KeyV)),
        melee_released: !pointer
            && (keys.just_released(KeyCode::KeyF) || keys.just_released(KeyCode::KeyV)),
        throw_grenade_held: !pointer && keys.pressed(KeyCode::KeyG),
        throw_grenade_released: !pointer && keys.just_released(KeyCode::KeyG),
        select,
        scroll: if pointer {
            0
        } else {
            -(scroll.delta.y.signum() as i32) * (scroll.delta.y != 0.0) as i32
        },
    };
}

#[allow(clippy::too_many_arguments)]
fn player_move(
    time: Res<Time>,
    input: Res<PlayerInput>,
    level: Res<Level>,
    up: Res<Upgrades>,
    mut vitals: ResMut<Vitals>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    mut hits: EventWriter<Hit>,
    mut q: Query<(&mut Transform, &mut Player)>,
    enemies: Query<(Entity, &Transform, &Enemy), Without<Player>>,
) {
    let Ok((mut tf, mut pl)) = q.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);

    pl.yaw -= input.look.x;
    pl.pitch = (pl.pitch - input.look.y).clamp(-1.5, 1.5);
    pl.dash_cd = (pl.dash_cd - dt).max(0.0);
    pl.dash_t = (pl.dash_t - dt).max(0.0);
    pl.melee_cd = (pl.melee_cd - dt).max(0.0);
    pl.coyote -= dt;
    pl.jump_buffer -= dt;
    pl.slide_t = (pl.slide_t - dt).max(0.0);
    pl.wall_coyote = (pl.wall_coyote - dt).max(0.0);
    if pl.wall_run_t > 0.0 {
        pl.wall_run_t = (pl.wall_run_t - dt).max(0.0);
    }

    let rot = Quat::from_rotation_y(pl.yaw);
    let forward = rot * Vec3::NEG_Z;
    let right = rot * Vec3::X;
    let wish = (forward * input.axis.y + right * input.axis.x).normalize_or_zero();
    let sprinting = input.sprint && input.axis.y > 0.1;
    let jump_scale = up.jump * if vitals.jump_boost > 0.0 { 1.25 } else { 1.0 };
    let speed = RUN_SPEED
        * up.speed
        * if vitals.speed_boost > 0.0 { 1.35 } else { 1.0 }
        * if sprinting { 1.3 } else { 1.0 };

    let mut vel = pl.vel;
    let mut vel_h = horizontal(vel);

    if input.dash && pl.dash_cd <= 0.0 && pl.dash_t <= 0.0 {
        pl.dash_dir = if wish != Vec3::ZERO {
            wish
        } else {
            horizontal(forward).normalize_or_zero()
        };
        pl.dash_t = 0.17;
        pl.dash_cd = 1.15 * up.dash_cd;
        pl.slide_t = 0.0;
        pl.wall_run_t = 0.0;
        vitals.invuln = vitals.invuln.max(0.3);
        cam_fx.fov_kick += 12.0;
        sfx.write(PlaySfx::ui(Sfx::Dash));
    }

    if input.jump_pressed {
        pl.jump_buffer = 0.14;
    }
    if input.jump_held && pl.grounded {
        pl.jump_buffer = pl.jump_buffer.max(0.05);
    }

    if input.slide_pressed
        && pl.grounded
        && pl.slide_t <= 0.0
        && pl.dash_t <= 0.0
        && pl.slam_t <= 0.0
        && vel_h.length() > 4.5
    {
        pl.slide_t = 0.9 + 0.25 * (up.slide - 1.0);
        vel_h = vel_h.normalize() * vel_h.length().max(speed * 1.55).max(15.5);
        cam_fx.fov_kick += 7.0;
        sfx.write(PlaySfx::ui(Sfx::Slide));
    }

    // Ultrakill-style ground slam: CTRL in air.
    if input.slide_pressed
        && !pl.grounded
        && pl.air_time > 0.12
        && pl.dash_t <= 0.0
        && pl.slam_t <= 0.0
    {
        pl.slam_t = 1.2;
        pl.wall_run_t = 0.0;
        pl.slide_t = 0.0;
        vel.y = -46.0;
        vel_h *= 0.35;
        cam_fx.fov_kick += 10.0;
        sfx.write(PlaySfx::ui(Sfx::Dash));
    }

    let wall_n = level.wall_normal_at(tf.translation, PLAYER_RADIUS);
    let wall_running = pl.wall_run_t > 0.0;

    if pl.slam_t > 0.0 {
        pl.slam_t = (pl.slam_t - dt).max(0.0);
        vel.y = vel.y.min(-42.0);
        vel_h *= (1.0 - 4.0 * dt).max(0.0);
    }

    if pl.dash_t > 0.0 {
        vel_h = pl.dash_dir * 38.0;
        vel.y = 0.0;
        pl.slam_t = 0.0;
    } else if pl.slam_t > 0.0 {
        // Dive state already applied above.
    } else if wall_running {
        if let Some(n) = wall_n {
            pl.wall_normal = n;
            pl.wall_coyote = 0.16;
            let along = horizontal(wish - n * wish.dot(n));
            let along = if along.length_squared() > 0.01 {
                along.normalize()
            } else {
                let tangent = Vec3::new(-n.z, 0.0, n.x);
                if forward.dot(tangent) >= 0.0 {
                    tangent
                } else {
                    -tangent
                }
            };
            let run_speed = speed * 1.35;
            vel_h = along * run_speed - n * 1.5;
            vel.y += (0.35 - vel.y) * (28.0 * dt).min(1.0);
            pl.air_jumps = AIR_JUMPS;
            cam_fx.fov_kick = cam_fx.fov_kick.max(4.0);
        } else {
            pl.wall_run_t = 0.0;
        }
        if !input.jump_held && input.axis.y < 0.1 {
            pl.wall_run_t = 0.0;
        }
    } else {
        if pl.slide_t > 0.0 {
            if !input.slide_held && pl.slide_t > 0.15 {
                pl.slide_t = 0.15;
            }
            let before = vel_h.length();
            vel_h *= (1.0 - 1.05 * dt).max(0.0);
            vel_h += wish * 7.0 * dt;
            if vel_h.length() > before {
                vel_h = vel_h.normalize_or_zero() * before;
            }
            if vel_h.length() < 5.0 {
                pl.slide_t = 0.0;
            }
        } else if pl.grounded {
            let rate = if vel_h.length() > speed * 1.05 {
                18.0
            } else {
                80.0
            };
            vel_h = vel_h.move_towards(wish * speed, rate * dt);
        } else {
            let cur = vel_h.dot(wish);
            let add = (speed * 0.95 - cur).clamp(0.0, 56.0 * dt);
            vel_h += wish * add;
        }
        vel.y -= GRAVITY * dt;
    }

    // Start a wall-run when airborne beside a wall with forward speed.
    if !pl.grounded
        && pl.dash_t <= 0.0
        && pl.wall_run_t <= 0.0
        && pl.slide_t <= 0.0
        && tf.translation.y > 0.45
        && vel_h.length() > 5.5
        && (input.jump_held || input.axis.y > 0.2)
    {
        if let Some(n) = wall_n {
            let approach = if wish != Vec3::ZERO {
                wish
            } else {
                horizontal(forward)
            };
            let into = (-n).dot(approach);
            let along = horizontal(vel_h - n * vel_h.dot(n)).length();
            if into > -0.15 && along > 3.5 {
                pl.wall_run_t = 1.35;
                pl.wall_normal = n;
                pl.wall_coyote = 0.16;
                pl.air_jumps = AIR_JUMPS;
                cam_fx.fov_kick += 5.0;
                sfx.write(PlaySfx::ui(Sfx::Slide));
            }
        }
    }

    // Jump: ground / coyote, wall-jump, then air-jump.
    if pl.jump_buffer > 0.0 && pl.dash_t <= 0.0 {
        let can_ground = pl.grounded || pl.coyote > 0.0;
        let can_wall = pl.wall_run_t > 0.0 || pl.wall_coyote > 0.0;
        if can_ground {
            vel.y = 10.2 * jump_scale;
            if pl.slide_t > 0.0 {
                vel_h *= 1.15;
                pl.slide_t = 0.0;
            }
            pl.grounded = false;
            pl.coyote = 0.0;
            pl.jump_buffer = 0.0;
            pl.air_jumps = AIR_JUMPS;
            sfx.write(PlaySfx::ui(Sfx::Jump));
        } else if can_wall {
            let n = if pl.wall_normal.length_squared() > 0.1 {
                pl.wall_normal.normalize()
            } else {
                wall_n.unwrap_or(horizontal(forward))
            };
            vel_h = horizontal(vel_h + n * 11.5 + wish * 3.0);
            if vel_h.length() < 12.0 {
                vel_h = vel_h.normalize_or_zero() * 12.0;
            }
            vel.y = 10.5 * jump_scale;
            pl.wall_run_t = 0.0;
            pl.wall_coyote = 0.0;
            pl.jump_buffer = 0.0;
            pl.air_jumps = AIR_JUMPS;
            cam_fx.fov_kick += 6.0;
            sfx.write(PlaySfx::ui(Sfx::Jump));
        } else if pl.air_jumps > 0 {
            vel.y = 9.0 * jump_scale;
            if wish != Vec3::ZERO {
                vel_h = vel_h.move_towards(wish * speed * 1.15, 8.0);
            }
            pl.air_jumps -= 1;
            pl.jump_buffer = 0.0;
            cam_fx.fov_kick += 3.0;
            sfx.write(PlaySfx::ui(Sfx::Jump));
        }
    }

    vel.x = vel_h.x;
    vel.z = vel_h.z;

    let pos = tf.translation;
    let delta = Vec3::new(vel.x, 0.0, vel.z) * dt;
    let (mut np, blocked) = level.slide_move(pos, delta, PLAYER_RADIUS);
    if (np.x - pos.x - delta.x).abs() > 1e-4 {
        vel.x *= 0.2;
    }
    if (np.z - pos.z - delta.z).abs() > 1e-4 {
        vel.z *= 0.2;
    }
    // Mantle onto cover / platforms while holding jump.
    if blocked
        && !pl.grounded
        && input.jump_held
        && pos.y > 0.25
        && pos.y < COVER_H + 0.4
        && !level.solid_at(
            pos.x + delta.x,
            pos.z + delta.z,
            PLAYER_RADIUS,
            COVER_H + 0.1,
        )
    {
        vel.y = vel.y.max(7.0);
    }

    let ground = level.ground_at(np.x, np.z, PLAYER_RADIUS, pos.y);
    let mut y = pos.y + vel.y * dt;
    let was_slamming = pl.slam_t > 0.0;
    if vel.y <= 0.0 && y <= ground {
        if !pl.grounded && (pl.air_time > 0.3 || vel.y < -10.0 || was_slamming) {
            sfx.write(PlaySfx::ui(Sfx::Land));
            cam_fx.shake((-vel.y / 40.0).clamp(0.05, if was_slamming { 0.55 } else { 0.3 }));
        }
        if was_slamming {
            // Shockwave slam — rewards aerial aggression.
            cam_fx.punch(0.28, 7.0);
            cam_fx.fov_kick += 8.0;
            cam_fx.say("SLAM");
            sfx.write(PlaySfx::loud(Sfx::Gib, 1.05));
            for (entity, etf, en) in &enemies {
                if en.hp <= 0.0 {
                    continue;
                }
                let d = horizontal(etf.translation - np).length();
                if d > 5.5 || (etf.translation.y - ground).abs() > 3.2 {
                    continue;
                }
                let low = en.hp <= en.max_hp * 0.45;
                let falloff = (1.0 - d / 5.5).max(0.2);
                hits.write(Hit {
                    target: entity,
                    damage: if low {
                        en.max_hp + 1.0
                    } else {
                        (55.0 + pl.air_time * 18.0) * falloff * up.damage
                    },
                    dir: (horizontal(etf.translation - np).normalize_or_zero() + Vec3::Y * 0.8)
                        .normalize_or_zero(),
                    knockback: if low { 32.0 } else { 18.0 + falloff * 10.0 },
                    headshot: false,
                    point: etf.translation + Vec3::Y,
                    kind: if low {
                        HitKind::Finisher
                    } else {
                        HitKind::Slam
                    },
                });
            }
            pl.slam_t = 0.0;
        }
        y = ground;
        vel.y = 0.0;
        pl.grounded = true;
        pl.coyote = 0.12;
        pl.air_time = 0.0;
        pl.air_jumps = AIR_JUMPS;
        pl.wall_run_t = 0.0;
    } else {
        pl.grounded = false;
        pl.air_time += dt;
    }
    if y + 1.8 > WALL_H {
        y = WALL_H - 1.8;
        vel.y = vel.y.min(0.0);
    }
    np.y = y;
    tf.translation = np;
    tf.rotation = Quat::from_rotation_y(pl.yaw);
    pl.vel = vel;

    let speed_h = horizontal(vel).length();
    if pl.grounded && speed_h > 3.0 && pl.slide_t <= 0.0 {
        pl.step_t += speed_h * dt * 0.12;
        pl.bob += speed_h * dt * 1.15;
        if pl.step_t >= 1.0 {
            pl.step_t = 0.0;
            sfx.write(PlaySfx {
                sfx: Sfx::Step,
                pos: None,
                volume: 0.5,
            });
        }
    }
    let wall_lean = if pl.wall_run_t > 0.0 && pl.wall_normal.length_squared() > 0.1 {
        let n = pl.wall_normal.normalize();
        (n.x * forward.z - n.z * forward.x).clamp(-1.0, 1.0) * 0.12
    } else {
        0.0
    };
    let roll_target = -input.axis.x * 0.035 + if pl.slide_t > 0.0 { 0.05 } else { 0.0 } + wall_lean;
    pl.roll += (roll_target - pl.roll) * (10.0 * dt).min(1.0);
    let eye_target = if pl.slide_t > 0.0 { 0.8 } else { EYE_H };
    pl.eye += (eye_target - pl.eye) * (14.0 * dt).min(1.0);

    if pl.slide_t > 0.15 || pl.dash_t > 0.0 {
        let sliding = pl.dash_t <= 0.0;
        let dir = horizontal(vel).normalize_or_zero();
        for (entity, etf, en) in &enemies {
            if en.slide_cd > 0.0 || en.hp <= 0.0 {
                continue;
            }
            let d = horizontal(etf.translation - np);
            if d.length() < en.radius + PLAYER_RADIUS + 0.55
                && (etf.translation.y - np.y).abs() < 1.6
            {
                let low = en.hp <= en.max_hp * 0.4;
                let dmg = if sliding {
                    70.0 * up.slide * up.damage
                } else {
                    48.0 * up.damage
                };
                hits.write(Hit {
                    target: entity,
                    damage: if low { dmg * 2.0 } else { dmg },
                    dir: (dir + Vec3::Y * 0.35).normalize_or_zero(),
                    knockback: if low { 28.0 } else { 22.0 },
                    headshot: false,
                    point: etf.translation + Vec3::Y,
                    kind: if low && sliding {
                        HitKind::Finisher
                    } else if sliding {
                        HitKind::Slide
                    } else {
                        HitKind::Dash
                    },
                });
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn player_damage(
    mut events: EventReader<PlayerHit>,
    mut vitals: ResMut<Vitals>,
    up: Res<Upgrades>,
    mut cam_fx: ResMut<CameraFx>,
    mut stats: ResMut<crate::core::RunStats>,
    mut sfx: EventWriter<PlaySfx>,
    mut hits: EventWriter<Hit>,
    mut next_phase: ResMut<NextState<Phase>>,
    bot: Option<Res<BotMode>>,
    debug: Res<DebugCheats>,
    mut player: Query<(&Transform, &mut Player)>,
    enemies: Query<(Entity, &Transform, &Enemy), Without<Player>>,
) {
    let Ok((tf, mut pl)) = player.single_mut() else {
        return;
    };
    let god = debug.god || bot.as_ref().is_some_and(|b| b.god);
    for ev in events.read() {
        if god || vitals.invuln > 0.0 {
            continue;
        }
        let mut incoming = ev.damage;
        if vitals.resist_boost > 0.0 {
            incoming *= 0.55;
        }
        let absorbed = vitals.armor.min(incoming * 0.6);
        vitals.armor -= absorbed;
        let dmg = incoming - absorbed;
        vitals.hp -= dmg;
        vitals.invuln = 0.08;
        stats.damage_taken += dmg;
        cam_fx.hurt = (cam_fx.hurt + 0.6).min(1.0);
        cam_fx.shake(0.25);
        sfx.write(PlaySfx::ui(Sfx::PlayerHurt));
        if up.thorns > 0.0 {
            for (entity, etf, _) in &enemies {
                if etf.translation.distance(tf.translation) < 4.5 {
                    hits.write(Hit {
                        target: entity,
                        damage: up.thorns,
                        dir: horizontal(etf.translation - tf.translation).normalize_or_zero(),
                        knockback: 4.0,
                        kind: HitKind::Melee,
                        headshot: false,
                        point: etf.translation + Vec3::Y,
                    });
                }
            }
        }
        if ev.knock > 0.0 {
            let away = horizontal(tf.translation - ev.from).normalize_or_zero();
            pl.vel += away * ev.knock + Vec3::Y * 1.5;
        }
        if vitals.hp <= 0.0 {
            if vitals.spend_life() {
                cam_fx.say(format!("EXTRA LIFE  ×{}", vitals.lives));
                cam_fx.heal = 0.8;
                cam_fx.shake(0.45);
                sfx.write(PlaySfx::ui(Sfx::Pickup));
                continue;
            }
            vitals.hp = 0.0;
            next_phase.set(Phase::Dead);
            return;
        }
    }
}

#[allow(clippy::type_complexity)]
fn camera_rig(
    time: Res<Time>,
    settings: Res<Settings>,
    cam_fx: Res<CameraFx>,
    player: Query<(&Transform, &Player), Without<GameCamera>>,
    mut camera: Query<(&mut Transform, &mut Projection), With<GameCamera>>,
) {
    let (Ok((ptf, pl)), Ok((mut ctf, mut proj))) = (player.single(), camera.single_mut()) else {
        return;
    };
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    let shake = cam_fx.trauma * cam_fx.trauma;
    let bob = if pl.grounded && pl.slide_t <= 0.0 {
        pl.bob.sin().abs() * 0.045 - 0.02
    } else {
        0.0
    };
    ctf.translation = pl.eye_pos(ptf.translation)
        + Vec3::new((t * 53.0).sin(), (t * 61.0).cos(), (t * 47.0).sin()) * shake * 0.12
        + Vec3::Y * bob;
    let pitch = pl.pitch + cam_fx.recoil.to_radians() * 0.7 + (t * 71.0).sin() * shake * 0.05;
    let yaw = pl.yaw + (t * 43.0).cos() * shake * 0.05;
    let roll = pl.roll + (t * 57.0).sin() * shake * 0.08;
    ctf.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);

    let speed_h = horizontal(pl.vel).length();
    let mut fov = settings.fov + cam_fx.fov_kick + (speed_h - 9.0).clamp(0.0, 8.0) * 0.8;
    if pl.slide_t > 0.0 {
        fov += 5.0;
    }
    if pl.wall_run_t > 0.0 {
        fov += 6.0;
    }
    if cam_fx.zoom {
        fov = 28.0;
    }
    if let Projection::Perspective(p) = proj.as_mut() {
        let current = p.fov.to_degrees();
        let next = current + (fov - current) * (12.0 * dt).min(1.0);
        let next = next.to_radians();
        if (p.fov - next).abs() > 0.0008 {
            p.fov = next;
        }
    }
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerInput>()
            .add_systems(Update, gather_input.in_set(Sim::Input))
            .add_systems(Update, player_move.in_set(Sim::Move))
            .add_systems(Update, player_damage.in_set(Sim::Resolve))
            .add_systems(Update, camera_rig.in_set(Sim::Camera));
    }
}
