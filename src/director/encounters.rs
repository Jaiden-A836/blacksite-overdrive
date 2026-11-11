//! Encounter composition and arena wave spawning.

use bevy::prelude::*;
use rand::Rng;

use crate::core::{EnemyKind, RunStats};
use crate::enemy::EnemySpawner;
use crate::fx::Fx;
use crate::level::{Level, RoomKind};
use crate::progression::Progress;

/// Running difficulty score: grows with floor depth, player level, time and kills.
pub fn difficulty(stats: &RunStats, progress: &Progress) -> f32 {
    stats.floor.saturating_sub(1) as f32 * 0.55
        + (progress.level.saturating_sub(1)) as f32 * 0.15
        + stats.time / 180.0 * 0.3
        + stats.kills as f32 / 120.0
}

fn enemy_cost(k: EnemyKind) -> f32 {
    match k {
        EnemyKind::Swarm => 0.55,
        EnemyKind::Grunt | EnemyKind::Rusher | EnemyKind::Leaper | EnemyKind::Crawler => 1.0,
        EnemyKind::Bomber | EnemyKind::Stalker | EnemyKind::Phantom => 1.35,
        EnemyKind::Spitter | EnemyKind::Drone | EnemyKind::Flayer => 1.5,
        EnemyKind::Marksman | EnemyKind::Berserker | EnemyKind::Sentry | EnemyKind::Virt => 2.0,
        EnemyKind::Shield | EnemyKind::Cannon => 2.9,
        EnemyKind::Bruiser => 3.2,
        EnemyKind::Heavy | EnemyKind::Warden => 4.2,
        EnemyKind::Goliath => 6.5,
    }
}

