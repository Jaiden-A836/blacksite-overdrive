//! Run reset, cleanup, and floor transition.

use bevy::prelude::*;
use rand::Rng;

use crate::core::{AppState, CameraFx, LevelEntity, Player, RunEntity, RunStats, Vitals};
use crate::level::{Level, THEMES};
use crate::progression::{Combo, Progress, Upgrades, Wallet};
use crate::weapons::{Arsenal, Chainsaw, GrenadeLoadout, MeleeState};

use super::{FloorState, GenRequest, RunSeed};

#[allow(clippy::too_many_arguments)]
pub(crate) fn reset_run(
    mut commands: Commands,
    mut vitals: ResMut<Vitals>,
    mut stats: ResMut<RunStats>,
    mut progress: ResMut<Progress>,
    mut upgrades: ResMut<Upgrades>,
    mut arsenal: ResMut<Arsenal>,
    mut melee: ResMut<MeleeState>,
    mut saw: ResMut<Chainsaw>,
    mut nades: ResMut<GrenadeLoadout>,
    mut combo: ResMut<Combo>,
    mut wallet: ResMut<Wallet>,
    mut cam_fx: ResMut<CameraFx>,
    mut gen: ResMut<GenRequest>,
    mut floor: ResMut<FloorState>,
) {
    *vitals = Vitals::default();
    *stats = RunStats::default();
    *progress = Progress::default();
    *upgrades = Upgrades::default();
    *arsenal = Arsenal::default();
    *melee = MeleeState::default();
    *saw = Chainsaw::default();
    *nades = GrenadeLoadout::default();
    *combo = Combo::default();
    *wallet = Wallet { coins: 10 };
    *cam_fx = CameraFx::default();
    let mut rng = rand::thread_rng();
    let next_shop_floor = if std::env::var("BLACKSITE_SHOP").is_ok() {
        1
    } else {
        rng.gen_range(3..=4)
    };
    *floor = FloorState {
        next_shop_floor,
        ..default()
    };
    commands.insert_resource(RunSeed {
        seed: rng.gen(),
        theme_offset: rng.gen_range(0..THEMES.len()),
    });
    commands.spawn((
        Transform::default(),
        Visibility::default(),
        Player::new(0.0),
        RunEntity,
    ));
    gen.0 = true;
}

pub(crate) fn cleanup_run(
    mut commands: Commands,
    run: Query<Entity, With<RunEntity>>,
    level_entities: Query<Entity, With<LevelEntity>>,
) {
    for e in &run {
        commands.entity(e).despawn();
    }
    for e in &level_entities {
        commands.entity(e).despawn();
    }
    commands.remove_resource::<Level>();
}

pub(crate) fn to_restart(mut next: ResMut<NextState<AppState>>) {
    next.set(AppState::Run);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn transition_tick(
    time: Res<Time>,
    mut floor: ResMut<FloorState>,
    mut gen: ResMut<GenRequest>,
    mut stats: ResMut<RunStats>,
    mut vitals: ResMut<Vitals>,
    mut arsenal: ResMut<Arsenal>,
    mut nades: ResMut<GrenadeLoadout>,
    mut wallet: ResMut<Wallet>,
    up: Res<Upgrades>,
) {
    let before = floor.transition_t;
    floor.transition_t += time.delta_secs();
    if before < 1.6 && floor.transition_t >= 1.6 && !gen.0 {
        // Clearing a floor rewards a bounty and a partial resupply.
        stats.score += 500 * stats.floor as u64;
        let payout = ((12 + stats.floor * 2) as f32 * up.coin_mult).round() as u32;
        wallet.coins = wallet.coins.saturating_add(payout);
        vitals.hp = (vitals.hp + vitals.max_hp * 0.4).min(vitals.max_hp);
        vitals.armor = (vitals.armor + 20.0).min(vitals.max_armor);
        arsenal.add_ammo_all(0.4, up.ammo);
        nades.add_ammo(0.35, &up);
        gen.0 = true;
    }
}
