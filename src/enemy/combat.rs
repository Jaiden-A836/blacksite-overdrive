//! Damage resolution, corpses, and visual feedback.

use bevy::prelude::*;
use rand::Rng;

use super::boss::BossKit;
use super::{Corpse, Enemy, Model};
use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{
    horizontal, CameraFx, EnemyKind, Explode, Hit, HitKind, Kill, PlaySfx, Vitals, GRAVITY,
};
use crate::fx::{Fx, KillFxKind};
use crate::item_sprites::ItemSprites;
use crate::level::Level;
use crate::pickups::{spawn_pickup, PickupKind};

#[allow(clippy::too_many_arguments)]
pub(super) fn enemy_hits(
    mut commands: Commands,
    mut fx: Fx,
    assets: Res<GameAssets>,
    items: Res<ItemSprites>,
    level: Res<Level>,
    vitals: Res<Vitals>,
    mut hits: EventReader<Hit>,
    mut kills: EventWriter<Kill>,
    mut explosions: EventWriter<Explode>,
    mut sfx: EventWriter<PlaySfx>,
    mut cam_fx: ResMut<CameraFx>,
    mut enemies: Query<(&Transform, &mut Enemy, Option<&BossKit>)>,
    mut corpses: Query<&mut Corpse>,
) {
    let mut rng = rand::thread_rng();
    for hit in hits.read() {
        if let Ok(mut corpse) = corpses.get_mut(hit.target) {
            corpse.vel += hit.dir * hit.knockback * 0.5 + Vec3::Y * 2.0;
            continue;
        }
        let Ok((tf, mut en, boss)) = enemies.get_mut(hit.target) else {
            continue;
        };
        let boss_tier = boss.map(|k| k.tier).unwrap_or(0);
        if en.hp <= 0.0 {
            continue;
        }
        let execution = matches!(hit.kind, HitKind::Melee | HitKind::Finisher | HitKind::Slam)
            && (crate::weapons::is_executable(&en) || hit.kind == HitKind::Finisher);
        let damage = if execution || hit.kind == HitKind::Finisher {
            en.hp + 1.0
        } else {
            // Shields take reduced frontal bullet damage.
            let mut d = hit.damage;
            if en.kind == EnemyKind::Shield && hit.kind == HitKind::Bullet {
                let to_hit = horizontal(hit.point - tf.translation).normalize_or_zero();
                let facing = tf.forward();
                let face = Vec3::new(facing.x, 0.0, facing.z).normalize_or_zero();
                if to_hit.dot(face) > 0.35 {
                    d *= 0.35;
                }
            }
            d
        };
        en.hp -= damage;
        en.flash = 0.12;
        en.awake = true;
        let resist = en.scale;
        en.vel += hit.dir * hit.knockback * resist + Vec3::Y * (hit.knockback * 0.12 * resist);
        if matches!(hit.kind, HitKind::Slide | HitKind::Dash) {
            // One hit per pass: without this a slide re-hits every frame of overlap.
            en.slide_cd = 0.45;
        }
        if hit.kind == HitKind::Melee {
            // Quick punch stuns long enough to set up a glory kill / parry follow-up.
            en.stagger = en.stagger.max(1.05);
        } else if hit.kind == HitKind::Parry {
            en.stagger = en.stagger.max(0.55);
        } else if hit.kind == HitKind::Chainsaw {
            en.stagger = en.stagger.max(0.2);
        } else if hit.knockback * resist > 6.0 {
            en.stagger = 0.22;
        }
        cam_fx.hitmarker = 1.0;
        cam_fx.hitmarker_head = hit.headshot || hit.kind == HitKind::Finisher;
        let pos = tf.translation;
        sfx.write(PlaySfx::loud(
            if hit.headshot || hit.kind == HitKind::Finisher {
                Sfx::HeadShot
            } else {
                Sfx::HitMarker
            },
            if hit.headshot { 1.25 } else { 1.05 },
        ));
        fx.impact_sparks(
            hit.point,
            hit.dir,
            hit.headshot || hit.kind == HitKind::Finisher,
        );
        let gore_n = if hit.kind == HitKind::Finisher {
            28
        } else if hit.headshot {
            18
        } else if matches!(hit.kind, HitKind::Explosion | HitKind::Slam) {
            16
        } else {
            10
        };
        fx.gore_burst(&level, hit.point, -hit.dir, gore_n);
        if hit.headshot || hit.kind == HitKind::Finisher {
            fx.arterial_spray(
                &level,
                hit.point,
                -hit.dir,
                if hit.kind == HitKind::Finisher { 12 } else { 8 },
            );
        }
        cam_fx.punch(0.06, if hit.headshot { 1.8 } else { 0.7 });

        if en.hp > 0.0 {
            sfx.write(PlaySfx {
                sfx: Sfx::EnemyHurt,
                pos: Some(pos),
                volume: 1.15,
            });
            continue;
        }

        if let Some(l) = en.laser.take() {
            commands.entity(l).despawn();
        }
        let via = hit.kind;
        let headshot = hit.headshot || via == HitKind::Finisher;
        let kill_kind = KillFxKind::of(via, headshot);
        cam_fx.kill_hit(kill_kind);
        sfx.write(PlaySfx {
            sfx: Sfx::EnemyDie,
            pos: Some(pos),
            volume: 1.35,
        });
        sfx.write(PlaySfx::loud(
            match kill_kind {
                KillFxKind::Finisher => Sfx::Finisher,
                KillFxKind::Explosive | KillFxKind::Headshot => Sfx::Gib,
                KillFxKind::Normal => Sfx::KillConfirm,
            },
            1.2,
        ));
        if matches!(kill_kind, KillFxKind::Finisher | KillFxKind::Explosive) {
            sfx.write(PlaySfx::loud(Sfx::Gib, 1.1));
        }
        kills.write(Kill {
            kind: en.kind,
            elite: en.elite,
            headshot,
            via,
            execution: execution || via == HitKind::Finisher || via == HitKind::Parry,
        });
        // Stylish / elite kills sometimes drop grenades.
        if matches!(via, HitKind::Parry | HitKind::Finisher | HitKind::Slam)
            || en.elite
            || rng.gen_bool(0.08)
        {
            spawn_pickup(
                &mut commands,
                &assets,
                &items,
                PickupKind::Grenade,
                pos + Vec3::Y * 0.4,
            );
        }
        if en.kind == EnemyKind::Bomber {
            explosions.write(Explode {
                pos: pos + Vec3::Y * 0.8,
                radius: 4.2,
                damage: 28.0 * en.dmg_scale,
                by_player: true,
                force: 16.0,
            });
        }
        let launch = hit.dir * (hit.knockback * 1.05 + 6.0)
            + horizontal(en.vel) * 0.5
            + Vec3::Y * (3.5 + hit.knockback * 0.3);
        fx.kill_burst(&level, pos, hit.dir, kill_kind);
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

        let low_hp = vitals.hp < vitals.max_hp * 0.55;
        let mut drops = Vec::new();
        let roll: f32 = rng.gen();
        if roll < if low_hp { 0.42 } else { 0.22 } {
            drops.push(PickupKind::Health);
        } else if roll < 0.42 {
            drops.push(PickupKind::Ammo);
        } else if roll < 0.50 {
            drops.push(PickupKind::Armor);
        } else if roll < 0.54 {
            drops.push(PickupKind::DamageBoost);
        } else if roll < 0.58 {
            drops.push(PickupKind::SpeedBoost);
        } else if roll < 0.61 {
            drops.push(PickupKind::RapidBoost);
        } else if roll < 0.63 {
            drops.push(PickupKind::ResistBoost);
        } else if roll < 0.645 {
            drops.push(PickupKind::JumpBoost);
        } else if roll < 0.655 {
            drops.push(PickupKind::MagnetBoost);
        } else if roll < 0.665 {
            drops.push(PickupKind::CoinBoost);
        }
        if en.elite {
            drops.push(PickupKind::Health);
            drops.push(PickupKind::Ammo);
            drops.push(PickupKind::Armor);
        }
        if en.kind.is_boss() {
            // Bosses drop one saw fuel; higher-tier kits lean toward a second.
            drops.push(PickupKind::SawFuel);
            let second_fuel = 0.28 + boss_tier as f32 * 0.06;
            if rng.gen_bool(second_fuel as f64) {
                drops.push(PickupKind::SawFuel);
            }
            if boss_tier >= 3 && rng.gen_bool(0.25) {
                drops.push(PickupKind::Ammo);
                drops.push(PickupKind::DamageBoost);
            }
            // Extra lives: often none, commonly one, rarely two (tier nudges odds).
            let none_p = (0.42 - boss_tier as f32 * 0.03).max(0.28);
            let one_p = none_p + 0.46;
            let life_roll: f32 = rng.gen();
            let life_drops = if life_roll < none_p {
                0
            } else if life_roll < one_p {
                1
            } else {
                2
            };
            for _ in 0..life_drops {
                drops.push(PickupKind::Life);
            }
            cam_fx.say(if boss_tier >= 3 {
                "BOSS DOWN — HEAVY CACHE"
            } else {
                "BOSS DOWN"
            });
        } else if rng.gen_bool(0.015) {
            // Rare non-boss fuel so the saw stays a limited resource.
            drops.push(PickupKind::SawFuel);
        }
        // Extra lives almost never drop from normal enemies.
        if !en.kind.is_boss() && rng.gen_bool(0.004) {
            drops.push(PickupKind::Life);
        }
        if hit.kind == HitKind::Finisher {
            // Glory kills: heavy health payout, light ammo.
            drops.push(PickupKind::Health);
            drops.push(PickupKind::Health);
            drops.push(PickupKind::Armor);
        } else if hit.kind == HitKind::Chainsaw {
            // Chainsaw: ammo-first, small heal.
            drops.push(PickupKind::Ammo);
            drops.push(PickupKind::Ammo);
            if rng.gen_bool(0.45) {
                drops.push(PickupKind::Health);
            }
        }
        for (i, kind) in drops.into_iter().enumerate() {
            let offset = Vec3::new(i as f32 * 0.6 - 0.3, 0.0, 0.0);
            spawn_pickup(
                &mut commands,
                &assets,
                &items,
                kind,
                Vec3::new(pos.x, 0.0, pos.z) + offset,
            );
        }
    }
}

