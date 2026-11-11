//! Weapon definitions, ammo, firing, melee, chainsaw, grenades and the first-person viewmodel.

mod arsenal;
mod chainsaw;
mod defs;
mod fire;
mod grenades;
mod hitscan;
mod melee;
mod punch;
mod viewmodel;

pub use arsenal::Arsenal;
pub use chainsaw::{is_executable, Chainsaw};
pub use defs::{WeaponFamily, WeaponKind};
pub use grenades::{GrenadeKind, GrenadeLoadout};
pub use melee::MeleeState;

use bevy::prelude::*;

use crate::core::Sim;

pub struct WeaponPlugin;

impl Plugin for WeaponPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Arsenal>()
            .init_resource::<MeleeState>()
            .init_resource::<Chainsaw>()
            .init_resource::<GrenadeLoadout>()
            .add_systems(
                Update,
                (
                    arsenal::weapon_handling,
                    grenades::grenade_handling,
                    grenades::grenade_throw,
                    fire::weapon_fire,
                    punch::melee_attack,
                    chainsaw::chainsaw_attack,
                    punch::parry_projectiles,
                    grenades::grenade_update,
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
