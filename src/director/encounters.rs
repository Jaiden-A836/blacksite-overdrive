//! Encounter composition and arena wave spawning.

use bevy::prelude::*;
use rand::Rng;

use crate::assets::GameAssets;
use crate::core::{EnemyKind, RunStats};
use crate::enemy::{spawn_enemy, EnemySprites};
use crate::level::{self, Level, RoomKind};
use crate::progression::Progress;

use super::FloorState;

pub(crate) fn hp_scale(diff: f32) -> f32 {
    1.0 + 0.028 * diff
}

pub(crate) fn dmg_scale(diff: f32) -> f32 {
    (1.0 + 0.016 * diff).min(1.7)
}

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
pub(crate) fn compose_encounter(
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
    }
    if diff >= 4.0 {
        pool.push(EnemyKind::Goliath);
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
            out.push((EnemyKind::Warden, false));
            out.push((EnemyKind::Leaper, false));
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
            out.push((EnemyKind::Goliath, false));
            out.push((EnemyKind::Swarm, false));
            left -= 7.05;
        }
        _ => {}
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
        let k = if diff >= 4.0 && rng.gen_bool(0.4) {
            EnemyKind::Goliath
        } else if diff >= 3.0 && rng.gen_bool(0.45) {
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
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_arena_wave(
    commands: &mut Commands,
    fx: &mut crate::fx::FxPool,
    assets: &GameAssets,
    sprites: &EnemySprites,
    materials: &mut Assets<StandardMaterial>,
    level: &Level,
    room: &level::Room,
    room_idx: usize,
    floor: &mut FloorState,
    rng: &mut impl Rng,
    diff: f32,
    budget: f32,
    player_pos: Vec3,
    burst_mat: &Handle<StandardMaterial>,
) {
    let squad = compose_encounter(rng, diff, budget, RoomKind::Arena);
    for (kind, elite) in squad {
        let Some(p) = level.random_floor_in(room, rng, 1) else {
            continue;
        };
        if p.distance(player_pos) < 7.5 {
            continue;
        }
        spawn_enemy(
            commands,
            assets,
            sprites,
            materials,
            kind,
            elite,
            p,
            room_idx,
            hp_scale(diff),
            dmg_scale(diff),
            true,
        );
        floor.total += 1;
        floor.arena_alive[room_idx] += 1;
        crate::fx::flash_light(
            commands,
            p + Vec3::Y,
            Color::srgb(0.4, 0.8, 1.0),
            450_000.0,
            0.35,
            7.0,
        );
        crate::fx::burst(
            commands,
            fx,
            assets,
            burst_mat,
            p + Vec3::Y,
            Vec3::Y,
            5,
            5.0,
            0.12,
            0.45,
            3.0,
            false,
        );
    }
}