pub(super) fn corpse_update(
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

fn quantize_pulse(t: f32, speed: f32, amp: f32) -> f32 {
    let s = (t * speed).sin() * 0.5 + 0.5;
    (s * 6.0).round() / 6.0 * amp
}

#[allow(clippy::type_complexity)]
pub(super) fn enemy_visuals(
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    camera: Query<&Transform, (With<crate::core::GameCamera>, Without<Model>)>,
    enemies: Query<(&Transform, &Enemy), Without<Model>>,
    mut models: Query<&mut Transform, (With<Model>, Without<Enemy>)>,
) {
    let t = time.elapsed_secs();
    let Ok(cam) = camera.single() else {
        return;
    };
    for (etf, en) in &enemies {
        let to_cam = cam.translation - etf.translation;
        if to_cam.length_squared() > 100.0 * 100.0 {
            continue;
        }
        let base = en.base.to_linear();
        let mut emissive = if en.elite {
            base * 0.45
        } else {
            LinearRgba::BLACK
        };
        let mut color = en.base;
        if en.flash > 0.0 {
            emissive = LinearRgba::rgb(2.8, 2.8, 2.8);
            color = Color::WHITE;
        } else if crate::weapons::is_executable(en) {
            // Flashing glory-kill cue — press F in range.
            let pulse = quantize_pulse(t, 18.0, 2.4);
            emissive = LinearRgba::rgb(pulse, pulse * 0.55, 0.08);
            color = Color::srgb(1.0, 0.78, 0.2);
        } else if en.windup > 0.0 {
            let pulse = quantize_pulse(t, 22.0, 2.0);
            emissive = LinearRgba::rgb(pulse, pulse * 0.15, 0.05);
        } else if en.kind == EnemyKind::Bomber && en.awake {
            let pulse = quantize_pulse(t, 9.0, 1.5);
            emissive = LinearRgba::rgb(pulse, pulse * 0.4, 0.0);
        } else if en.kind == EnemyKind::Berserker && en.hp < en.max_hp * 0.5 {
            let pulse = quantize_pulse(t, 14.0, 1.8);
            emissive = LinearRgba::rgb(pulse, pulse * 0.15, 0.0);
        } else if matches!(en.kind, EnemyKind::Stalker | EnemyKind::Crawler) && en.awake {
            emissive = LinearRgba::rgb(0.4, 0.12, 0.55);
        } else if en.kind == EnemyKind::Virt && en.awake {
            let pulse = quantize_pulse(t, 6.0, 0.9);
            emissive = LinearRgba::rgb(pulse, pulse * 0.85, pulse * 0.4);
        }
        let changed = materials
            .get(&en.mat)
            .is_some_and(|m| m.emissive != emissive || m.base_color != color);
        if changed {
            if let Some(m) = materials.get_mut(&en.mat) {
                m.emissive = emissive;
                m.base_color = color;
            }
        }
        if let Ok(mut tf) = models.get_mut(en.model) {
            let speed = horizontal(en.vel).length();
            let bob = if en.awake {
                (en.anim * 9.0).sin().abs() * 0.05 * (speed / 5.0).min(1.5)
            } else {
                (en.anim * 1.5).sin() * 0.015
            };
            // Yaw-only billboard toward camera (Doom / PS1 upright sprites).
            let world_yaw = Quat::from_rotation_y(to_cam.x.atan2(to_cam.z));
            let local = etf.rotation.inverse() * world_yaw;
            tf.translation.y = bob;
            tf.rotation = local;
        }
    }
}
