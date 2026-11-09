//! Weapon definitions, ammo, firing, reloading, melee and the first-person viewmodel.

mod arsenal;
mod combat;
mod defs;
mod viewmodel;

pub use arsenal::Arsenal;
pub use defs::{WeaponFamily, WeaponKind};

use bevy::prelude::*;

use crate::core::Sim;

pub struct WeaponPlugin;

impl Plugin for WeaponPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Arsenal>()
            .add_systems(
                Update,
                (
                    arsenal::weapon_handling,
                    combat::weapon_fire,
                    combat::melee_attack,
                )
                    .chain()
                    .in_set(Sim::Combat),
            )
            .add_systems(
                Update,
                (viewmodel::viewmodel_sync, viewmodel::viewmodel_anim)
                    .chain()
                    .in_set(Sim::Camera),
            );
    }
}
