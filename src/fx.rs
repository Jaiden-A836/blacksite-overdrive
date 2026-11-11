//! Particles, tracers, decals, gore and screen feedback.
//!
//! Gameplay systems take the [`Fx`] system parameter to emit effects; the
//! pooled entities and their lifetimes are managed here.

mod emit;
mod pool;
mod screen;

pub use emit::Fx;
pub use pool::{FxPool, GoreBudget};
pub use screen::KillFxKind;

use bevy::prelude::*;

use crate::core::{AppState, Boot, Sim};

pub struct FxPlugin;

impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GoreBudget>()
            .init_resource::<FxPool>()
            .add_systems(Update, pool::maintain_fx_pool.in_set(Boot::Recycle))
            .add_systems(OnExit(AppState::Run), pool::recycle_fx_on_exit)
            .add_systems(
                Update,
                (
                    pool::update_particles,
                    pool::update_tracers,
                    pool::update_decals,
                    screen::update_lights,
                    screen::update_fireballs,
                    screen::update_shockwaves,
                    screen::explosion_visuals,
                    screen::decay_camera_fx,
                    screen::apply_bloom,
                )
                    .in_set(Sim::Fx),
            )
            .add_systems(Update, screen::apply_hitstop);
    }
}
