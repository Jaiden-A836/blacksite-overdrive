//! Player weapon inventory and selection.

use bevy::prelude::*;

use super::defs::WeaponKind;
use crate::audio::Sfx;
use crate::core::{PlaySfx, PlayerInput};
use crate::progression::Upgrades;

#[derive(Clone, Copy, Default)]
pub struct Slot {
    pub owned: bool,
    pub mag: u32,
    pub reserve: u32,
}

#[derive(Resource)]
pub struct Arsenal {
    pub slots: [Slot; 12],
    pub current: usize,
    pub cooldown: f32,
    pub reload_left: f32,
    pub swap_t: f32,
    pub spin: f32,
    pub kick: f32,
    pub melee_t: f32,
    pub finisher_t: f32,
}

impl Default for Arsenal {
    fn default() -> Self {
        let mut a = Self {
            slots: [Slot::default(); 12],
            current: 0,
            cooldown: 0.0,
            reload_left: 0.0,
            swap_t: 0.0,
            spin: 0.0,
            kick: 0.0,
            melee_t: 0.0,
            finisher_t: 0.0,
        };
        let def = WeaponKind::Pistol.def();
        a.slots[WeaponKind::Pistol.index()] = Slot {
            owned: true,
            mag: def.mag,
            reserve: def.start_reserve,
        };
        a.current = WeaponKind::Pistol.index();
        a
    }
}

impl Arsenal {
    pub fn kind(&self) -> WeaponKind {
        WeaponKind::ALL[self.current]
    }

    pub fn cap(kind: WeaponKind, mult: f32) -> u32 {
        (kind.def().max_reserve as f32 * mult) as u32
    }

    pub fn give(&mut self, kind: WeaponKind, mult: f32) {
        let i = kind.index();
        let def = kind.def();
        if self.slots[i].owned {
            let add = def.start_reserve / 2 + def.mag;
            self.slots[i].reserve = (self.slots[i].reserve + add).min(Self::cap(kind, mult));
        } else {
            self.slots[i] = Slot {
                owned: true,
                mag: def.mag,
                reserve: def.start_reserve,
            };
            self.current = i;
            self.reload_left = 0.0;
            self.swap_t = 0.3;
        }
    }

    pub fn add_ammo_all(&mut self, fraction: f32, mult: f32) {
        for kind in WeaponKind::ALL {
            let slot = &mut self.slots[kind.index()];
            if slot.owned {
                let add = (Self::cap(kind, mult) as f32 * fraction).ceil() as u32;
                slot.reserve = (slot.reserve + add).min(Self::cap(kind, mult));
            }
        }
    }

    pub fn select(&mut self, i: usize) -> bool {
        if i >= self.slots.len() || i == self.current || !self.slots[i].owned {
            return false;
        }
        self.current = i;
        self.reload_left = 0.0;
        self.swap_t = 0.28;
        self.spin = 0.0;
        true
    }
}

pub(super) fn weapon_handling(
    time: Res<Time>,
    input: Res<PlayerInput>,
    mut arsenal: ResMut<Arsenal>,
    up: Res<Upgrades>,
    mut sfx: EventWriter<PlaySfx>,
) {
    let dt = time.delta_secs();
    arsenal.cooldown = (arsenal.cooldown - dt).max(0.0);
    arsenal.swap_t = (arsenal.swap_t - dt).max(0.0);
    arsenal.kick = (arsenal.kick - dt * 10.0).max(0.0);
    arsenal.melee_t = (arsenal.melee_t - dt).max(0.0);
    arsenal.finisher_t = (arsenal.finisher_t - dt).max(0.0);

    if let Some(i) = input.select {
        if arsenal.select(i) {
            sfx.write(PlaySfx::ui(Sfx::Switch));
        }
    }
    if input.scroll != 0 {
        let n = WeaponKind::ALL.len() as i32;
        let mut i = arsenal.current as i32;
        for _ in 0..n {
            i = (i + input.scroll.signum()).rem_euclid(n);
            if arsenal.select(i as usize) {
                sfx.write(PlaySfx::ui(Sfx::Switch));
                break;
            }
        }
    }

    let kind = arsenal.kind();
    let def = kind.def();
    if arsenal.reload_left > 0.0 {
        arsenal.reload_left -= dt;
        if arsenal.reload_left <= 0.0 {
            arsenal.reload_left = 0.0;
            let slot = &mut arsenal.slots[kind.index()];
            let need = def.mag - slot.mag;
            let take = need.min(slot.reserve);
            slot.mag += take;
            slot.reserve -= take;
        }
    }
    let slot = arsenal.slots[kind.index()];
    let wants_reload = input.reload || (slot.mag == 0 && (input.fire_held || input.fire_pressed));
    if wants_reload
        && arsenal.reload_left <= 0.0
        && slot.mag < def.mag
        && slot.reserve > 0
        && arsenal.swap_t <= 0.0
    {
        arsenal.reload_left = def.reload * up.reload;
        sfx.write(PlaySfx::ui(Sfx::Reload));
    }

    if kind == WeaponKind::Minigun || kind == WeaponKind::Flamethrower {
        if input.fire_held && arsenal.reload_left <= 0.0 {
            arsenal.spin = (arsenal.spin + dt * 2.4).min(1.0);
        } else {
            arsenal.spin = (arsenal.spin - dt * 3.0).max(0.0);
        }
    }
}