/// Pick enemy kinds for a room encounter. Returns (kind, elite) entries.
pub(super) fn compose_encounter(
    rng: &mut impl Rng,
    diff: f32,
    budget: f32,
    kind: RoomKind,
) -> Vec<(EnemyKind, bool)> {
    let mut out = Vec::new();
    let elite_chance = ((diff - 3.5) * 0.035).clamp(0.0, 0.25);
    let mut pool = vec![EnemyKind::Grunt, EnemyKind::Grunt, EnemyKind::Swarm];
    if diff >= 0.3 {
        pool.push(EnemyKind::Rusher);
        pool.push(EnemyKind::Leaper);
        pool.push(EnemyKind::Crawler);
    }
    if diff >= 0.8 {
        pool.push(EnemyKind::Swarm);
        pool.push(EnemyKind::Stalker);
        pool.push(EnemyKind::Phantom);
        pool.push(EnemyKind::Crawler);
    }
    if diff >= 1.2 {
        pool.push(EnemyKind::Bomber);
        pool.push(EnemyKind::Spitter);
        pool.push(EnemyKind::Drone);
    }
    if diff >= 1.4 {
        pool.push(EnemyKind::Sentry);
        pool.push(EnemyKind::Sentry);
    }
    if diff >= 1.8 {
        pool.push(EnemyKind::Marksman);
        pool.push(EnemyKind::Cannon);
        pool.push(EnemyKind::Flayer);
        pool.push(EnemyKind::Sentry);
    }
    if diff >= 2.4 {
        pool.push(EnemyKind::Berserker);
        pool.push(EnemyKind::Shield);
        pool.push(EnemyKind::Virt);
    }
    if diff >= 3.0 {
        pool.push(EnemyKind::Bruiser);
        pool.push(EnemyKind::Heavy);
        pool.push(EnemyKind::Warden);
        // Deeper runs weight bosses harder so kits keep showing up.
        if diff >= 3.8 {
            pool.push(EnemyKind::Warden);
        }
        if diff >= 5.0 {
            pool.push(EnemyKind::Warden);
        }
    }
    if diff >= 4.0 {
        pool.push(EnemyKind::Goliath);
        if diff >= 5.2 {
            pool.push(EnemyKind::Goliath);
        }
        if diff >= 6.5 {
            pool.push(EnemyKind::Goliath);
        }
    }
    let mut left = budget;
    // Scripted openers that force movement / priority targeting.
    match rng.gen_range(0..12) {
        0 if diff >= 3.0 => {
            out.push((EnemyKind::Heavy, false));
            out.push((EnemyKind::Swarm, false));
            out.push((EnemyKind::Swarm, false));
            left -= 5.1;
        }
        1 if diff >= 2.0 => {
            out.push((EnemyKind::Marksman, false));
            out.push((EnemyKind::Rusher, false));
            out.push((EnemyKind::Rusher, false));
            left -= 4.0;
        }
        2 if diff >= 0.3 => {
            for _ in 0..5 {
                out.push((EnemyKind::Swarm, false));
                left -= 0.55;
            }
            out.push((EnemyKind::Leaper, false));
            left -= 1.0;
        }
        3 if diff >= 1.8 => {
            out.push((EnemyKind::Shield, false));
            out.push((EnemyKind::Grunt, false));
            out.push((EnemyKind::Bomber, false));
            left -= 5.15;
        }
        4 if diff >= 2.4 => {
            out.push((EnemyKind::Berserker, false));
            out.push((EnemyKind::Drone, false));
            left -= 3.5;
        }
        5 if diff >= 1.8 => {
            out.push((EnemyKind::Cannon, false));
            out.push((EnemyKind::Swarm, false));
            left -= 3.45;
        }
        6 if diff >= 3.0 => {
            out.push((EnemyKind::Warden, diff >= 5.0 && rng.gen_bool(0.35)));
            out.push((EnemyKind::Leaper, false));
            if diff >= 4.5 {
                out.push((EnemyKind::Rusher, false));
                left -= 1.0;
            }
            left -= 5.2;
        }
        7 => {
            if diff >= 1.4 {
                out.push((EnemyKind::Sentry, false));
                out.push((EnemyKind::Grunt, false));
                out.push((EnemyKind::Grunt, false));
                left -= 3.5;
            } else {
                out.push((EnemyKind::Rusher, false));
                out.push((EnemyKind::Rusher, false));
                out.push((EnemyKind::Grunt, false));
                left -= 3.0;
            }
        }
        8 if diff >= 1.2 => {
            out.push((EnemyKind::Spitter, false));
            out.push((EnemyKind::Crawler, false));
            out.push((EnemyKind::Swarm, false));
            left -= 3.05;
        }
        9 if diff >= 1.8 => {
            out.push((EnemyKind::Flayer, false));
            out.push((EnemyKind::Drone, false));
            out.push((EnemyKind::Crawler, false));
            left -= 4.0;
        }
        10 if diff >= 2.4 => {
            out.push((EnemyKind::Virt, false));
            out.push((EnemyKind::Sentry, false));
            left -= 4.0;
        }
        11 if diff >= 4.0 => {
            out.push((EnemyKind::Goliath, diff >= 5.5 && rng.gen_bool(0.4)));
            out.push((EnemyKind::Swarm, false));
            if diff >= 5.0 {
                out.push((EnemyKind::Swarm, false));
                left -= 0.55;
            }
            left -= 7.05;
        }
        _ => {}
    }
    // Mid/late sectors often open with a boss so procedural kits appear regularly.
    if out.is_empty() && diff >= 4.5 && rng.gen_bool(0.22) {
        let boss = if diff >= 5.5 && rng.gen_bool(0.55) {
            EnemyKind::Goliath
        } else {
            EnemyKind::Warden
        };
        out.push((boss, rng.gen_bool(0.2)));
        left -= enemy_cost(boss);
    }
    while left > 0.4 && out.len() < 24 {
        let k = pool[rng.gen_range(0..pool.len())];
        let c = enemy_cost(k);
        if c > left + 1.0 {
            continue;
        }
        left -= c;
        out.push((k, false));
    }
    for entry in out.iter_mut() {
        if entry.0 != EnemyKind::Bomber && rng.gen::<f32>() < elite_chance {
            entry.1 = true;
        }
    }
    if kind == RoomKind::Elite {
        let k = if diff >= 5.5 || (diff >= 4.0 && rng.gen_bool(0.55)) {
            EnemyKind::Goliath
        } else if diff >= 3.0 && (diff >= 4.2 || rng.gen_bool(0.6)) {
            EnemyKind::Warden
        } else if diff >= 3.0 {
            EnemyKind::Heavy
        } else if diff >= 2.4 {
            EnemyKind::Bruiser
        } else {
            EnemyKind::Berserker
        };
        out.push((k, true));
        out.push((EnemyKind::Leaper, true));
        if diff >= 1.8 {
            out.push((EnemyKind::Flayer, true));
        }
        // Deep elite rooms can stack a second tank.
        if diff >= 6.0 && rng.gen_bool(0.4) {
            out.push((EnemyKind::Warden, true));
        }
    }
    // Arena rooms past mid-run sometimes inject a boss into the mix.
    if kind == RoomKind::Arena && diff >= 4.0 && rng.gen_bool(0.28) {
        let boss = if diff >= 5.0 && rng.gen_bool(0.5) {
            EnemyKind::Goliath
        } else {
            EnemyKind::Warden
        };
        out.push((boss, diff >= 5.5 && rng.gen_bool(0.3)));
    }
    out
}

/// The two escalating waves of an arena fight.
#[derive(Clone, Copy)]
pub(super) enum Wave {
    Ambush,
    Reinforcements,
}

/// Teleport an awake squad into an arena, away from the player. Returns how many spawned.
pub(super) fn spawn_arena_wave(
    spawner: &mut EnemySpawner,
    fx: &mut Fx,
    level: &Level,
    room_idx: usize,
    difficulty: f32,
    player_pos: Vec3,
    wave: Wave,
) -> u32 {
    let mut rng = rand::thread_rng();
    let (budget, sparks) = match wave {
        Wave::Ambush => (4.0 + difficulty * 0.85, spawner.assets.cyan.clone()),
        Wave::Reinforcements => (3.4 + difficulty * 0.7, spawner.assets.magenta.clone()),
    };
    let room = &level.rooms[room_idx];
    let mut spawned = 0;
    for (kind, elite) in compose_encounter(&mut rng, difficulty, budget, RoomKind::Arena) {
        let Some(pos) = level.random_floor_in(room, &mut rng, 1) else {
            continue;
        };
        if pos.distance(player_pos) < 7.5 {
            continue;
        }
        spawner.spawn(kind, elite, pos, room_idx, difficulty, true);
        spawned += 1;
        let at = pos + Vec3::Y;
        fx.flash_light(at, Color::srgb(0.4, 0.8, 1.0), 450_000.0, 0.35, 7.0);
        fx.burst(&sparks, at, Vec3::Y, 5, 5.0, 0.12, 0.45, 3.0, false);
    }
    spawned
}
